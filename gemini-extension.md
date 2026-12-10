# flighttape

You are connected to the local, offline `flighttape` MCP server (`flighttape mcp`), which converts finished AI agent runs into canonical `tape_version` `"1.0"` JSON bundles pinned by Canonical Form 1 SHA-256 digests.

Seven tools are exposed over JSON-RPC 2.0 stdio with zero network requests:

- `validate_tape` (`readOnlyHint: true`): check schema, consecutive event sequence numbers, `tool_call`/`tool_result` pairing, monotonic timestamps, and finite numbers.
- `digest_tape` (`readOnlyHint: true`): compute the 64-hex Canonical Form 1 SHA-256 digest and optionally verify against an expected digest.
- `play_tape` (`readOnlyHint: true`): render a validated tape as a chronological timeline of messages, tool calls, tool results, and totals.
- `screen_tape` (`readOnlyHint: true`): audit `message.text`, `tool_result.content`, and `tool_call.input` for unredacted POSIX filesystem paths without echoing raw strings.
- `compare_tapes` (`readOnlyHint: true`): diff two validated tapes across digests, outcomes, durations, token measures, and event sequences.
- `rollup_tapes` (`readOnlyHint: true`): aggregate validated `.json` tapes across a directory with outcome counts and token totals.
- `convert_session` (`readOnlyHint: false`): convert a Claude Code `.jsonl` session log into a path-redacted `1.0` tape, returning its digest and optionally writing atomically to disk.
