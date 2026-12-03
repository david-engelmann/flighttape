# Examples

Two synthetic Claude Code session transcripts are committed here for testing and reproducible walkthroughs:

- [`session-a.jsonl`](session-a.jsonl): 5-event completed session (`readme-example-001`), whose converted `1.0` tape hashes to `a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79`.
- [`session-b.jsonl`](session-b.jsonl): 5-event completed companion session (`readme-example-002`), whose converted `1.0` tape hashes to `90dbaa3f361d39e19bce0c5b08781b17bfa3673692704d688f381c1cd2a94d61`.

## Try Them

From the repository root after `cargo build`:

```sh
mkdir -p /tmp/ft-demo
./target/debug/flighttape convert examples/session-a.jsonl -o /tmp/ft-demo/run-a.tape.json
./target/debug/flighttape convert examples/session-b.jsonl -o /tmp/ft-demo/run-b.tape.json
./target/debug/flighttape validate /tmp/ft-demo/run-a.tape.json
./target/debug/flighttape digest /tmp/ft-demo/run-a.tape.json
./target/debug/flighttape compare /tmp/ft-demo/run-a.tape.json /tmp/ft-demo/run-b.tape.json
./target/debug/flighttape rollup /tmp/ft-demo
./target/debug/flighttape screen /tmp/ft-demo/run-a.tape.json
```

## Compare, rollup, slice, and verify

`compare_and_rollup.sh` converts both sessions into `/tmp/flighttape-examples/tapes`, then runs `validate`, `digest`, `verify`, `compare`, `rollup`, `slice`, and `screen`. The work directory is fixed so the rollup `directory` field is the same on every run.

From the repository root after `cargo build`:

```sh
sh examples/compare_and_rollup.sh
```

Captured output:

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

The script is documented here so it can be run from a clone. It is not yet invoked by hosted CI, because wiring it in would require a workflow edit that this change does not include.
