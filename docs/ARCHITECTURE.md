# Flighttape Technical Architecture

<p align="center">
  <img src="media/architecture.svg" alt="flighttape technical architecture" width="920">
</p>

`flighttape` is built around a single architectural premise: **every agent harness logs differently, so downstream analysis tools must never parse raw harness logs directly**. Instead, raw session transcripts cross a strict normalization and redaction boundary once, producing an immutable `1.0` JSON bundle that every downstream tool can verify in milliseconds against its Canonical Form 1 SHA-256 digest.

## 1. Crate & Module Topology

`flighttape` compiles as both a library crate (`flighttape`) and a standalone CLI binary (`src/bin/flighttape.rs`) with only one runtime dependency (`sha2` for FIPS 180-4 SHA-256). Zero `serde`, `clap`, `tokio`, or regex crates sit in the dependency tree.

| Layer | Responsibility | Key Invariants |
| :--- | :--- | :--- |
| **Byte & JSON Reader** | Iterative stack-machine JSON parser over `&str` | Enforces no depth cap of its own and accepts lone UTF-16 surrogates; converts floats through `f64` at parse, so no lexical float form is preserved. The 1,000-container cap and the surrogate refusal stand in the Canonical Form 1 engine, which refuses undigestible tapes |
| **Claude Code Converter** | Stateful session stream normalizer (`convert`, `convert-dir`) | Filters foreign `sessionId` records, tallies malformed/skipped lines in `run.skipped_lines`, assigns monotonic `seq` (`0..N-1`). Pairing of `tool_call` and `tool_result` IDs and non-decreasing timestamps are validation rules, enforced by the `validate` step the CLI runs on the converted tape |
| **Path Redactor & Screener** | Automatic conversion-time redaction + pre-share audit (`screen`) | Replaces multi-segment POSIX paths (`/Users/alice/repo`) with their final component (`repo`), leaving Windows backslash paths untouched while counting `redacted_values`; `screen` checks the string leaves and object keys inside `message.text`, `tool_result.content`, and `tool_call.input`, and exits `1` if any path survives |
| **Canonical Form 1 Engine** | Deterministic JSON serialization & SHA-256 hashing (`digest`, `verify`) | Sorts object keys lexicographically, emits minimal UTF-8 JSON without insignificant whitespace, computes the 64-char lowercase hex SHA-256 over the Canonical Form 1 bytes of the whole tape; the digest is never stored inside the tape |
| **Timeline, Diff & Rollup** | Read-only analytical projections (`play`, `compare`, `rollup`, `slice`) | Pure functions over validated `1.0` bundles; `slice` re-numbers `seq` from `0` and records the source tape's digest under `run.slice_of.digest` |
| **Screening Write Guard** | Input-preservation & atomic report writer on `screen` | `screen -o` refuses overwriting the screened tape and writes through an atomic sibling tempfile (`convert` and `slice` write `-o` directly; always pass a distinct output path) |

## 2. Thread Stack & Adversarial Nesting Defense

Real-world tool outputs inside agent transcripts occasionally embed deeply nested AST dumps or JSON payloads. `flighttape` runs its CLI entrypoint on an explicit `512 MiB` worker thread stack. The JSON parser is iterative and imposes no depth cap; the `1,000`-container cap stands in the Canonical Form 1 canonicalizer, with matching depth caps in `convert` and `slice`, so deeply nested input meets a deterministic refusal instead of a process-aborting stack overflow.

## 3. Position in the Retrospective Line

<p align="center">
  <img src="media/retrospective-arc.svg" alt="flighttape in the Retrospective Line" width="920">
</p>

- **Upstream**: Agent harnesses (Claude Code `.jsonl` natively today; the adapter contract in [GUIDE.md](GUIDE.md) is the documented path for other harnesses).
- **Sibling library consumers**: `secondtake` (uses `flighttape`'s JSON reader and Canonical Form 1 digest for first-prompt task keys) and `onrecord` (builds on `flighttape::value` and `flighttape::timeparse::parse_timestamp` and implements its own `digest_of` for position-bound claim IDs).
- **Downstream tape readers**: `unheard`, `retroforge`, and `secondtake`.
