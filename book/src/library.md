# Rust Library Embedding & Downstream Integration

`flighttape` is both a standalone CLI binary and a single-dependency (`sha2`) Rust library crate (`flighttape = "1.0"`). All core parsing, validation, Canonical Form 1 hashing, conversion, comparison, slicing, screening, and rendering APIs compile natively on Linux, macOS, Windows, and `wasm32-unknown-unknown`.

## Quick Embedding Example

```rust,ignore
use std::path::Path;
use flighttape::{
    canonical_bytes, convert_file, dumps_indent, parse, screen_tape, tape_digest, tape_duration,
    validate_tape, Value,
};

fn inspect_session(jsonl_path: &Path) -> Result<String, String> {
    let tape = convert_file(jsonl_path).map_err(|e| e.to_string())?;

    let defects = validate_tape(&tape);
    if !defects.is_empty() {
        return Err(format!("invalid tape: {}", defects.join("; ")));
    }

    let report = screen_tape(&tape).map_err(|e| e.to_string())?;
    if report.get("clean") != Some(&Value::Bool(true)) {
        return Err("tape contains unredacted POSIX paths".to_string());
    }

    let _canonical = canonical_bytes(&tape).map_err(|e| e.to_string())?;
    let _seconds = tape_duration(&tape);
    let raw_json = dumps_indent(&tape);
    let reparsed = parse(&raw_json).map_err(|_| "parse error".to_string())?;

    tape_digest(&reparsed).map_err(|e| e.to_string())
}
```

## Key Crate-Root Exports & Modules

- **Parsing & Values (`flighttape::json`, `flighttape::value`)**: `parse`, `ParseError`, `Value`, `Text` (UTF-16 code unit string preserving lone surrogates for lossless diagnostics).
- **Canonical Form 1 Identity (`flighttape::identity`)**: `canonical_bytes`, `tape_digest`, `render_number`, `DigestError`.
- **Validation & Duration (`flighttape::validate`)**: `validate_tape`, `tape_duration`, `EVENT_KINDS`, `OUTCOMES`, `BASES`.
- **Conversion & Screening (`flighttape::convert`, `flighttape::screen`)**: `convert_file`, `convert_lines`, `redact_text`, `sanitize`, `paths_in`, `screen_tape`.
- **Comparison, Slicing, Rollups & Playback (`flighttape::compare`, `flighttape::slice`, `flighttape::rollup`, `flighttape::play`, `flighttape::dumps`)**: `compare_tapes`, `slice_tape`, `Bound`, `SliceError`, `rollup_report`, `render_tape`, `dumps_indent`, `dumps_sorted`.
- **Stdio MCP Server (`flighttape::mcp`)**: `serve_io`, `run_mcp_stdio`, `MAX_MCP_LINE_BYTES`.

## Pure In-Memory / `wasm32` Usage

On `wasm32-unknown-unknown` (used by [`playground/`](https://github.com/david-engelmann/flighttape/blob/main/playground/)), call `convert_lines`, `parse`, `validate_tape`, `tape_digest`, `screen_tape`, `compare_tapes`, `slice_tape`, and `render_tape` strictly over in-memory strings and `Value` trees without touching filesystem APIs.
