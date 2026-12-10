# Why flighttape

flighttape turns the session file of a finished agent run into one tape, a JSON bundle pinned by a SHA-256 digest that a later reader can check.

## The problem

Each agent harness writes its own session log. A later tool that wants to cite a run, compare two runs, or count tokens has to reverse engineer that log. The file can also hold host paths. There is no single digest a reviewer can recompute to confirm they are looking at the same run.

## Why it matters now

Agent work is judged on recorded runs. A claim about a tool call, an outcome, or a token total is only useful if someone else can load the same tape and recompute its digest. flighttape is that record for one finished run. Remembering facts across runs belongs to [onrecord](https://github.com/david-engelmann/onrecord).

## Mechanism

`convert` reads a Claude Code session file, reduces absolute multi-segment POSIX paths to their final component, and writes a version 1.0 tape. Relative paths keep their components. `digest` hashes the tape's canonical form. `verify` checks a tape against a digest someone cited. `compare` reports how two tapes differ. `rollup` summarizes a directory of tapes. `slice` cuts a range of events into a new tape. `screen` reports any filesystem paths still present. A tape is written after the run has finished. flighttape does not trace a live session.

## Measured results

The output below was captured on 2026-12-03 from this repository on macOS aarch64, using a debug build of the CLI. Hosted throughput and binary-size figures live in [PERFORMANCE.md](performance.md) and were not re-measured here.

Build the CLI, then run the compare-and-rollup example. It always writes under `/tmp/flighttape-examples` so the rollup directory field stays stable.

```sh
cargo build --locked
sh examples/compare_and_rollup.sh
```

Captured output

```text
[1/7] validate run-a:  valid tape, 5 events
[2/7] digest run-a:    a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
[3/7] verify run-a:    digest matches, a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79
[4/7] compare a vs b:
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
[5/7] rollup tapes:
{
  "directory": "/tmp/flighttape-examples/tapes",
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
[6/7] slice events 2-3, then play:
valid tape, 2 events
tape readme-example-001 from claude-code
outcome unknown (unresolved-ending), events 2, tool calls 1, messages 0
started 2026-02-02T10:00:00.000Z, source claude-code-jsonl

[+0.00s] #0 tool_call Read call toolu_readme_1
{"path": "records.txt"}
[+1.00s] #1 tool_result call toolu_readme_1
beta
alpha

[7/7] screen run-a:
{
  "tape": "a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79",
  "strings_screened": 6,
  "paths_found": 0,
  "hits": [],
  "clean": true
}
```

The digest of `examples/session-a.jsonl` after convert is `a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79`. `verify` reported that the digest matches. `compare` reported the two example tapes differ in every event (`changed` is `[0, 1, 2, 3, 4]`) while outcome, duration, and token totals stay the same. `rollup` counted two tapes and ten events, with nothing excluded. `slice --from 2 --to 3` produced a two-event tape whose playback is the Read tool call and its result. `screen` reported six strings screened, zero paths, and `clean` true.
