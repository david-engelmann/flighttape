# Changelog

All notable changes to `flighttape` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.1.0] - 2026-12-28

### Added

- **100-Run Public Flight Tape Deck (`/deck/`)**: Interactive zero-server WebAssembly explorer bundling 100 strictly-audited agent runs (`corpus/tapes/run-001.tape.json` to `run-100.tape.json`, `415.8 KiB` total; 4 real public-OSS sessions from `codehubbers/mesh` plus 96 deterministic multi-harness benchmark runs across all 4 harnesses and 10 engineering archetypes including 4 paired cross-harness runs). Supports live WASM SHA-256 verification on every opened tape, search/multi-facet filters, `?tape=` and `?compare=` permalinks, side-by-side WASM diffing, one-click 1-byte tampering, offline HTML export, and drag-and-drop local session loading.
- **Multi-harness converters & auto-detection (`--harness`)**: Added native support for `codex` (`codex-jsonl`), `gemini` (`gemini-json`), and `openai-jsonl` alongside `claude-code` (`claude-code-jsonl`), with `--harness auto` detection in `convert`, `convert-dir`, `mcp` (`convert_session`), and browser WASM (`convert_session_json`). Existing `convert_file` and `convert_lines` behavior remains byte-identical to `1.0.0`.
- **Canonical cross-harness `tool_class` (`--classify-tools`)**: Optional additive `events[].tool_class` field mapping harness-specific tool names to shared classes (`shell`, `read_file`, `edit_file`, `search`, `web_fetch`, `agent`, `mcp:<server>.<tool>`, `other`), validated optionally in `validate_tape` and documented in `schema/tape.schema.json`.
- **Standalone offline HTML Flight Recorder (`export-html`)**: Added zero-network, XSS-safe HTML exporter (`src/export_html.rs`, `flighttape export-html`, MCP `export_tape_html`, and WASM `export_html_from_tape`) with `<` escaped as `\u003c`, interactive filtering/search, copyable SHA-256 digest, and `.tape.json` download.
- **GitHub Profile Showcase Banner & CI Corpus Audit**: Added `docs/media/flighttape-profile-card-{dark,light}.svg` and `scripts/corpus/verify_corpus.py` (enforced in `.github/workflows/ci.yml` to guarantee all 100 corpus tapes remain valid, digest-pinned, screen-clean, and secret-free).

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
