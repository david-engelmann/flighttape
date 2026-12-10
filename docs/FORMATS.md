# Flighttape Wire Formats & Exit Contracts

All formats emitted by `flighttape` are UTF-8 JSON documents with deterministic field ordering and explicit exit codes.

## 1. The `1.0` Flight Tape Bundle (`schema/tape.schema.json`)

Every valid flight tape is a top-level JSON object carrying four required members:

```json
{
  "tape_version": "1.0",
  "run": {
    "harness": "claude-code",
    "session_id": "readme-example-001",
    "source_format": "claude-code-jsonl",
    "skipped_lines": {},
    "redacted_values": 0,
    "totals": {
      "input_tokens": 135,
      "output_tokens": 40,
      "cache_creation_input_tokens": 0,
      "cache_read_input_tokens": 0,
      "tool_calls": 1,
      "messages": 3
    },
    "started_at": "2026-02-02T10:00:00.000Z"
  },
  "events": [
    {
      "seq": 0,
      "timestamp": "2026-02-02T10:00:00.000Z",
      "kind": "message",
      "role": "user",
      "sidechain": false,
      "text": "Synthetic prompt, sort the example records by name."
    }
  ],
  "outcome": {
    "status": "completed",
    "basis": "final-assistant-message"
  }
}
```

### Core Structural Invariants

1. **`tape_version`**: Exact string `"1.0"`.
2. **`events` sequence**: Contiguous `0..N-1` integer `seq` values; timestamps that parse as ISO 8601 and run non-decreasing; every `tool_result` pairs with an earlier `tool_call` `call_id`. Optional event fields `role`, `text`, and `input` are documented in `schema/tape.schema.json`.
3. **`run.slice_of`**: Optional provenance object recorded by `flighttape slice` (`digest`, `from`, `to`, `kinds`, `events`).
4. **`outcome.status`**: Closed enum (`completed`, `failed`, `aborted`, `unknown`). The `basis` member is optional; when present it names one of the five inference rules and pairs strictly with the status it explains.
5. **`tape_digest`**: Lowercase 64-hex SHA-256 over the Canonical Form 1 bytes of the whole tape object. The digest is a value the `digest` command reports; it is never stored inside the tape (FT-27).

## 2. Analytical Output Documents

- **`flighttape compare [--check] <a> <b>`**: JSON object containing `digests`, `outcome` (`a`, `b`, `changed`), `duration_seconds` (`a`, `b`, `delta`), `measures` deltas over the union of the numeric counters present in the two tapes' `run.totals`, `redacted_values`, `skipped_lines`, and `events` (`count`, `by_kind`, `changed`, `added`, `removed`). With `--check`, exits `1` when `outcome.changed` is `true` or any of `events.changed`, `events.added`, `events.removed` is non-empty.
- **`flighttape rollup <dir>`**: JSON summary listing sorted `tapes[]`, `excluded[]` non-tape/invalid files with reasons, aggregate `counts`, `outcomes`, `totals`, and `duration_seconds`. Exits `0` when `excluded` is empty, `1` when any file in `<dir>` was excluded.
- **`flighttape screen <tape>`**: JSON privacy audit (`tape`, `strings_screened`, `paths_found`, `hits[]`, `clean`). Exits `0` when `clean == true`, `1` when `paths_found > 0`.

## 3. Exit Code Matrix

| Exit Code | Meaning | Typical Triggers |
| :--- | :--- | :--- |
| `0` | Clean pass | Valid tape, matching digest, zero excluded rollup files, `screen` found `0` paths, `compare --check` found no outcome/event diff |
| `1` | Domain refusal or check failure | Validation defect, digest mismatch, `-o` points at input file, `rollup` excluded files, `compare --check` detected diff, `screen` detected host paths, invalid integer on `--from` / `--to` |
| `2` | CLI usage error | Unknown flag, missing positional argument, invalid non-UTF-8 `argv` encoding |
