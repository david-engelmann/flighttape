# Security, Privacy & Terms

## Supported Versions

Security fixes land on `main` and cut point releases from `v1.0.0`.

## Security Guarantees and Non-Goals

1. **Untrusted session and tape inputs**: During `flighttape convert`, malformed, non-UTF-8, or over-depth session lines are skipped and tallied by reason in `run.skipped_lines` rather than crashing conversion. During `validate`, `verify`, `play`, `compare`, `rollup`, `slice`, `screen`, and `mcp`, malformed tapes produce deterministic named errors (`exit 1` or JSON-RPC error responses) rather than panics, protected by a `1,000`-level nesting cap, a `4,300`-digit integer limit, `1 MiB` MCP line framing, and a `512 MiB` CLI worker stack.
2. **Host path redaction vs secrets**: `convert` redacts multi-segment POSIX host paths down to their final component (Windows backslash paths are left untouched), and `screen` audits the string leaves and object keys inside `message.text`, `tool_result.content`, and `tool_call.input` for residual paths. The shared detector is token-level and fires only where a path starts a token or follows a key-value separator (`=` or `:`), so a path behind a function-call or tag prefix, such as `fn(/home/alice/report.txt)`, is neither redacted by `convert` nor flagged by `screen`; `docs/GUIDE.md` section 3 tabulates the caught and excluded shapes. Neither command scans for API keys or tokens; pair `flighttape screen` with a secret scanner before external sharing.
3. **Atomic file writes & input preservation**: `convert -o`, `convert-dir -o`, `slice -o`, `screen -o`, and `convert_session` (`output_path`) refuse overwriting their source file (checking resolved paths and Unix device/inode pairs) and write through an exclusive sibling temporary file (`0600` permissions on Unix) before atomic rename.
4. **Canonical integrity vs origin signing**: Canonical Form 1 SHA-256 digests detect accidental corruption and un-recomputed edits across machines; sign tape hashes externally when adversarial actors control storage.

## Privacy Notice

`flighttape` executes 100% locally and offline. The CLI, library, stdio MCP server, and WebAssembly Tape Studio make zero network requests, collect zero telemetry, and transmit zero session contents or file paths to any external service.

## Terms of Use

`flighttape` is licensed under the [MIT License](https://github.com/david-engelmann/flighttape/blob/main/LICENSE) and provided as-is without warranty.

## Reporting a Vulnerability

Report security vulnerabilities privately via [GitHub Security Advisories](https://github.com/david-engelmann/flighttape/security/advisories/new).
