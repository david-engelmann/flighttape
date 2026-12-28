# MCP Server and AI Client Plugins

`flighttape mcp` exposes the local tape engine over JSON-RPC 2.0 stdio with zero extra runtime dependencies and zero network calls. Input frames are bounded at `1 MiB` (`MAX_MCP_LINE_BYTES`).

## Tools

| Tool | Read-Only | Purpose | Arguments |
| :--- | :--- | :--- | :--- |
| `validate_tape` | Yes (`readOnlyHint: true`) | Validate structural, pairing, timestamp, and finiteness invariants | `path` or `tape_json` |
| `digest_tape` | Yes (`readOnlyHint: true`) | Compute Canonical Form 1 SHA-256 and optionally verify `expected` | `path` or `tape_json` (optional `expected`) |
| `play_tape` | Yes (`readOnlyHint: true`) | Render chronological timeline transcript | `path` or `tape_json` |
| `screen_tape` | Yes (`readOnlyHint: true`) | Audit `message.text`, `tool_result.content`, `tool_call.input` for POSIX paths | `path` or `tape_json` |
| `compare_tapes` | Yes (`readOnlyHint: true`) | Diff digests, outcomes, durations, totals, and event sequences | `first_path`/`first_json`, `second_path`/`second_json` |
| `rollup_tapes` | Yes (`readOnlyHint: true`) | Aggregate `.json` tapes across a directory | `directory` |
| `convert_session` | No (`readOnlyHint: false`) | Convert Claude Code, Codex, Gemini, or OpenAI JSONL to `1.0` tape, optional `tool_class` and atomic file write | `source_path` or `jsonl` (optional `harness`, `classify_tools`, `output_path`) |
| `export_tape_html` | No (`readOnlyHint: false`) | Export a validated tape as a standalone zero-network offline HTML flight recorder viewer | `path` or `tape_json` (optional `output_path`) |

## Client Configuration Snippets

```sh
flighttape mcp-config claude-code
flighttape mcp-config codex
flighttape mcp-config cursor
flighttape mcp-config gemini
```

## Plugin Bundles

The repository includes ready-to-install client manifests and agent skills:

- **Claude Code**: `.claude-plugin/plugin.json` and `.claude-plugin/marketplace.json`
  - Register and install with `/plugin marketplace add david-engelmann/flighttape` then `/plugin install flighttape@flighttape`
- **Codex**: `.codex-plugin/plugin.json`
- **Cursor**: `.cursor-plugin/plugin.json`
- **Gemini CLI**: `gemini-extension.json` and `gemini-extension.md`
- **Shared Agent Skill**: `skills/flighttape/SKILL.md`
