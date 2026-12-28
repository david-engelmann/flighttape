# Flighttape Documentation

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/lockup-dark.svg">
    <img src="media/lockup-light.svg" alt="flighttape" width="760">
  </picture>
</p>

Welcome to the documentation suite for `flighttape`, the canonical `1.0` run bundle format, Canonical Form 1 digest engine, 14-subcommand Rust CLI, stdio MCP server, WASM Tape Studio, 100-Run Public Flight Tape Deck, and library for finished AI agent runs.

## Documentation Index

| Document | Audience | Contents |
| :--- | :--- | :--- |
| [Why Flighttape](WHY.md) | Evaluators & architects | Problem framing, mechanism, measured example workflow, and captured output |
| [Interactive WASM Tape Studio](PLAYGROUND.md) | All users | Zero-server browser converter, tamper lab, leak audit, comparison diff, and slicer |
| [Operator & Integrator Guide](GUIDE.md) | CLI users, platform teams, harness authors | Installation, all 14 subcommands, redaction vs screening, Canonical Form 1, adapter spec |
| [Rust Library Embedding](LIBRARY.md) | Rust integrators | Crate-root exports, session inspection example, pure `wasm32` in-memory usage |
| [MCP Server & AI Client Plugins](MCP-AND-PLUGINS.md) | AI tool builders | Eight JSON-RPC 2.0 stdio tools, `mcp-config`, and Claude/Codex/Cursor/Gemini plugins |
| [Technical Architecture](ARCHITECTURE.md) | Systems engineers & contributors | Byte ingestion, path redactor, Canonical Form 1 serializer, 512 MiB parser stack, atomic writes |
| [Wire Formats & Schemas](FORMATS.md) | Downstream tool authors | `tape_version` `"1.0"` field contract, `compare`/`rollup`/`screen` JSON shapes, exit codes `0`/`1`/`2`, `schema/tape.schema.json` |
| [Ecosystem Comparison](COMPARISON.md) | Evaluators & architects | How `flighttape` differs from OpenTelemetry spans, LangSmith/Langfuse SaaS traces, raw harness JSONL, and `onrecord` |
| [Performance & Scale](PERFORMANCE.md) | Infrastructure teams | Reproducible synthetic corpus benchmarks (201 to 2,001 events) on a hosted `ubuntu-latest` runner (170,008 events/sec validation) |
| [Frequently Asked Questions](FAQ.md) | All users | Redaction limits, `rollup` exclusion rules, atomic `-o` writes |

## Machine-Readable Contracts

- JSON Schema (Draft 2020-12): [`../schema/tape.schema.json`](../schema/tape.schema.json)
- Behavioral Contract: [`../CONTRACT.md`](../CONTRACT.md)
- Shell Completions: [`../completions/`](../completions/) (`bash`, `zsh`, `fish`, `PowerShell`)

## Distribution, Containers, Manual Page, and Reproducible Benchmarks

- **Unix Installer**: [`../install.sh`](../install.sh) (`curl -fsSL https://raw.githubusercontent.com/david-engelmann/flighttape/v1.1.0/install.sh | sh`)
- **Windows PowerShell Installer**: [`../install.ps1`](../install.ps1) (`irm https://raw.githubusercontent.com/david-engelmann/flighttape/v1.1.0/install.ps1 | iex`)
- **Homebrew Formula**: [`../packaging/homebrew/flighttape.rb`](../packaging/homebrew/flighttape.rb)
- **Manual Page**: [`../man/flighttape.1`](../man/flighttape.1) (`man ./man/flighttape.1`)
- **Container Image**: [`../Dockerfile`](../Dockerfile) (`docker build -t flighttape:local .`)
- **Reproducible Scale Benchmark**: [`../scripts/bench.py`](../scripts/bench.py) (`python3 scripts/bench.py`)
