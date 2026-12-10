# Changelog

All notable changes to `flighttape` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-09

### Added

- Canonical flight tape bundle specification (`tape_version` `"1.0"`) and complete JSON Schema (`schema/tape.schema.json`, including `run.slice_of` and optional `events[].role`, `events[].text`, and `events[].input`) for recording finished AI agent runs.
- Canonical Form 1 (`identity` module) providing language-portable byte serialization and SHA-256 tape digests over UTF-16 key ordering, exact arbitrary-length integers up to 4,300 digits, and ECMAScript shortest round-trip floating-point numbers.
- Thirteen CLI subcommands (`convert`, `convert-dir`, `validate`, `play`, `digest`, `verify`, `compare`, `rollup`, `slice`, `screen`, `completions`, `mcp`, `mcp-config`), `-V`/`--version`, `compare --check` CI diff gate, non-UTF-8 `args_os()` handling, and deterministic exit codes (`0`, `1`, `2`).
- Resilient Claude Code JSONL session converter (`claude-code-jsonl`) with non-raising line recovery, `run.skipped_lines` accounting, automatic POSIX absolute path redaction, and rule-derived run outcomes (`completed`, `failed`, `aborted`, `unknown`).
- Zero-dependency JSON-RPC 2.0 stdio MCP server (`flighttape mcp`) exposing seven tools (`validate_tape`, `digest_tape`, `play_tape`, `screen_tape`, `compare_tapes`, `rollup_tapes`, `convert_session`) with 1 MiB bounded line framing and multi-client plugin bundles (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.json`, `skills/flighttape/SKILL.md`).
- Zero-server WebAssembly Tape Studio & Tamper Lab (`playground/`) hosted on GitHub Pages alongside a 12-page searchable `mdBook` handbook and rustdoc API reference.
- Atomic `0600` sibling-temp output writes, input-overwrite guards across `convert -o`, `slice -o`, and `screen -o`, stdout write/flush error propagation across all subcommands, and `scripts/release.sh` + Homebrew + OIDC Trusted Publishing automation.
- Rust library crate (`flighttape`) with `sha2` as its sole external runtime dependency.
