#!/usr/bin/env python3
"""Build the audited 100-run public flighttape corpus (corpus/).

Tier 1: Optional real public-OSS sessions passed explicitly via --claude-dir
<repo=path> and --codex-repo <name>. Every accepted tape is strictly scrubbed,
capped for instant browser rendering, validated, path-screened (0 hits), and
audited against secret/PII/host-path/ticket-key regexes (0 hits).

Tier 2: Deterministically generated native raw session logs across all 4
supported harnesses (claude-code-jsonl, codex-jsonl, gemini-json, openai-jsonl)
covering 10 real-world engineering archetypes and paired cross-harness runs,
filling the exact remainder to 100 runs total. Every Tier 2 tape is produced
by running the real `flighttape convert --harness <h> --classify-tools` binary.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import verify_corpus  # noqa: E402

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
BIN = REPO_ROOT / "target" / "release" / "flighttape"
CORPUS_DIR = REPO_ROOT / "corpus"
TAPES_DIR = CORPUS_DIR / "tapes"

# Pass real public-OSS sources explicitly via CLI flags (--claude-dir, --codex-repo)
# so no machine-local paths are ever hardcoded in this script.
DEFAULT_CODEX_REPOS = ["mesh"]

SCRUB_RULES: list[tuple[re.Pattern[str], str]] = [
    (re.compile(r"\bsk-ant-[A-Za-z0-9_\-]{12,}\b"), "[redacted-secret]"),
    (re.compile(r"\bsk-[A-Za-z0-9_\-]{16,}\b"), "[redacted-secret]"),
    (re.compile(r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{16,}\b"), "[redacted-token]"),
    (re.compile(r"\bgithub_pat_[A-Za-z0-9_]{18,}\b"), "[redacted-token]"),
    (re.compile(r"\bAKIA[0-9A-Z]{16}\b"), "[redacted-aws-key]"),
    (re.compile(r"\bxox[baprs]-[A-Za-z0-9\-]{10,}\b"), "[redacted-token]"),
    (re.compile(r"\beyJ[A-Za-z0-9_\-]{10,}\.eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\b"), "[redacted-jwt]"),
    (re.compile(r"(?i)\bBearer\s+[A-Za-z0-9._\-]{16,}"), "Bearer [redacted-token]"),
    (re.compile(r"/private/var/folders/[A-Za-z0-9._\-/]+"), "[redacted-tmp]"),
    (re.compile(r"/Users/[A-Za-z0-9._\-]+/([^\s\"'`,;)]*)"), lambda m: pathlib.PurePosixPath(m.group(1)).name or "home"),
    (re.compile(r"/home/[A-Za-z0-9._\-]+/([^\s\"'`,;)]*)"), lambda m: pathlib.PurePosixPath(m.group(1)).name or "home"),
    (re.compile(r"\b(?!127\.0\.0\.1\b|0\.0\.0\.0\b)(?:\d{1,3}\.){3}\d{1,3}\b"), "[redacted-ip]"),
]

EMAIL_RE = re.compile(r"\b[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}\b")
SAFE_EMAIL_DOMAINS = ("example.com", "example.org", "users.noreply.github.com")

# Also collapse any leftover absolute POSIX paths in strings that flighttape screen would flag.
POSIX_ROOT_RE = re.compile(r"(?<!\w)/(?:Users|home|private|var|tmp|opt|etc|usr)/[A-Za-z0-9._\-/+]+")


def scrub_str(s: str, max_len: int = 1200) -> str:
    s = s.replace("\u2014", "-").replace("\u2013", "-")
    for pat, repl in SCRUB_RULES:
        s = pat.sub(repl, s)

    def email_repl(m: re.Match[str]) -> str:
        val = m.group(0)
        if any(val.lower().endswith("@" + d) for d in SAFE_EMAIL_DOMAINS):
            return val
        return "[redacted-email]"

    s = EMAIL_RE.sub(email_repl, s)
    s = POSIX_ROOT_RE.sub(lambda m: pathlib.PurePosixPath(m.group(0)).name or "path", s)
    # Remove any accidental remaining /<seg>/<seg> absolute-looking paths flagged by screen
    if len(s) > max_len:
        s = s[:max_len] + "\n... [truncated for public deck]"
    return s


def scrub_obj(obj: object, max_len: int = 1200) -> object:
    if isinstance(obj, str):
        return scrub_str(obj, max_len=max_len)
    if isinstance(obj, list):
        return [scrub_obj(item, max_len=max_len) for item in obj]
    if isinstance(obj, dict):
        return {scrub_str(str(k), max_len=200): scrub_obj(v, max_len=max_len) for k, v in obj.items()}
    return obj


def run_cli(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run([str(BIN), *args], capture_output=True, text=True)


WRAPPER_PREFIXES = (
    "<browser_instruction>",
    "# AGENTS.md instructions",
    "<environment_context>",
    "<permissions instructions>",
    "<INSTRUCTIONS>",
    "<system-reminder>",
    "Another Claude session sent a message:",
    "The following is the Codex agent history",
    "<local-command-caveat>",
    "<command-name>",
)


def is_wrapper_message(ev: dict) -> bool:
    if ev.get("kind") != "message":
        return False
    txt = str(ev.get("text") or "").lstrip()
    return any(txt.startswith(p) for p in WRAPPER_PREFIXES)


def summarize_title_from_tape(tape: dict, fallback: str) -> tuple[str, str]:
    for ev in tape.get("events", []):
        if ev.get("kind") == "message" and ev.get("role") == "user" and not is_wrapper_message(ev):
            raw = str(ev.get("text") or "").strip().splitlines()
            for line in raw:
                cleaned = re.sub(r"\s+", " ", line).strip()
                if len(cleaned) >= 12 and not cleaned.startswith(("<", "#", "{")):
                    title = cleaned[:72].rstrip() + ("..." if len(cleaned) > 72 else "")
                    summary = re.sub(r"\s+", " ", " ".join(raw[:2]))[:160]
                    return title, summary
    return fallback, fallback


def collect_tool_classes(tape: dict) -> list[str]:
    seen: list[str] = []
    for ev in tape.get("events", []):
        cls = ev.get("tool_class")
        if isinstance(cls, str) and cls and cls not in seen:
            seen.append(cls)
    return seen


def duration_seconds(tape: dict) -> float | None:
    stamps: list[float] = []
    for ev in tape.get("events", []):
        ts = ev.get("timestamp")
        if isinstance(ts, str):
            try:
                norm = ts.replace("Z", "+00:00")
                stamps.append(dt.datetime.fromisoformat(norm).timestamp())
            except Exception:
                pass
    if len(stamps) < 2:
        return None
    return round(max(0.0, stamps[-1] - stamps[0]), 2)


def process_and_audit_real_session(
    src_path: pathlib.Path,
    repo: str,
    harness_hint: str,
    scratch: pathlib.Path,
    idx: int,
) -> tuple[dict, str, dict] | None:
    conv = run_cli(["convert", "--harness", harness_hint, "--classify-tools", str(src_path)])
    if conv.returncode != 0:
        return None
    try:
        tape = json.loads(conv.stdout)
    except Exception:
        return None

    events = tape.get("events", [])
    if len(events) < 4:
        return None

    # Drop injected harness system-wrapper user messages before capping/renumbering
    events = [ev for ev in events if not is_wrapper_message(ev)]
    if len(events) < 4:
        return None

    # Cap to first 44 events if huge, using flighttape-safe pairing
    if len(events) > 44:
        kept = events[:44]
        seen_ids = {ev.get("call_id") for ev in kept if ev.get("kind") == "tool_call"}
        kept = [
            ev for ev in kept
            if ev.get("kind") != "tool_result" or ev.get("call_id") in seen_ids
        ]
    else:
        kept = events
    # Renumber cleanly from 0 and sync message/tool_call totals
    for i, ev in enumerate(kept):
        ev["seq"] = i
    tape["events"] = kept
    totals = tape.get("run", {}).get("totals", {})
    totals["messages"] = sum(1 for e in kept if e.get("kind") == "message")
    totals["tool_calls"] = sum(1 for e in kept if e.get("kind") == "tool_call")

    # Scrub sensitive content cleanly inside events & run.session_id
    run_meta = tape.get("run", {})
    orig_sid = str(run_meta.get("session_id") or f"oss-{idx}")
    run_meta["session_id"] = f"{repo}-{orig_sid[:8]}"
    tape["events"] = scrub_obj(tape["events"], max_len=900)
    # Remove any extra run keys if needed; ensure outcome matches final event rules
    kept = tape["events"]
    if len(kept) < 4:
        return None

    # Ensure outcome matches trimmed events
    last_main = None
    for ev in kept:
        if not ev.get("sidechain") and ev.get("kind") in ("message", "tool_result"):
            last_main = ev
    if last_main and last_main.get("kind") == "message" and last_main.get("role") == "assistant":
        tape["outcome"] = {"status": "completed", "basis": "final-assistant-message"}
    elif last_main and last_main.get("kind") == "tool_result" and last_main.get("is_error") is True:
        tape["outcome"] = {"status": "failed", "basis": "final-error-result"}
    elif last_main and last_main.get("kind") == "message" and last_main.get("role") == "user":
        txt = str(last_main.get("text") or "")
        if txt.startswith("[Request interrupted"):
            tape["outcome"] = {"status": "aborted", "basis": "user-interrupt-marker"}
        else:
            tape["outcome"] = {"status": "unknown", "basis": "unresolved-ending"}
    else:
        tape["outcome"] = {"status": "unknown", "basis": "unresolved-ending"}

    # Write temp and verify with flighttape validate + screen + regex audit
    tmp_file = scratch / f"real-{idx}.tape.json"
    serialized = json.dumps(tape, indent=2, ensure_ascii=False) + "\n"
    tmp_file.write_text(serialized, encoding="utf-8")

    # If screen flags anything, apply one pass replacing residual absolute paths with basenames
    scr = run_cli(["screen", str(tmp_file)])
    if scr.returncode != 0:
        try:
            scr_obj = json.loads(scr.stdout)
        except Exception:
            return None
        if scr_obj.get("paths_found", 0) > 0:
            # Strip slash-delimited absolute-looking tokens inside event strings
            clean_pat = re.compile(r"(?<![:\w])/[A-Za-z0-9._\-]+(?:/[A-Za-z0-9._\-]+)+")
            for ev in tape["events"]:
                if isinstance(ev.get("text"), str):
                    ev["text"] = clean_pat.sub(lambda m: pathlib.PurePosixPath(m.group(0)).name, ev["text"])
                if isinstance(ev.get("content"), str):
                    ev["content"] = clean_pat.sub(lambda m: pathlib.PurePosixPath(m.group(0)).name, ev["content"])
                if "input" in ev:
                    def _strip_in(o: object) -> object:
                        if isinstance(o, str):
                            return clean_pat.sub(lambda m: pathlib.PurePosixPath(m.group(0)).name, o)
                        if isinstance(o, list):
                            return [_strip_in(x) for x in o]
                        if isinstance(o, dict):
                            return {k: _strip_in(v) for k, v in o.items()}
                        return o
                    ev["input"] = _strip_in(ev["input"])
            serialized = json.dumps(tape, indent=2, ensure_ascii=False) + "\n"
            tmp_file.write_text(serialized, encoding="utf-8")
            scr = run_cli(["screen", str(tmp_file)])
            if scr.returncode != 0:
                return None

    val = run_cli(["validate", str(tmp_file)])
    if val.returncode != 0:
        return None
    if verify_corpus.find_secret_hits(serialized):
        return None
    dig = run_cli(["digest", str(tmp_file)])
    if dig.returncode != 0:
        return None
    digest = dig.stdout.strip()

    title, summary = summarize_title_from_tape(
        tape,
        f"Real {repo} engineering session ({run_meta.get('harness', 'claude-code')})",
    )
    totals = run_meta.get("totals", {})
    meta = {
        "title": f"[{repo}] {title}" if not title.startswith("[") else title,
        "summary": summary,
        "source": "real-oss-session",
        "repo_or_domain": repo,
        "archetype": "real-oss-session",
        "tags": ["real-oss", repo, run_meta.get("harness", "claude-code"), tape["outcome"]["status"]],
        "harness": run_meta.get("harness", "claude-code"),
        "source_format": run_meta.get("source_format", "claude-code-jsonl"),
        "outcome": tape["outcome"]["status"],
        "events": len(tape["events"]),
        "tool_calls": int(totals.get("tool_calls", 0)),
        "messages": int(totals.get("messages", 0)),
        "input_tokens": int(totals.get("input_tokens", 0)),
        "output_tokens": int(totals.get("output_tokens", 0)),
        "redacted_values": int(run_meta.get("redacted_values", 0)),
        "duration_seconds": duration_seconds(tape),
        "tool_classes": collect_tool_classes(tape),
        "digest": digest,
    }
    return tape, serialized, meta


def collect_real_sessions(
    scratch: pathlib.Path,
    claude_dirs: list[tuple[str, pathlib.Path]],
    codex_repos: set[str],
) -> list[tuple[dict, str, dict]]:
    accepted: list[tuple[dict, str, dict]] = []
    idx = 0
    for repo, directory in claude_dirs:
        if not directory.is_dir():
            continue
        for jf in sorted(directory.glob("*.jsonl")):
            if jf.stat().st_size < 1500:
                continue
            idx += 1
            res = process_and_audit_real_session(jf, repo, "auto", scratch, idx)
            if res is not None:
                accepted.append(res)

    codex_root = pathlib.Path.home() / ".codex" / "sessions"
    if codex_repos and codex_root.is_dir():
        for cf in sorted(codex_root.rglob("*.jsonl")):
            if cf.stat().st_size < 1500:
                continue
            try:
                first = cf.open("r", encoding="utf-8", errors="ignore").readline()
                obj = json.loads(first)
                payload = obj.get("payload") if isinstance(obj, dict) and isinstance(obj.get("payload"), dict) else {}
                cwd = str(payload.get("cwd") or "")
                base = pathlib.Path(cwd).name.lower() if cwd else ""
                if base not in codex_repos:
                    continue
            except Exception:
                continue
            idx += 1
            res = process_and_audit_real_session(cf, base, "codex", scratch, idx)
            if res is not None:
                accepted.append(res)
    return accepted


# --- Tier 2: Deterministic Native Raw Session Builders ---

DOMAINS = [
    ("auth-jwt", "Fix clock-skew leeway in JWT expiry check", "src/auth.rs", "cargo test auth"),
    ("rate-limit", "Add sliding-window burst cap to token bucket", "src/limiter.rs", "cargo test limiter"),
    ("sql-pool", "Recover dropped idle connections on retry", "src/pool.rs", "cargo test pool"),
    ("cache-lru", "Prevent eviction race during concurrent get", "src/cache.rs", "cargo test cache"),
    ("parser-utf8", "Reject lone surrogate escapes in strict JSON", "src/parser.rs", "cargo test parser"),
    ("cli-exit", "Propagate broken-pipe write errors with exit 1", "src/cli.rs", "cargo test cli"),
    ("wasm-heap", "Clamp oversized transcript buffer in WASM", "src/wasm.rs", "wasm-pack test"),
    ("tls-pin", "Reject expired intermediate cert in verifier", "src/tls.rs", "cargo test tls"),
    ("webhook-hmac", "Use constant-time digest compare on HMAC", "src/webhook.rs", "cargo test hmac"),
    ("schema-diff", "Detect removed enum variant as breaking change", "src/schema.rs", "cargo test schema"),
    ("cron-tz", "Handle DST spring-forward gap in scheduler", "src/cron.rs", "cargo test cron"),
    ("diff-patch", "Preserve trailing newline on single-line edit", "src/patch.rs", "cargo test patch"),
    ("mcp-line", "Enforce 1 MiB line budget on stdio RPC loop", "src/mcp.rs", "cargo test mcp"),
    ("index-crc", "Catch 1-byte trailer corruption on segment read", "src/segment.rs", "cargo test segment"),
    ("otel-span", "Emit error status attribute on panicking task", "src/trace.rs", "cargo test trace"),
    ("docker-env", "Redact secret env values from startup banner", "src/config.rs", "cargo test config"),
    ("graph-cycle", "Break topological sort cleanly on cycle edge", "src/graph.rs", "cargo test graph"),
    ("retry-exp", "Cap jittered exponential backoff at 30 seconds", "src/retry.rs", "cargo test retry"),
    ("glob-sym", "Guard directory walk against symlink loops", "src/walk.rs", "cargo test walk"),
    ("metrics-p99", "Fix histogram bucket overflow on huge latency", "src/metrics.rs", "cargo test metrics"),
]

ARCHETYPES = [
    "bug-fix-clean",
    "test-recovery-loop",
    "retry-loop-fail",
    "user-abort",
    "path-redaction-audit",
    "security-audit",
    "multi-file-refactor",
    "mcp-tool-workflow",
    "dependency-upgrade",
    "cross-harness-pair",
]

HARNESS_CYCLE = ["claude-code", "codex", "gemini", "openai-jsonl"]


def iso_ts(base: dt.datetime, offset_sec: int) -> str:
    return (base + dt.timedelta(seconds=offset_sec)).strftime("%Y-%m-%dT%H:%M:%S.000Z")


def build_raw_session(
    harness: str,
    session_id: str,
    archetype: str,
    domain: str,
    task: str,
    filepath: str,
    test_cmd: str,
    base_dt: dt.datetime,
    seed: int,
) -> tuple[str, str]:
    """Return (extension, raw_native_payload) for the given harness & archetype."""
    host_prefix = f"/Users/alice/workspace/{domain}" if seed % 2 == 0 else f"/home/dev/repos/{domain}"
    in_tok = 160 + (seed * 37) % 420
    out_tok = 40 + (seed * 19) % 160
    cached_tok = (seed * 53) % 240

    # Shared step script per archetype
    user_prompt = f"{task} in {host_prefix}/{filepath}."
    if archetype == "path-redaction-audit":
        user_prompt = f"Audit {host_prefix}/{filepath} and compare against {host_prefix}/config/prod.toml without leaking host paths."

    steps: list[tuple[str, str, dict, str, bool, str, str]] = []
    # Tuple: (role_msg, tool_name, tool_input, tool_output, is_err, assistant_note, final_msg)
    if archetype == "bug-fix-clean":
        steps = [
            ("read", "Read", {"path": f"{host_prefix}/{filepath}"}, f"1  // {filepath}\n2  pub fn check(val: i64, limit: i64) -> bool {{\n3      val < limit  // off-by-one when val == limit\n4  }}", False, "Reading the target file first.", f"Updated {filepath} and verified `{test_cmd}` passes."),
            ("edit", "Edit", {"path": f"{host_prefix}/{filepath}", "change": "handle boundary condition"}, f"--- a/{filepath}\n+++ b/{filepath}\n@@ -1,4 +1,4 @@\n-    val < limit  // off-by-one when val == limit\n+    val <= limit", False, "Applying minimal fix.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, f"running {3 + seed % 8} tests\ntest {domain.replace('-', '_')}::boundary_exact ... ok\ntest {domain.replace('-', '_')}::under_limit ... ok\n\ntest result: ok. {3 + seed % 8} passed; 0 failed; 0 ignored", False, "Running targeted unit tests.", ""),
        ]
    elif archetype == "test-recovery-loop":
        steps = [
            ("shell", "Bash", {"cmd": test_cmd}, f"running {5 + seed % 6} tests\ntest {domain.replace('-', '_')}::edge_case ... FAILED\nassertion `left == right` failed\n  left: 41\n right: 42\n\ntest result: FAILED. {4 + seed % 6} passed; 1 failed", True, "Reproducing the failure first.", f"Initial test failed on the boundary case; patched {filepath} and re-ran `{test_cmd}` to green."),
            ("edit", "Edit", {"path": f"{host_prefix}/{filepath}", "change": "fix off-by-one boundary"}, f"--- a/{filepath}\n+++ b/{filepath}\n@@ -18,3 +18,5 @@\n-    count.saturating_sub(1)\n+    // include terminal item when range is inclusive\n+    count", False, "Adjusting the failing boundary condition.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, f"running {5 + seed % 6} tests\ntest {domain.replace('-', '_')}::edge_case ... ok\n\ntest result: ok. {5 + seed % 6} passed; 0 failed; 0 ignored", False, "Re-running tests after fix.", ""),
        ]
    elif archetype == "retry-loop-fail":
        steps = [
            ("read", "Read", {"path": f"{host_prefix}/{filepath}"}, f"1  // {filepath}: requires live endpoint or mock flag\n2  pub fn connect(addr: &str) -> Result<(), Error> {{ ... }}", False, "Inspecting failing module.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, f"error[E0432]: unresolved feature flag in build profile `{domain}`\n  --> {filepath}:12:5\nnote: enable `--features integration` or run unit tests offline", True, "Running test suite.", ""),
            ("shell", "Bash", {"cmd": f"{test_cmd} --all-features"}, f"test {domain.replace('-', '_')}::live_roundtrip ... FAILED\nError: Os {{ code: 61, kind: ConnectionRefused, message: \"Connection refused\" }}\n\ntest result: FAILED. 0 passed; 1 failed", True, "Retrying with all features enabled.", ""),
        ]
    elif archetype == "user-abort":
        steps = [
            ("search", "Grep", {"pattern": "TODO", "path": host_prefix}, f"{filepath}:42: TODO tighten check", False, "Scanning repository references.", ""),
            ("read", "Read", {"path": f"{host_prefix}/{filepath}"}, f"// {filepath}: 180 lines", False, "Inspecting full implementation before refactoring.", ""),
        ]
    elif archetype == "mcp-tool-workflow":
        steps = [
            ("mcp", "mcp__flighttape__validate_tape", {"path": f"{host_prefix}/run.tape.json"}, "valid tape, 6 events", False, "Validating bundle via MCP.", f"Validated and screened via MCP tools; `{test_cmd}` passes."),
            ("mcp", "mcp__github__list_prs", {"repo": domain}, "[]", False, "Checking open PRs via MCP.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, "test result: ok. 4 passed; 0 failed", False, "Running local verification suite.", ""),
        ]
    elif archetype == "security-audit":
        steps = [
            ("search", "Grep", {"pattern": "unsafe|unwrap|eval", "path": host_prefix}, f"{filepath}:19: unchecked input slice", False, "Scanning for unsafe patterns.", f"Replaced unchecked slice handling in {filepath} and verified `{test_cmd}`."),
            ("edit", "Edit", {"path": f"{host_prefix}/{filepath}", "change": "bounds-checked parsing"}, f"patched {filepath} (+11/-4)", False, "Hardening input validation.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, "test result: ok. 7 passed; 0 failed", False, "Confirming security regression tests pass.", ""),
        ]
    elif archetype == "multi-file-refactor":
        steps = [
            ("search", "Glob", {"pattern": "src/**/*.rs"}, f"{filepath}, src/lib.rs, tests/unit.rs", False, "Mapping affected files.", f"Refactored {filepath} and call sites cleanly; `{test_cmd}` is green."),
            ("edit", "Edit", {"path": f"{host_prefix}/{filepath}", "change": "extract cohesive helper"}, "updated 2 modules", False, "Extracting shared helper.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, "test result: ok. 12 passed; 0 failed", False, "Running full module suite.", ""),
        ]
    elif archetype == "dependency-upgrade":
        steps = [
            ("read", "Read", {"path": f"{host_prefix}/Cargo.toml"}, f"[dependencies]\nsha2 = \"0.10\"", False, "Checking manifest pins.", f"Bumped dependency cleanly and updated {filepath} for the new API; `{test_cmd}` passes."),
            ("edit", "Edit", {"path": f"{host_prefix}/{filepath}", "change": "adopt updated API signature"}, "updated import and call site", False, "Updating deprecated API call.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, "test result: ok. 9 passed; 0 failed", False, "Verifying build and tests after upgrade.", ""),
        ]
    elif archetype == "path-redaction-audit":
        steps = [
            ("read", "Read", {"path": f"{host_prefix}/config/prod.toml"}, f"root = \"{host_prefix}\"\nlog = \"{host_prefix}/logs/app.log\"", False, "Reading local config for path audit.", f"Verified {filepath} and confirmed all host paths redact cleanly."),
            ("shell", "Bash", {"cmd": f"flighttape screen {host_prefix}/tape.json"}, "{\"clean\": true, \"paths_found\": 0}", False, "Running non-echoing path leak screen.", ""),
        ]
    else:  # cross-harness-pair
        steps = [
            ("read", "Read", {"path": f"{host_prefix}/{filepath}"}, f"// {filepath}: baseline implementation", False, "Inspecting current behavior.", f"Resolved {task.lower()} in {filepath}; `{test_cmd}` passes with zero warnings."),
            ("edit", "Edit", {"path": f"{host_prefix}/{filepath}", "change": "minimal deterministic fix"}, f"updated {filepath}", False, "Applying patch.", ""),
            ("shell", "Bash", {"cmd": test_cmd}, "test result: ok. 6 passed; 0 failed", False, "Verifying with unit tests.", ""),
        ]

    # Map canonical tool names to native harness tool names
    def native_tool(name: str) -> str:
        if name.startswith("mcp__"):
            return name
        table = {
            "claude-code": {"Read": "Read", "Edit": "Edit", "Bash": "Bash", "Grep": "Grep", "Glob": "Glob"},
            "codex": {"Read": "read_file", "Edit": "apply_patch", "Bash": "exec_command", "Grep": "grep_search", "Glob": "find_by_name"},
            "gemini": {"Read": "view_file", "Edit": "write_file", "Bash": "run_shell_command", "Grep": "grep_search", "Glob": "find_by_name"},
            "openai-jsonl": {"Read": "open_file", "Edit": "edit_file", "Bash": "shell", "Grep": "search_files", "Glob": "list_dir"},
        }
        return table[harness].get(name, name)

    if harness == "claude-code":
        rows = [
            json.dumps({
                "type": "user",
                "sessionId": session_id,
                "timestamp": iso_ts(base_dt, 0),
                "message": {"role": "user", "content": user_prompt},
            })
        ]
        t = 2
        for i, (_, tname, tin, tout, is_err, note, _) in enumerate(steps, 1):
            cid = f"toolu_{session_id}_{i}"
            rows.append(json.dumps({
                "type": "assistant",
                "sessionId": session_id,
                "timestamp": iso_ts(base_dt, t),
                "message": {
                    "role": "assistant",
                    "usage": {"input_tokens": in_tok, "output_tokens": out_tok, "cache_read_input_tokens": cached_tok},
                    "content": [
                        {"type": "text", "text": note},
                        {"type": "tool_use", "id": cid, "name": native_tool(tname), "input": tin},
                    ],
                },
            }))
            t += 2
            rows.append(json.dumps({
                "type": "user",
                "sessionId": session_id,
                "timestamp": iso_ts(base_dt, t),
                "message": {
                    "role": "user",
                    "content": [{"type": "tool_result", "tool_use_id": cid, "is_error": is_err, "content": tout}],
                },
            }))
            t += 2
        if archetype == "user-abort":
            rows.append(json.dumps({
                "type": "user",
                "sessionId": session_id,
                "timestamp": iso_ts(base_dt, t),
                "message": {"role": "user", "content": "[Request interrupted by user]"},
            }))
        elif archetype != "retry-loop-fail":
            rows.append(json.dumps({
                "type": "assistant",
                "sessionId": session_id,
                "timestamp": iso_ts(base_dt, t),
                "message": {
                    "role": "assistant",
                    "usage": {"input_tokens": in_tok + 40, "output_tokens": out_tok // 2},
                    "content": [{"type": "text", "text": steps[0][6]}],
                },
            }))
        return ".jsonl", "\n".join(rows) + "\n"

    if harness == "codex":
        rows = [
            json.dumps({
                "type": "session_meta",
                "timestamp": iso_ts(base_dt, 0),
                "payload": {"session_id": session_id, "cwd": host_prefix, "timestamp": iso_ts(base_dt, 0)},
            }),
            json.dumps({
                "type": "response_item",
                "timestamp": iso_ts(base_dt, 1),
                "payload": {"type": "message", "role": "user", "content": [{"type": "input_text", "text": user_prompt}]},
            }),
        ]
        t = 3
        for i, (_, tname, tin, tout, is_err, note, _) in enumerate(steps, 1):
            cid = f"cdx_{session_id}_{i}"
            rows.append(json.dumps({
                "type": "response_item",
                "timestamp": iso_ts(base_dt, t),
                "payload": {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": note}]},
            }))
            rows.append(json.dumps({
                "type": "response_item",
                "timestamp": iso_ts(base_dt, t + 1),
                "payload": {"type": "custom_tool_call", "call_id": cid, "name": native_tool(tname), "input": json.dumps(tin)},
            }))
            rows.append(json.dumps({
                "type": "response_item",
                "timestamp": iso_ts(base_dt, t + 2),
                "payload": {"type": "custom_tool_call_output", "call_id": cid, "output": {"output": tout, "metadata": {"exit_code": 1 if is_err else 0}}},
            }))
            rows.append(json.dumps({
                "type": "token_usage_record",
                "timestamp": iso_ts(base_dt, t + 2),
                "payload": {"usage": {"input_tokens": in_tok, "output_tokens": out_tok, "cached_input_tokens": cached_tok}},
            }))
            t += 4
        if archetype == "user-abort":
            rows.append(json.dumps({
                "type": "response_item",
                "timestamp": iso_ts(base_dt, t),
                "payload": {"type": "message", "role": "user", "content": [{"type": "input_text", "text": "[Request interrupted by user]"}]},
            }))
        elif archetype != "retry-loop-fail":
            rows.append(json.dumps({
                "type": "response_item",
                "timestamp": iso_ts(base_dt, t),
                "payload": {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": steps[0][6]}]},
            }))
        return ".jsonl", "\n".join(rows) + "\n"

    if harness == "gemini":
        msgs = [{"type": "user", "timestamp": iso_ts(base_dt, 0), "content": user_prompt}]
        t = 2
        for i, (_, tname, tin, tout, is_err, note, _) in enumerate(steps, 1):
            msgs.append({
                "type": "gemini",
                "timestamp": iso_ts(base_dt, t),
                "content": note,
                "tokens": {"input": in_tok, "output": out_tok, "cached": cached_tok},
                "toolCalls": [{
                    "id": f"gem_{session_id}_{i}",
                    "name": native_tool(tname),
                    "args": tin,
                    "result": tout,
                    "status": "error" if is_err else "success",
                    "timestamp": iso_ts(base_dt, t + 1),
                    "resultTimestamp": iso_ts(base_dt, t + 2),
                }],
            })
            t += 4
        if archetype == "user-abort":
            msgs.append({"type": "user", "timestamp": iso_ts(base_dt, t), "content": "[Request interrupted by user]"})
        elif archetype != "retry-loop-fail":
            msgs.append({
                "type": "gemini",
                "timestamp": iso_ts(base_dt, t),
                "content": steps[0][6],
                "tokens": {"input": in_tok + 30, "output": out_tok // 2},
            })
        return ".json", json.dumps({"sessionId": session_id, "startTime": iso_ts(base_dt, 0), "messages": msgs}, indent=2) + "\n"

    # openai-jsonl
    rows = [
        json.dumps({"session_id": session_id, "role": "system", "timestamp": iso_ts(base_dt, 0), "content": "You are a concise engineering agent."}),
        json.dumps({"session_id": session_id, "role": "user", "timestamp": iso_ts(base_dt, 1), "content": user_prompt}),
    ]
    t = 3
    for i, (_, tname, tin, tout, is_err, note, _) in enumerate(steps, 1):
        cid = f"oai_{session_id}_{i}"
        rows.append(json.dumps({
            "session_id": session_id,
            "role": "assistant",
            "timestamp": iso_ts(base_dt, t),
            "content": note,
            "usage": {"prompt_tokens": in_tok, "completion_tokens": out_tok},
            "tool_calls": [{"id": cid, "type": "function", "function": {"name": native_tool(tname), "arguments": json.dumps(tin)}}],
        }))
        rows.append(json.dumps({
            "session_id": session_id,
            "role": "tool",
            "timestamp": iso_ts(base_dt, t + 2),
            "tool_call_id": cid,
            "content": tout,
            "is_error": is_err,
        }))
        t += 4
    if archetype == "user-abort":
        rows.append(json.dumps({"session_id": session_id, "role": "user", "timestamp": iso_ts(base_dt, t), "content": "[Request interrupted by user]"}))
    elif archetype != "retry-loop-fail":
        rows.append(json.dumps({
            "session_id": session_id,
            "role": "assistant",
            "timestamp": iso_ts(base_dt, t),
            "content": steps[0][6],
            "usage": {"prompt_tokens": in_tok + 25, "completion_tokens": out_tok // 2},
        }))
    return ".jsonl", "\n".join(rows) + "\n"


def build_benchmark_runs(needed: int, scratch: pathlib.Path, start_num: int) -> list[tuple[dict, str, dict]]:
    results: list[tuple[dict, str, dict]] = []
    base_epoch = dt.datetime(2026, 2, 10, 9, 0, 0, tzinfo=dt.timezone.utc)
    # Reserve first 8 benchmark slots as 4 explicit cross-harness pairs so side-by-side compare shines!
    pair_specs = [
        ("auth-jwt", "Fix clock-skew leeway in JWT expiry check", "src/auth.rs", "cargo test auth", "claude-code", "codex"),
        ("rate-limit", "Add sliding-window burst cap to token bucket", "src/limiter.rs", "cargo test limiter", "claude-code", "gemini"),
        ("mcp-line", "Enforce 1 MiB line budget on stdio RPC loop", "src/mcp.rs", "cargo test mcp", "codex", "openai-jsonl"),
        ("schema-diff", "Detect removed enum variant as breaking change", "src/schema.rs", "cargo test schema", "gemini", "openai-jsonl"),
    ]
    pair_idx = 0
    for i in range(needed):
        run_num = start_num + i
        run_id = f"run-{run_num:03d}"
        pair_with: str | None = None
        if i < len(pair_specs) * 2:
            ps = pair_specs[i // 2]
            domain, task, filepath, test_cmd, h_a, h_b = ps
            harness = h_a if i % 2 == 0 else h_b
            partner_num = run_num + 1 if i % 2 == 0 else run_num - 1
            pair_with = f"run-{partner_num:03d}"
            archetype = "cross-harness-pair"
            pair_idx += 1
        else:
            d_i = (i + 3) % len(DOMAINS)
            domain, task, filepath, test_cmd = DOMAINS[d_i]
            harness = HARNESS_CYCLE[i % len(HARNESS_CYCLE)]
            archetype = ARCHETYPES[(i - len(pair_specs) * 2) % (len(ARCHETYPES) - 1)]

        sid = f"{domain}-{harness}-{run_num:03d}"
        ext, raw_payload = build_raw_session(
            harness=harness,
            session_id=sid,
            archetype=archetype,
            domain=domain,
            task=task,
            filepath=filepath,
            test_cmd=test_cmd,
            base_dt=base_epoch + dt.timedelta(minutes=i * 17),
            seed=i + 1,
        )
        raw_file = scratch / f"{run_id}{ext}"
        raw_file.write_text(raw_payload, encoding="utf-8")

        conv = run_cli(["convert", "--harness", harness, "--classify-tools", str(raw_file)])
        if conv.returncode != 0:
            raise RuntimeError(f"failed converting {run_id} ({harness}): {conv.stderr}")
        tape = json.loads(conv.stdout)
        serialized = json.dumps(tape, indent=2, ensure_ascii=False) + "\n"

        out_tmp = scratch / f"{run_id}.tape.json"
        out_tmp.write_text(serialized, encoding="utf-8")
        dig = run_cli(["digest", str(out_tmp)])
        if dig.returncode != 0:
            raise RuntimeError(f"digest failed for {run_id}: {dig.stderr}")
        digest = dig.stdout.strip()

        run_meta = tape["run"]
        totals = run_meta.get("totals", {})
        meta: dict = {
            "title": f"{task} ({harness})",
            "summary": f"{archetype.replace('-', ' ').capitalize()} run in {domain} converted from native {run_meta['source_format']}.",
            "source": "multi-harness-benchmark",
            "repo_or_domain": domain,
            "archetype": archetype,
            "tags": [archetype, harness, domain, tape["outcome"]["status"]],
            "harness": run_meta["harness"],
            "source_format": run_meta["source_format"],
            "outcome": tape["outcome"]["status"],
            "events": len(tape["events"]),
            "tool_calls": int(totals.get("tool_calls", 0)),
            "messages": int(totals.get("messages", 0)),
            "input_tokens": int(totals.get("input_tokens", 0)),
            "output_tokens": int(totals.get("output_tokens", 0)),
            "redacted_values": int(run_meta.get("redacted_values", 0)),
            "duration_seconds": duration_seconds(tape),
            "tool_classes": collect_tool_classes(tape),
            "digest": digest,
        }
        if pair_with:
            meta["pair_with"] = pair_with
        results.append((tape, serialized, meta))
    return results


def parse_claude_dir(raw: str) -> tuple[str, pathlib.Path]:
    if "=" not in raw:
        raise argparse.ArgumentTypeError(f"expected repo=path, got {raw!r}")
    repo, path_str = raw.split("=", 1)
    repo = repo.strip()
    path_str = path_str.strip()
    if not repo or not path_str:
        raise argparse.ArgumentTypeError(f"expected non-empty repo=path, got {raw!r}")
    return repo, pathlib.Path(path_str).expanduser()


def main() -> int:
    parser = argparse.ArgumentParser(description="Build the audited 100-run public flighttape corpus")
    parser.add_argument(
        "--claude-dir",
        action="append",
        default=[],
        type=parse_claude_dir,
        metavar="REPO=PATH",
        help="Optional public-OSS Claude Code project directory to ingest (repeatable).",
    )
    parser.add_argument(
        "--codex-repo",
        action="append",
        default=None,
        metavar="NAME",
        help="Optional public-OSS Codex repo basename to ingest (repeatable; defaults to mesh).",
    )
    args = parser.parse_args()
    codex_repos = {name.strip().lower() for name in (args.codex_repo if args.codex_repo is not None else DEFAULT_CODEX_REPOS) if name.strip()}

    assert BIN.is_file(), f"build release binary first at {BIN}"
    if TAPES_DIR.exists():
        shutil.rmtree(TAPES_DIR)
    TAPES_DIR.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory() as tmpdir:
        scratch = pathlib.Path(tmpdir)
        real_runs = collect_real_sessions(scratch, args.claude_dir, codex_repos)
        # Keep up to 31 real runs (guaranteed room for rich 4-harness benchmark set)
        real_runs = real_runs[:31]
        needed = 100 - len(real_runs)
        bench_runs = build_benchmark_runs(needed, scratch, start_num=len(real_runs) + 1)

        all_runs = real_runs + bench_runs
        assert len(all_runs) == 100, f"expected 100 runs, got {len(all_runs)}"

        manifest_entries: list[dict] = []
        for idx, (_tape, serialized, meta) in enumerate(all_runs, 1):
            run_id = f"run-{idx:03d}"
            fname = f"{run_id}.tape.json"
            (TAPES_DIR / fname).write_text(serialized, encoding="utf-8")
            entry = {"id": run_id, "file": fname, **meta}
            manifest_entries.append(entry)

    # Use a repo-relative directory path so corpus/rollup.json never records a host absolute path.
    roll = subprocess.run([str(BIN), "rollup", "corpus/tapes"], cwd=str(REPO_ROOT), capture_output=True, text=True)
    if roll.returncode != 0:
        raise RuntimeError(f"rollup failed: {roll.stderr}")
    (CORPUS_DIR / "rollup.json").write_text(roll.stdout, encoding="utf-8")

    # Compute aggregate stats for manifest header
    real_count = sum(1 for e in manifest_entries if e["source"] == "real-oss-session")
    bench_count = len(manifest_entries) - real_count
    manifest = {
        "schema_version": "1.0",
        "tape_version": "1.0",
        "total_runs": len(manifest_entries),
        "real_oss_runs": real_count,
        "multi_harness_benchmark_runs": bench_count,
        "runs": manifest_entries,
    }
    (CORPUS_DIR / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Built corpus: 100 tapes ({real_count} real public-OSS, {bench_count} multi-harness benchmark)")
    return verify_corpus.main(BIN)


if __name__ == "__main__":
    sys.exit(main())
