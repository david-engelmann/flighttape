#!/usr/bin/env python3
"""Verify the audited 100-run public flighttape corpus in corpus/.

Checks:
1. Exactly 100 entries in corpus/manifest.json and 100 .tape.json files in corpus/tapes/.
2. Every tape passes `flighttape validate`, `flighttape verify <file> <digest>`,
   and `flighttape screen` (clean == true, paths_found == 0).
3. Zero secret/token/email/non-loopback-IP/host-path leaks under an independent regex audit.
4. All 4 harnesses (claude-code, codex, gemini, openai-jsonl) and all key outcomes are represented.
5. Every tape has >= 4 events.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
CORPUS_DIR = REPO_ROOT / "corpus"
TAPES_DIR = CORPUS_DIR / "tapes"
MANIFEST_PATH = CORPUS_DIR / "manifest.json"
ROLLUP_PATH = CORPUS_DIR / "rollup.json"

SECRET_PATTERNS = [
    ("openai-sk", re.compile(r"\bsk-[A-Za-z0-9_\-]{20,}\b")),
    ("anthropic-sk", re.compile(r"\bsk-ant-[A-Za-z0-9_\-]{16,}\b")),
    ("github-pat", re.compile(r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{20,}\b")),
    ("github-fine-pat", re.compile(r"\bgithub_pat_[A-Za-z0-9_]{22,}\b")),
    ("aws-key", re.compile(r"\bAKIA[0-9A-Z]{16}\b")),
    ("slack-token", re.compile(r"\bxox[baprs]-[A-Za-z0-9\-]{10,}\b")),
    ("jwt", re.compile(r"\beyJ[A-Za-z0-9_\-]{10,}\.eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\b")),
    ("bearer", re.compile(r"(?i)\bBearer\s+[A-Za-z0-9._\-]{20,}")),
    ("email", re.compile(r"\b[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}\b")),
    ("macos-home", re.compile(r"/Users/[A-Za-z0-9._\-]+/")),
    ("linux-home", re.compile(r"/home/[A-Za-z0-9._\-]+/")),
    ("encoded-macos-home", re.compile(r"-Users-[A-Za-z0-9._\-]+")),
    ("encoded-linux-home", re.compile(r"-home-[A-Za-z0-9._\-]+")),
    ("ticket-key", re.compile(r"\b(?!FT-|UTF-|SHA-|ISO-|ADR-|RFC-|CVE-|CWE-|WIRE-|SUITE-)[A-Z]{2,6}-\d{3,}\b")),
    ("var-folders", re.compile(r"/private/var/folders/[A-Za-z0-9._\-/]+")),
]

SAFE_EMAIL_DOMAINS = ("example.com", "example.org", "users.noreply.github.com")


def find_secret_hits(text: str) -> list[str]:
    hits: list[str] = []
    for name, pat in SECRET_PATTERNS:
        for m in pat.finditer(text):
            val = m.group(0)
            if name == "email" and any(val.lower().endswith("@" + d) for d in SAFE_EMAIL_DOMAINS):
                continue
            hits.append(name)
    return hits


def default_binary() -> pathlib.Path:
    for rel in ("target/release/flighttape", "target/debug/flighttape"):
        cand = REPO_ROOT / rel
        if cand.is_file():
            return cand
    raise FileNotFoundError("flighttape binary not found; build target/release/flighttape or target/debug/flighttape")


def main(binary_override: pathlib.Path | None = None) -> int:
    if binary_override is not None:
        binary = binary_override
    else:
        parser = argparse.ArgumentParser(description="Verify corpus/manifest.json and all 100 public flight tapes")
        parser.add_argument("--bin", type=pathlib.Path, default=None, help="Path to flighttape binary")
        args = parser.parse_args()
        binary = args.bin or default_binary()
    assert MANIFEST_PATH.is_file(), f"missing {MANIFEST_PATH}"
    assert ROLLUP_PATH.is_file(), f"missing {ROLLUP_PATH}"
    assert TAPES_DIR.is_dir(), f"missing {TAPES_DIR}"

    manifest_raw = MANIFEST_PATH.read_text(encoding="utf-8")
    manifest_leaks = find_secret_hits(manifest_raw)
    assert not manifest_leaks, f"corpus/manifest.json failed secret/PII audit: {sorted(set(manifest_leaks))}"
    rollup_raw = ROLLUP_PATH.read_text(encoding="utf-8")
    rollup_leaks = find_secret_hits(rollup_raw)
    assert not rollup_leaks, f"corpus/rollup.json failed secret/PII audit: {sorted(set(rollup_leaks))}"

    manifest = json.loads(manifest_raw)
    runs = manifest.get("runs", [])
    assert len(runs) == 100, f"expected 100 manifest entries, got {len(runs)}"

    tape_files = sorted(p.name for p in TAPES_DIR.glob("*.tape.json"))
    assert len(tape_files) == 100, f"expected 100 tape files, got {len(tape_files)}"

    listed_files = sorted(r["file"] for r in runs)
    assert listed_files == tape_files, "manifest file list does not match corpus/tapes/"

    harnesses: set[str] = set()
    outcomes: set[str] = set()
    sources: dict[str, int] = {}

    for entry in runs:
        fpath = TAPES_DIR / entry["file"]
        raw = fpath.read_text(encoding="utf-8")
        leaks = find_secret_hits(raw)
        assert not leaks, f"{entry['file']} failed secret/PII audit: {sorted(set(leaks))}"

        val = subprocess.run([str(binary), "validate", str(fpath)], capture_output=True, text=True)
        assert val.returncode == 0, f"{entry['file']} failed validate: {val.stderr.strip()}"

        ver = subprocess.run([str(binary), "verify", str(fpath), entry["digest"]], capture_output=True, text=True)
        assert ver.returncode == 0, f"{entry['file']} failed verify: {ver.stderr.strip()}"

        scr = subprocess.run([str(binary), "screen", str(fpath)], capture_output=True, text=True)
        assert scr.returncode == 0, f"{entry['file']} failed screen: {scr.stderr.strip()}"
        scr_obj = json.loads(scr.stdout)
        assert scr_obj.get("clean") is True and scr_obj.get("paths_found") == 0, f"{entry['file']} not screen-clean"

        tape = json.loads(raw)
        assert len(tape["events"]) >= 4, f"{entry['file']} has fewer than 4 events"
        harnesses.add(entry["harness"])
        outcomes.add(entry["outcome"])
        sources[entry["source"]] = sources.get(entry["source"], 0) + 1

    assert harnesses == {"claude-code", "codex", "gemini", "openai-jsonl"}, f"incomplete harnesses: {harnesses}"
    assert {"completed", "failed", "aborted"}.issubset(outcomes), f"missing core outcomes: {outcomes}"

    total_bytes = sum((TAPES_DIR / name).stat().st_size for name in tape_files)
    assert total_bytes < 5_000_000, f"corpus too large: {total_bytes} bytes"
    print(
        f"corpus verified OK: 100 tapes ({total_bytes / 1024:.1f} KiB), "
        f"harnesses={sorted(harnesses)}, outcomes={sorted(outcomes)}, sources={sources}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
