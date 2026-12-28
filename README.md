<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/flighttape-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/flighttape-lockup-light.svg">
  <img alt="flighttape v1.1.0 lockup" src="docs/media/flighttape-lockup-dark.svg" width="100%">
</picture>

# flighttape

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.svg">
  <img alt="flighttape overview" src="docs/assets/hero.svg" width="100%">
</picture>

Canonical JSON flight tapes for finished AI agent runs: convert, validate, play back, digest, compare, slice, screen, and serve via MCP.

Flighttape defines one self-contained `tape_version` `"1.0"` JSON bundle for a finished agent run (`CONTRACT.md` and `schema/tape.schema.json`). Session logs from **Claude Code**, **Codex CLI**, **Gemini CLI**, and **OpenAI Chat JSONL** convert once (`--harness auto`) with automatic POSIX path redaction and optional canonical `tool_class` labels (`--classify-tools`) into a validated tape pinned by a Canonical Form 1 SHA-256 digest. `flighttape` is standalone (`sha2 = "0.10"` as its sole runtime dependency) and ships a Rust library crate, a 14-subcommand CLI (including offline `export-html`), an 8-tool zero-dependency stdio MCP server (`flighttape mcp`), a zero-server WebAssembly Tape Studio, and an audited **100-Run Public Flight Tape Deck**.

[![Crates.io](https://img.shields.io/crates/v/flighttape.svg)](https://crates.io/crates/flighttape) [![docs.rs](https://img.shields.io/docsrs/flighttape)](https://docs.rs/flighttape) [![CI](https://github.com/david-engelmann/flighttape/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/flighttape/actions/workflows/ci.yml) [![Clean Install](https://github.com/david-engelmann/flighttape/actions/workflows/clean-install.yml/badge.svg)](https://github.com/david-engelmann/flighttape/actions/workflows/clean-install.yml) [![Docs](https://github.com/david-engelmann/flighttape/actions/workflows/docs.yml/badge.svg)](https://github.com/david-engelmann/flighttape/actions/workflows/docs.yml) [![Handbook](https://img.shields.io/badge/handbook-mdBook-f59e0b.svg)](https://david-engelmann.github.io/flighttape/) [![100-Run Deck](https://img.shields.io/badge/100--run%20deck-WASM-f59e0b.svg)](https://david-engelmann.github.io/flighttape/deck/) [![WASM Tape Studio](https://img.shields.io/badge/playground-WASM-34d399.svg)](https://david-engelmann.github.io/flighttape/playground/) [![Rust 1.78+](https://img.shields.io/badge/rust-1.78%2B-orange.svg)](Cargo.toml) [![License MIT](https://img.shields.io/badge/license-MIT-amber.svg)](LICENSE)

[100-Run Deck (Live)](https://david-engelmann.github.io/flighttape/deck/) | [Tape Studio (WASM)](https://david-engelmann.github.io/flighttape/playground/) | [Run it](#run-it) | [Install](#install) | [Architecture](#architecture) | [MCP & Plugins](#mcp-server-and-ai-client-plugins) | [Docs](#docs)

## Open 100 agent runs live in your browser

**[Launch the 100-Run Public Flight Tape Deck](https://david-engelmann.github.io/flighttape/deck/)** - 100 strictly audited, path-screened tapes (`corpus/tapes/run-001.tape.json` to `run-100.tape.json`, verified in CI by `scripts/corpus/verify_corpus.py`: `6` real public-OSS sessions from `mesh` and `maidan` plus `94` deterministic multi-harness benchmark runs across Claude Code, Codex, Gemini, and OpenAI JSONL). Every run you click is verified live in browser WebAssembly against its Canonical Form 1 SHA-256 digest, with one-click **Tamper 1 Byte**, **Side-by-Side Compare**, **Export Offline HTML**, and **drag-and-drop local session loading**.

| Run | Source & Harness | Outcome | What it demonstrates | Open Live |
| :--- | :--- | :--- | :--- | :--- |
| `run-001` | Real OSS (`mesh`, `claude-code`) | `unknown` | 44-event multi-tool public-OSS session, scrubbed & screen-clean | [Open](https://david-engelmann.github.io/flighttape/deck/?tape=run-001) |
| `run-004` | Real OSS (`mesh`, `codex`) | `unknown` | Uncommitted Rust crate review captured natively from Codex CLI | [Open](https://david-engelmann.github.io/flighttape/deck/?tape=run-004) |
| `run-005` | Real OSS (`mesh`, `codex`) | `completed` | PR review follow-up engineering session (`44` events) | [Open](https://david-engelmann.github.io/flighttape/deck/?tape=run-005) |
| `run-007` vs `run-008` | Benchmark pair (`claude-code` vs `codex`) | `completed` | Same JWT clock-skew task side-by-side with shared `tool_class` labels | [Compare](https://david-engelmann.github.io/flighttape/deck/?compare=run-007,run-008) |
| `run-017` | Benchmark (`gemini`) | `failed` | Repeated failing shell retries ending in `final-error-result` | [Open](https://david-engelmann.github.io/flighttape/deck/?tape=run-017) |
| `run-018` | Benchmark (`openai-jsonl`) | `aborted` | Mid-run user interrupt ending in `user-interrupt-marker` | [Open](https://david-engelmann.github.io/flighttape/deck/?tape=run-018) |

## Live terminal walkthrough and browser Tape Studio

<p align="center">
  <img src="docs/media/demo.gif" alt="flighttape CLI walkthrough: convert, validate, digest, screen, compare --check, and 1-byte tamper verification" width="900">
</p>

Try the production Rust converter (with harness auto-detection & `tool_class` labeling), validator, Canonical Form 1 digest engine, path leak screener, pairwise diff, slicer, and offline HTML exporter directly in browser memory with zero backend calls on the [live WASM Tape Studio & Tamper Lab](https://david-engelmann.github.io/flighttape/playground/).

## Run it

From a fresh clone, build the CLI and run the self-contained example pipeline in [examples/](examples/) (`convert`, `validate`, `digest`, `verify`, `compare`, `rollup`, `slice`, `play`, and `screen`):

```sh
git clone https://github.com/david-engelmann/flighttape.git
cd flighttape
cargo build --locked
sh examples/compare_and_rollup.sh
```

Or run the commands step by step in a working directory staged from `examples/session-a.jsonl` and `examples/session-b.jsonl`:

```console
$ flighttape convert examples/session-a.jsonl -o run-a.tape.json
$ flighttape validate run-a.tape.json
valid tape, 5 events
$ flighttape digest run-a.tape.json
a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
$ flighttape verify run-a.tape.json a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
digest matches, a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
$ flighttape play run-a.tape.json
tape readme-example-001 from claude-code
outcome completed (final-assistant-message), events 5, tool calls 1, messages 3, input tokens 135, output tokens 40, cache creation input tokens 0, cache read input tokens 0
started 2026-02-02T10:00:00.000Z, source claude-code-jsonl

[+0.00s] #0 message user
Synthetic prompt, sort the example records by name.
[+4.00s] #1 message assistant
Synthetic reply, reading the records first.
[+4.00s] #2 tool_call Read call toolu_readme_1
{"path": "records.txt"}
[+5.00s] #3 tool_result call toolu_readme_1
beta
alpha

[+20.0s] #4 message assistant
Synthetic reply, the sorted order is alpha then beta.
```

## Scope and boundaries

| Area | What flighttape does | What it does not do |
| :--- | :--- | :--- |
| Input | Converts Claude Code `.jsonl` session logs (`convert`, `convert-dir`) and publishes an emitter spec in [docs/GUIDE.md](docs/GUIDE.md) for any harness | Built-in converters for other harnesses are not shipped in `1.0.0` |
| Output | Emits one validated `tape_version` `"1.0"` JSON bundle per run matching [schema/tape.schema.json](schema/tape.schema.json) | No live streaming or daemon tracing; a tape records a finished run |
| Identity | Computes a 64-hex SHA-256 over Canonical Form 1 (`digest`, `verify`, `compare`, `rollup`, `slice`, `screen`) | Does not cryptographically sign tapes or attest who produced them |
| Privacy | Reduces multi-segment POSIX paths to basenames during `convert` and audits `message.text`, `tool_result.content`, and `tool_call.input` via `screen` | Does not scan for API keys or bearer tokens; pair `screen` with a secret scanner before sharing |
| Write safety | Refuses overwriting input files and writes `-o` outputs atomically through exclusive `0600` sibling temp files | Never mutates raw session logs in place |
| Memory | Records a single run as an immutable artifact | Cross-session memory and claims belong to [onrecord](https://github.com/david-engelmann/onrecord) |

Exit codes are `0` for a clean pass, `1` for a domain refusal, defect, mismatch, path hit, or `compare --check` diff, and `2` for CLI usage errors. See [docs/FORMATS.md](docs/FORMATS.md).

## Architecture

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/how-it-works-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/how-it-works-light.svg">
  <img alt="flighttape five-stage recording and verification architecture" src="docs/media/architecture.svg" width="100%">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/canonical-vs-tamper-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/canonical-vs-tamper-light.svg">
  <img alt="Canonical Form 1 identity, POSIX path screening, and CI diff and slice gates" src="docs/media/canonical-vs-tamper-dark.svg" width="100%">
</picture>

Every digest rests on **Canonical Form 1** (`FT-26`): UTF-16 code-unit object key sorting, ECMAScript shortest round-trip IEEE-754 floats, exact base-10 integers up to 4,300 digits, container nesting bounded at 1,000 levels, and strict refusal of `NaN`, `Infinity`, and unpaired UTF-16 surrogates. The CLI executes on a `512 MiB` worker stack so deeply nested tool payloads never crash with stack overflows. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/FORMATS.md](docs/FORMATS.md).

## Usage

Convert a whole directory of session logs into `<stem>.tape.json` plus `summary.json`, then screen a tape before sharing:

```console
$ flighttape convert-dir sessions -o converted
converted 2, failed 0, events 10
$ flighttape screen run-a.tape.json
{
  "tape": "a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79",
  "strings_screened": 6,
  "paths_found": 0,
  "hits": [],
  "clean": true
}
```

Compare two runs (pass `--check` in CI gates to exit `1` whenever outcomes or events differ), roll up a directory of tapes, or slice a sub-range linked via `run.slice_of.digest`:

```console
$ flighttape compare --check run-a.tape.json run-b.tape.json
{
  "digests": {
    "a": "a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79",
    "b": "90dbaa3f361d39e19bce0c5b08781b17bfa3673692704d688f381c1cd2a94d61"
  },
  "outcome": {
    "a": { "status": "completed", "basis": "final-assistant-message" },
    "b": { "status": "completed", "basis": "final-assistant-message" },
    "changed": false
  },
  "duration_seconds": { "a": 20.0, "b": 20.0, "delta": 0.0 },
  "events": {
    "count": { "a": 5, "b": 5 },
    "changed": [0, 1, 2, 3, 4],
    "added": [],
    "removed": []
  }
}
$ flighttape rollup tapes
$ flighttape slice run-a.tape.json --from 0 --to 1 -o opening.tape.json
```

Note that `convert-dir` writes `summary.json` beside the converted `.tape.json` files; running `rollup` directly on that directory reports `summary.json` in `excluded[]` and exits `1` so non-tape files are never silently ignored. Full command outputs live in [examples/README.md](examples/README.md).

## MCP server and AI client plugins

`flighttape mcp` runs a zero-dependency JSON-RPC 2.0 stdio MCP server exposing seven tools:

- `validate_tape` (`readOnlyHint: true`): check schema, monotonic `seq`, `tool_call`/`tool_result` pairing, timestamps, and finiteness
- `digest_tape` (`readOnlyHint: true`): compute Canonical Form 1 SHA-256 digest and optionally verify against `expected`
- `play_tape` (`readOnlyHint: true`): render a human-readable chronological timeline
- `screen_tape` (`readOnlyHint: true`): audit `message.text`, `tool_result.content`, and `tool_call.input` for POSIX path leaks
- `compare_tapes` (`readOnlyHint: true`): diff digests, outcomes, durations, token measures, and event sequences
- `rollup_tapes` (`readOnlyHint: true`): aggregate validated `.json` tapes across a directory
- `convert_session` (`readOnlyHint: false`): convert Claude Code JSONL to a redacted `1.0` bundle with optional atomic file write

Generate client configuration snippets or install the bundled plugin descriptors (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.json`, `skills/flighttape/SKILL.md`):

```sh
flighttape mcp-config claude-code
flighttape mcp-config codex
flighttape mcp-config cursor
flighttape mcp-config gemini
```

```text
/plugin marketplace add david-engelmann/flighttape
/plugin install flighttape@flighttape
```

## Measured throughput

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/benchmark-chart-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/benchmark-chart-light.svg">
  <img alt="flighttape hosted benchmark profile" src="docs/media/benchmark-chart.svg" width="100%">
</picture>

Measured on a GitHub-hosted `ubuntu-latest` runner (`AMD EPYC 7763`, `1,009.9 KiB` stripped thin-LTO binary), reproducible via `python3 scripts/bench.py`. Full methodology in [docs/PERFORMANCE.md](docs/PERFORMANCE.md):

| Events | Canonical Tape Size | `convert` | `validate` | `screen` | Validation Throughput |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `201` | `45.5 KiB` | `4.12 ms` | `2.22 ms` | `2.60 ms` | `90,541 events/s` |
| `1,001` | `226.8 KiB` | `14.66 ms` | `6.42 ms` | `7.82 ms` | `155,919 events/s` |
| `2,001` | `454.3 KiB` | `28.74 ms` | `11.77 ms` | `15.18 ms` | `170,008 events/s` |

## Where `flighttape` fits in the Retrospective Line

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/retrospective-arc-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/retrospective-arc-light.svg">
  <img alt="Retrospective Line ten-repository architecture highlighting flighttape" src="docs/media/retrospective-arc.svg" width="100%">
</picture>

Flighttape depends on zero sibling repositories at build or runtime (`sha2` only). Downstream tools consume `tape_version` `"1.0"` bundles or build on the same canonical discipline:

- [onrecord](https://github.com/david-engelmann/onrecord) keeps cross-session memory as claims on the record, each with its evidence and history (`flighttape` records the run; `onrecord` remembers across runs).
- [secondtake](https://github.com/david-engelmann/secondtake) compares before and after tapes for a setup change and proposes keep, tune, or revert.
- [retroforge](https://github.com/david-engelmann/retroforge) turns multi-session tape rollups into proposed changes to an agent setup.
- [unheard](https://github.com/david-engelmann/unheard) scores how often agents follow each instruction across many runs.
- [touchstone](https://github.com/david-engelmann/touchstone) tracks each proposed setup change as an experiment with a verdict.
- [bluepencil](https://github.com/david-engelmann/bluepencil) edits rules files based on observed obedience.
- [muda](https://github.com/david-engelmann/muda) charges rework across a fleet to the instruction that caused it.
- [tetlock](https://github.com/david-engelmann/tetlock) has the agent state what it expects before an irreversible action, then grades the statement.
- [impatient-programming](https://github.com/david-engelmann/impatient-programming) sets out the ten engineering practices the line is built around.

## Install

Flighttape is standalone (`sha2 = "0.10"` only in `[dependencies]`) and compiles natively on Linux (`x86_64`, `aarch64`), macOS (`aarch64`, `x86_64`), Windows (`x86_64`), and `wasm32-unknown-unknown`.

### Build from source

```sh
git clone https://github.com/david-engelmann/flighttape.git
cd flighttape
cargo install --path . --locked
flighttape --version
flighttape completions zsh > ~/.zfunc/_flighttape
```

### Prebuilt binaries, Homebrew & Crates.io

```sh
# Crates.io
cargo install flighttape --locked

# POSIX prebuilt binary (verified against v1.1.0 SHA256SUMS)
curl -fsSL https://raw.githubusercontent.com/david-engelmann/flighttape/v1.1.0/install.sh | sh

# Windows PowerShell
irm https://raw.githubusercontent.com/david-engelmann/flighttape/v1.1.0/install.ps1 | iex

# Homebrew formula (see packaging/homebrew/flighttape.rb)
brew install --formula packaging/homebrew/flighttape.rb
```

Published on [`crates.io`](https://crates.io/crates/flighttape) (`v1.1.0`, OIDC-only Trusted Publishing enforced) and as [`v1.1.0` GitHub Release](https://github.com/david-engelmann/flighttape/releases/tag/v1.1.0) with `SHA256SUMS` and build provenance attestation. API docs are also hosted on [GitHub Pages](https://david-engelmann.github.io/flighttape/api/flighttape/) and [`docs.rs`](https://docs.rs/crate/flighttape/1.1.0).

## Docs

- [100-Run Public Flight Tape Deck](https://david-engelmann.github.io/flighttape/deck/) (`corpus/`, audited by `scripts/corpus/verify_corpus.py`)
- [Searchable 12-Page Operator Handbook](https://david-engelmann.github.io/flighttape/) ([docs/README.md](docs/README.md))
- [Live WASM Tape Studio & Tamper Lab](https://david-engelmann.github.io/flighttape/playground/) ([docs/PLAYGROUND.md](docs/PLAYGROUND.md))
- [Why Flighttape](docs/WHY.md), problem framing, measured runs, and reproduction commands
- [Operator & Integrator Guide](docs/GUIDE.md) and [Rust Library Embedding](docs/LIBRARY.md)
- [MCP Server & AI Client Plugins](docs/MCP-AND-PLUGINS.md)
- [Technical Architecture](docs/ARCHITECTURE.md) and [Wire Formats & Exit Contracts](docs/FORMATS.md)
- [Ecosystem Comparison](docs/COMPARISON.md), [Performance Benchmarks](docs/PERFORMANCE.md), and [FAQ](docs/FAQ.md)
- [Examples](examples/README.md), [CONTRACT.md](CONTRACT.md), [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md)

## Status

The standalone Rust library (`sha2` as sole runtime dependency), 14-subcommand CLI (`convert` and `convert-dir` with `--harness` and `--classify-tools`, `validate`, `play`, `digest`, `verify`, `compare` with `--check`, `rollup`, `slice`, `screen`, `export-html`, `completions`, `mcp`, `mcp-config`, `-V`/`--version`), 8-tool stdio MCP server, multi-client AI plugin bundles, zero-server WASM Tape Studio, audited 100-Run Public Flight Tape Deck, and 12-page handbook are built at `v1.1.0`. Built-in converters read Claude Code JSONL, Codex CLI JSONL, Gemini CLI JSON, and OpenAI Chat JSONL (with `--harness auto` detection).

## License

MIT. See [LICENSE](LICENSE).
