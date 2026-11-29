# Security Policy

## Supported Versions

Security fixes land on `main`.

## Security Guarantees and Non-Goals

1. **Untrusted session and tape inputs**: During `flighttape convert`, malformed, non-UTF-8, or over-depth session lines are skipped and tallied by reason in `run.skipped_lines` rather than crashing conversion. During `validate`, `verify`, `play`, `compare`, `rollup`, `slice`, and `screen`, malformed tapes produce deterministic named errors (`exit 1`) on `stderr` rather than panics, protected by a `1,000`-level nesting cap and a `512 MiB` worker stack.
2. **Host path redaction vs secrets**: `convert` redacts multi-segment POSIX host paths down to their final component (Windows backslash paths are left untouched), and `screen` audits the string leaves and object keys inside `message.text`, `tool_result.content`, and `tool_call.input` for residual paths. The shared detector is token-level and fires only where a path starts a token or follows a key-value separator (`=` or `:`), so a path behind a function-call or tag prefix, such as `fn(/home/alice/report.txt)`, is neither redacted by `convert` nor flagged by `screen`; `docs/GUIDE.md` section 3 tabulates the caught and excluded shapes. Neither command scans for API keys or tokens; pair `flighttape screen` with a secret scanner before external sharing.
3. **Atomic report output (`screen -o`)**: `flighttape screen -o` refuses overwriting its input tape and writes through a sibling temporary file (`0600` permissions on Unix; platform default ACLs on non-Unix) before atomic rename. Choose distinct output paths for `convert -o` and `slice -o`.

## Reporting a Vulnerability

Report security vulnerabilities privately via [GitHub Security Advisories](https://github.com/david-engelmann/flighttape/security/advisories/new).
