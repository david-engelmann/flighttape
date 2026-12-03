<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/lockup-dark.svg">
    <img src="docs/media/lockup-light.svg" alt="flighttape" width="780">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/flighttape/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/flighttape/actions/workflows/ci.yml/badge.svg" alt="ci"></a>
  <a href="https://github.com/david-engelmann/flighttape/actions/workflows/clean-install.yml"><img src="https://github.com/david-engelmann/flighttape/actions/workflows/clean-install.yml/badge.svg" alt="clean-install"></a>
  <a href="https://github.com/david-engelmann/flighttape/actions/workflows/docs.yml"><img src="https://github.com/david-engelmann/flighttape/actions/workflows/docs.yml/badge.svg" alt="docs"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-amber.svg" alt="MIT License"></a>
</p>

# flighttape

Flighttape converts the session file of a finished agent run into one tape, a JSON bundle of the run's events, tool calls, token spend, timings, and outcome, pinned by a SHA-256 digest that any later reader can check.

Flighttape defines one bundle format for a finished agent run, and the tools that work over it. The format is specified in CONTRACT.md and in the schema at schema/tape.schema.json. A harness session file becomes a tape once, and every reader after that works on the tape instead of reverse engineering each harness on its own. The converter reads Claude Code session files. Flighttape records the run, onrecord remembers across runs.

## Run it locally

No release or crate has been published yet, so the route is a source build. It needs Git and a Rust toolchain at 1.78 or newer. The repository ships a small synthetic Claude Code session, and the commands below convert it to a tape, check the tape, print its digest, and play it back.

```sh
git clone https://github.com/david-engelmann/flighttape.git
cd flighttape
cargo install --path . --locked
flighttape convert tests/fixtures/claude_session_synthetic.jsonl -o example.tape.json
flighttape validate example.tape.json
flighttape digest example.tape.json
flighttape play example.tape.json
```

Output of the last three commands, captured from a run of the binary built from this repository.

```text
valid tape, 5 events
cc9c4e01fca418dcc33114caf75fae1f6bf0d401f297b5d61f6776903fa955a3
tape synthetic-session-001 from claude-code
outcome unknown (unresolved-ending), events 5, tool calls 1, messages 3, input tokens 150, output tokens 50, cache creation input tokens 0, cache read input tokens 0
started 2026-01-01T09:00:00.000Z, source claude-code-jsonl, skipped lines 1 (system 1)

[+0.00s] #0 message user
Synthetic prompt, fix the widget counter.
[+5.00s] #1 message assistant
Synthetic reply, reading the counter first.
[+5.00s] #2 tool_call Read call toolu_synth_1
{"path": "widget.py"}
[+6.00s] #3 tool_result call toolu_synth_1
counter = 0
[+60.0s] #4 message sidechain assistant
Synthetic sidechain note, checking a hunch.
```

The digest is the same on every machine for the same tape, so a tape someone cites can be checked with `flighttape verify`.

<p align="center">
  <img src="docs/media/money-shot.gif" alt="flighttape convert, validate, digest, and screen CLI capture" width="880">
</p>

## Scope and boundaries

| Area | What flighttape does | What it does not do |
| :--- | :--- | :--- |
| Input | Reads Claude Code session files, one at a time with `convert` or a whole directory with `convert-dir` | Converters for other harnesses are not built yet |
| Output | Writes one JSON tape per run at `tape_version` 1.0, described by schema/tape.schema.json | No live tracing or streaming, a tape is written after the run has finished |
| Identity | Computes a SHA-256 digest over the tape's canonical form, checked with `digest` and `verify` | It does not sign tapes or prove who produced them |
| Reading back | Ten commands, `convert`, `convert-dir`, `validate`, `play`, `digest`, `verify`, `compare`, `rollup`, `slice`, and `screen` | No hosted service or dashboard, everything runs as a local CLI or Rust library |
| Privacy | `convert` reduces multi-segment POSIX paths to their final component, and `screen` reports any filesystem paths left in a tape | It is not a secret scanner, so run one alongside `screen` before sharing tapes |
| Memory | Records a single run | Remembering across runs belongs to [onrecord](https://github.com/david-engelmann/onrecord) |

Exit codes are 0 for a clean pass, 1 for a failed check or refused input, and 2 for a command line usage error. The full matrix is in [docs/FORMATS.md](docs/FORMATS.md).

## Sibling repositories

Flighttape is the tape format for the Retrospective line. These repositories read tapes or build on the same records.

- [onrecord](https://github.com/david-engelmann/onrecord) keeps cross-session memory as claims on the record, each with its evidence and history.
- [secondtake](https://github.com/david-engelmann/secondtake) compares before and after tapes for a setup change and proposes keep, tune, or revert.
- [retroforge](https://github.com/david-engelmann/retroforge) turns multi-session tape rollups into proposed changes to an agent setup.
- [unheard](https://github.com/david-engelmann/unheard) scores how often agents follow each instruction across many runs.
- [touchstone](https://github.com/david-engelmann/touchstone) tracks each proposed setup change as an experiment with a verdict.
- [bluepencil](https://github.com/david-engelmann/bluepencil) edits rules files based on observed obedience.
- [muda](https://github.com/david-engelmann/muda) charges rework across a fleet to the instruction that caused it.
- [tetlock](https://github.com/david-engelmann/tetlock) has the agent state what it expects before an irreversible action, then grades the statement.
- [impatient-programming](https://github.com/david-engelmann/impatient-programming) sets out the practices the line is built around.

<p align="center">
  <img src="docs/media/retrospective-arc.svg" alt="Retrospective line repositories and the data that flows between them" width="900">
</p>

## Architecture

<p align="center">
  <img src="docs/media/architecture.svg" alt="flighttape architecture, from raw session input through the adapter and path redactor to the canonical bundle and the ten commands" width="900">
</p>

## Performance

<p align="center">
  <img src="docs/media/benchmark-chart.svg" alt="flighttape benchmark profile" width="900">
</p>

Measured on a GitHub-hosted `ubuntu-latest` runner (`AMD EPYC 7763`, `846.7 KiB` stripped thin-LTO binary). Full methodology in [docs/PERFORMANCE.md](docs/PERFORMANCE.md):

| Events | Canonical Tape Size | `convert` | `validate` | `screen` | Validation Throughput |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `201` | `45.5 KiB` | `4.12 ms` | `2.22 ms` | `2.51 ms` | `90,541 events/s` |
| `1,001` | `226.8 KiB` | `14.64 ms` | `6.44 ms` | `7.81 ms` | `155,435 events/s` |
| `2,001` | `454.3 KiB` | `27.12 ms` | `11.81 ms` | `13.72 ms` | `169,433 events/s` |

## Documentation

- [Documentation index](docs/README.md) & [Searchable handbook](https://david-engelmann.github.io/flighttape/)
- [Operator and integrator guide](docs/GUIDE.md)
- [Technical architecture](docs/ARCHITECTURE.md)
- [Wire formats and exit codes](docs/FORMATS.md)
- [Ecosystem comparison](docs/COMPARISON.md)
- [Performance benchmarks](docs/PERFORMANCE.md)
- [FAQ](docs/FAQ.md)

## Usage

The examples below run in a working directory staged from the two small synthetic session files shipped with this repository. Copy examples/session-a.jsonl and examples/session-b.jsonl into a new directory, and the same two files into a subdirectory of it named sessions, and run the commands there. Every output is captured from the tool itself.

Convert the two session files into a directory named tapes.

```sh
mkdir tapes
flighttape convert session-a.jsonl -o tapes/run-a.tape.json
flighttape convert session-b.jsonl -o tapes/run-b.tape.json
```

A whole directory of sessions converts in one run with convert-dir. It names each tape after the session it came from and writes a summary file named summary.json beside the tapes. A rollup over that directory counts the summary as excluded and exits 1, because the summary is not a tape.

```sh
flighttape convert-dir sessions -o converted
converted 2, failed 0, events 10
```

Validate a tape, print its digest, and check a tape against a digest someone cites.

```sh
flighttape validate tapes/run-a.tape.json
valid tape, 5 events
flighttape digest tapes/run-a.tape.json
a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
flighttape verify tapes/run-a.tape.json a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
digest matches, a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
```

Play a tape back as a readable timeline.

```sh
flighttape play tapes/run-a.tape.json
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

Compare two tapes, roll up every tape in a directory, cut a slice out of a tape, and screen a tape for absolute paths before sharing it.

```sh
flighttape compare tapes/run-a.tape.json tapes/run-b.tape.json
{
  "digests": {
    "a": "a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79",
    "b": "90dbaa3f361d39e19bce0c5b08781b17bfa3673692704d688f381c1cd2a94d61"
  },
  "outcome": {
    "a": {
      "status": "completed",
      "basis": "final-assistant-message"
    },
    "b": {
      "status": "completed",
      "basis": "final-assistant-message"
    },
    "changed": false
  },
  "duration_seconds": {
    "a": 20.0,
    "b": 20.0,
    "delta": 0.0
  },
  "measures": {
    "cache_creation_input_tokens": {
      "a": 0,
      "b": 0,
      "delta": 0
    },
    "cache_read_input_tokens": {
      "a": 0,
      "b": 0,
      "delta": 0
    },
    "input_tokens": {
      "a": 135,
      "b": 135,
      "delta": 0
    },
    "messages": {
      "a": 3,
      "b": 3,
      "delta": 0
    },
    "output_tokens": {
      "a": 40,
      "b": 40,
      "delta": 0
    },
    "tool_calls": {
      "a": 1,
      "b": 1,
      "delta": 0
    }
  },
  "redacted_values": {
    "a": 0,
    "b": 0,
    "delta": 0
  },
  "skipped_lines": {},
  "events": {
    "count": {
      "a": 5,
      "b": 5
    },
    "by_kind": {
      "message": {
        "a": 3,
        "b": 3
      },
      "tool_call": {
        "a": 1,
        "b": 1
      },
      "tool_result": {
        "a": 1,
        "b": 1
      }
    },
    "changed": [
      0,
      1,
      2,
      3,
      4
    ],
    "added": [],
    "removed": []
  }
}
flighttape rollup tapes
{
  "directory": "tapes",
  "tapes": [
    {
      "file": "run-a.tape.json",
      "digest": "a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79",
      "outcome": {
        "status": "completed",
        "basis": "final-assistant-message"
      },
      "duration_seconds": 20.0,
      "events": 5,
      "totals": {
        "input_tokens": 135,
        "output_tokens": 40,
        "cache_creation_input_tokens": 0,
        "cache_read_input_tokens": 0,
        "tool_calls": 1,
        "messages": 3
      }
    },
    {
      "file": "run-b.tape.json",
      "digest": "90dbaa3f361d39e19bce0c5b08781b17bfa3673692704d688f381c1cd2a94d61",
      "outcome": {
        "status": "completed",
        "basis": "final-assistant-message"
      },
      "duration_seconds": 20.0,
      "events": 5,
      "totals": {
        "input_tokens": 135,
        "output_tokens": 40,
        "cache_creation_input_tokens": 0,
        "cache_read_input_tokens": 0,
        "tool_calls": 1,
        "messages": 3
      }
    }
  ],
  "excluded": [],
  "counts": {
    "tapes": 2,
    "excluded": 0,
    "events": 10
  },
  "outcomes": {
    "completed": 2
  },
  "totals": {
    "cache_creation_input_tokens": 0,
    "cache_read_input_tokens": 0,
    "input_tokens": 270,
    "messages": 6,
    "output_tokens": 80,
    "tool_calls": 2
  },
  "redacted_values": {
    "total": 0,
    "non_numeric": 0
  },
  "skipped_lines": {},
  "duration_seconds": {
    "total": 40.0,
    "known": 2,
    "unknown": 0
  }
}
flighttape slice tapes/run-a.tape.json --from 0 --to 1 -o opening.tape.json
flighttape screen tapes/run-a.tape.json
{
  "tape": "a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79",
  "strings_screened": 6,
  "paths_found": 0,
  "hits": [],
  "clean": true
}
```

## Status

The tape format and all ten commands are built and run as a Rust binary, with the Python of the first ten rounds standing as the behavior reference the port is pinned against. The converter reads Claude Code session files. Converters for other harnesses are not built yet, and the format is the part that is meant to outlast any one harness.

## License

MIT. See LICENSE.
