---
name: flighttape
description: Convert finished AI agent session logs into canonical flighttape 1.0 JSON bundles with automatic POSIX path redaction, validate structural invariants, compute Canonical Form 1 SHA-256 digests, compare runs, slice with provenance, and screen for path leaks. Use when auditing agent sessions, comparing before/after runs, or verifying cited run digests.
---

# flighttape

`flighttape` records finished AI agent runs as self-contained, path-redacted `tape_version` `"1.0"` JSON bundles pinned by Canonical Form 1 SHA-256 digests.

## Requirements

Verify that `flighttape` is installed on `PATH`:

```sh
flighttape --version
```

If missing, install from Crates.io (`cargo install flighttape --locked`), Homebrew (`packaging/homebrew/flighttape.rb`), or `install.sh`.

## Convert, validate, digest, screen, and export HTML

```sh
flighttape convert --harness auto --classify-tools examples/session-a.jsonl -o run-a.tape.json
flighttape validate run-a.tape.json
flighttape digest run-a.tape.json
flighttape screen run-a.tape.json
flighttape export-html run-a.tape.json -o run-a.html
```

Supports `auto`, `claude-code`, `codex`, `gemini`, and `openai-jsonl` session formats. `--classify-tools` adds optional canonical `tool_class` annotations (`shell`, `read_file`, `edit_file`, `search`, `web_fetch`, `agent`, `mcp:<server>.<tool>`, `other`). `convert` reduces multi-segment POSIX paths inside text and tool inputs to their final component and records the count in `run.redacted_values`. `screen` exits `0` when zero unredacted POSIX paths remain in `message.text`, `tool_result.content`, or `tool_call.input`, or `1` with JSON-path hit locations (never raw path strings).

## Compare, roll up, verify, and slice

```sh
flighttape compare --check run-a.tape.json run-b.tape.json
flighttape rollup tapes/
flighttape verify run-a.tape.json <64-hex-sha256>
flighttape slice run-a.tape.json --from 0 --to 3 -o slice.tape.json
```

Pass `--check` to `compare` in CI gates to print the full diff and exit `1` whenever outcomes or events differ.

## MCP tools

When running through `flighttape mcp`, eight tools are exposed over JSON-RPC 2.0 stdio:

- `validate_tape` (`readOnlyHint: true`): validate structural, pairing, timestamp, and finite-number invariants.
- `digest_tape` (`readOnlyHint: true`): compute or verify a Canonical Form 1 SHA-256 digest.
- `play_tape` (`readOnlyHint: true`): render a human-readable run timeline.
- `screen_tape` (`readOnlyHint: true`): audit a tape for unredacted POSIX paths.
- `compare_tapes` (`readOnlyHint: true`): compute digests, outcome changes, and measure/event deltas between two tapes.
- `rollup_tapes` (`readOnlyHint: true`): aggregate validated `.json` tapes across a directory.
- `convert_session` (`readOnlyHint: false`): convert Claude Code, Codex, Gemini, or OpenAI JSONL (auto-detected or explicit `harness`) with optional `classify_tools` into a validated, redacted `1.0` tape.
- `export_tape_html` (`readOnlyHint: false`): render a validated tape as a standalone zero-network offline HTML flight recorder viewer.
