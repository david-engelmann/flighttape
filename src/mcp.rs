//! Zero-dependency JSON-RPC 2.0 Model Context Protocol (MCP) stdio server
//! for `flighttape mcp`.
//!
//! Reads one JSON-RPC message per line from stdin (bounded at 1 MiB) and
//! writes compact RFC 8259 JSON responses on stdout.

use std::io::{BufRead, Read, Write};
use std::path::Path;

use crate::cli::{dir_entries, path_display, paths_alias, write_file_atomically};
use crate::compare::compare_tapes;
use crate::convert::{convert_bytes_with, convert_file_with, ConvertOptions, Harness};
use crate::dumps::dumps_indent;
use crate::export_html::render_tape_html;
use crate::identity::{canonical_bytes, tape_digest};
use crate::json::{parse, ParseError};
use crate::play::render_tape;
use crate::rollup::rollup_report;
use crate::screen::screen_tape;
use crate::validate::validate_tape;
use crate::value::{object, Text, Value};

/// Maximum bytes accepted for one JSON-RPC input line (1 MiB).
pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const SUPPORTED_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];
const DEFAULT_PROTOCOL_VERSION: &str = "2025-11-25";

fn txt(s: &str) -> Value {
    Value::Str(Text::from_str(s))
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    object(vec![
        ("jsonrpc", txt("2.0")),
        ("id", id),
        (
            "error",
            object(vec![
                ("code", Value::Int(code.to_string())),
                ("message", txt(message)),
            ]),
        ),
    ])
}

fn ok_response(id: Value, result: Value) -> Value {
    object(vec![
        ("jsonrpc", txt("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn valid_id(id: &Value) -> bool {
    match id {
        Value::Str(s) => s.as_str().is_some(),
        Value::Int(_) => true,
        Value::Float(n) => n.is_finite(),
        _ => false,
    }
}

fn tool_result(structured: Value, is_error: bool) -> Value {
    let text = canonical_bytes(&structured)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| "{}".to_string());
    object(vec![
        (
            "content",
            Value::Array(vec![object(vec![
                ("type", txt("text")),
                ("text", txt(&text)),
            ])]),
        ),
        ("structuredContent", structured),
        ("isError", Value::Bool(is_error)),
    ])
}

fn tool_error(message: &str) -> Value {
    object(vec![
        (
            "content",
            Value::Array(vec![object(vec![
                ("type", txt("text")),
                ("text", txt(message)),
            ])]),
        ),
        ("isError", Value::Bool(true)),
    ])
}

fn tool_definitions() -> Value {
    let schema_obj = |props: Vec<(&str, Value)>, required: Vec<&str>| -> Value {
        object(vec![
            ("type", txt("object")),
            ("properties", object(props)),
            (
                "required",
                Value::Array(required.into_iter().map(txt).collect()),
            ),
            ("additionalProperties", Value::Bool(false)),
        ])
    };
    let str_prop =
        |desc: &str| -> Value { object(vec![("type", txt("string")), ("description", txt(desc))]) };
    let bool_prop = |desc: &str| -> Value {
        object(vec![("type", txt("boolean")), ("description", txt(desc))])
    };
    let annotations = |read_only: bool, idempotent: bool| -> Value {
        object(vec![
            ("readOnlyHint", Value::Bool(read_only)),
            ("destructiveHint", Value::Bool(false)),
            ("idempotentHint", Value::Bool(idempotent)),
            ("openWorldHint", Value::Bool(false)),
        ])
    };

    Value::Array(vec![
        object(vec![
            ("name", txt("validate_tape")),
            (
                "description",
                txt("Validate a flighttape 1.0 JSON bundle against schema, sequential numbering, tool call pairing, timestamp ordering, and finite number invariants."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("path", str_prop("Path to a tape JSON file")),
                        ("tape_json", str_prop("Raw tape JSON string (alternative to path)")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        object(vec![
            ("name", txt("digest_tape")),
            (
                "description",
                txt("Compute a tape's Canonical Form 1 SHA-256 hex digest and optionally verify it against an expected digest."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("path", str_prop("Path to a tape JSON file")),
                        ("tape_json", str_prop("Raw tape JSON string (alternative to path)")),
                        ("expected", str_prop("Optional 64-hex SHA-256 digest to verify against")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        object(vec![
            ("name", txt("play_tape")),
            (
                "description",
                txt("Render a validated flight tape into a human-readable chronological timeline of messages, tool calls, tool results, and totals."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("path", str_prop("Path to a tape JSON file")),
                        ("tape_json", str_prop("Raw tape JSON string (alternative to path)")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        object(vec![
            ("name", txt("screen_tape")),
            (
                "description",
                txt("Audit a validated flight tape for unredacted POSIX filesystem paths inside message.text, tool_result.content, and tool_call.input without echoing raw strings."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("path", str_prop("Path to a tape JSON file")),
                        ("tape_json", str_prop("Raw tape JSON string (alternative to path)")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        object(vec![
            ("name", txt("compare_tapes")),
            (
                "description",
                txt("Compare two validated flight tapes, returning Canonical Form 1 digests, outcome changes, duration and measure deltas, and changed/added/removed event sequences."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("first_path", str_prop("Path to the baseline tape JSON file")),
                        ("first_json", str_prop("Raw baseline tape JSON string (alternative to first_path)")),
                        ("second_path", str_prop("Path to the candidate tape JSON file")),
                        ("second_json", str_prop("Raw candidate tape JSON string (alternative to second_path)")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        object(vec![
            ("name", txt("rollup_tapes")),
            (
                "description",
                txt("Aggregate validated, digestible .json tapes across a directory, reporting outcome counts, token totals, duration, and any excluded non-tape files."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![("directory", str_prop("Directory containing .json tape files"))],
                    vec!["directory"],
                ),
            ),
            ("annotations", annotations(true, true)),
        ]),
        object(vec![
            ("name", txt("convert_session")),
            (
                "description",
                txt("Convert a Claude Code, Codex, Gemini, or OpenAI JSONL session log into a path-redacted flighttape 1.0 bundle, returning the validated tape, Canonical Form 1 digest, optional canonical tool_class annotations, and optional atomic file write."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("source_path", str_prop("Path to a raw session file (.jsonl or .json)")),
                        ("jsonl", str_prop("Raw session JSONL/JSON text (alternative to source_path)")),
                        ("harness", str_prop("Optional harness format: auto, claude-code, codex, gemini, or openai-jsonl")),
                        ("classify_tools", bool_prop("Annotate tool_call events with canonical tool_class")),
                        ("output_path", str_prop("Optional output path to write the converted tape atomically")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", annotations(false, false)),
        ]),
        object(vec![
            ("name", txt("export_tape_html")),
            (
                "description",
                txt("Render a validated flighttape 1.0 bundle into a standalone zero-network offline HTML flight recorder viewer (with optional atomic file write)."),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("path", str_prop("Path to a tape JSON file")),
                        ("tape_json", str_prop("Raw tape JSON string (alternative to path)")),
                        ("output_path", str_prop("Optional output path to write the HTML viewer atomically")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", annotations(false, true)),
        ]),
    ])
}

fn require_str(obj_pairs: &[(Text, Value)], key: &str) -> Result<String, (i64, String)> {
    let val = obj_pairs
        .iter()
        .find(|(k, _)| k == &key)
        .map(|(_, v)| v)
        .ok_or_else(|| (INVALID_PARAMS, format!("missing required argument {key}")))?;
    match val {
        Value::Str(t) => t
            .as_str()
            .ok_or_else(|| (INVALID_PARAMS, format!("argument {key} is not valid UTF-8"))),
        _ => Err((INVALID_PARAMS, format!("argument {key} must be a string"))),
    }
}

fn optional_str(obj_pairs: &[(Text, Value)], key: &str) -> Result<Option<String>, (i64, String)> {
    let Some((_, val)) = obj_pairs.iter().find(|(k, _)| k == &key) else {
        return Ok(None);
    };
    match val {
        Value::Null => Ok(None),
        Value::Str(t) => t
            .as_str()
            .map(Some)
            .ok_or_else(|| (INVALID_PARAMS, format!("argument {key} is not valid UTF-8"))),
        _ => Err((INVALID_PARAMS, format!("argument {key} must be a string"))),
    }
}

fn parse_tape_str(text: &str, label: &str) -> Result<Value, String> {
    match parse(text) {
        Ok(tape) => Ok(tape),
        Err(ParseError::TooLarge) => Err(format!("{label} holds a number too large to read")),
        Err(ParseError::Invalid) => Err(format!("{label} is not valid JSON")),
    }
}

fn load_tape_arg(
    pairs: &[(Text, Value)],
    path_key: &str,
    json_key: &str,
) -> Result<(String, Value), Result<Value, (i64, String)>> {
    let path = optional_str(pairs, path_key).map_err(Err)?;
    let raw = optional_str(pairs, json_key).map_err(Err)?;
    match (path, raw) {
        (Some(_), Some(_)) => Err(Err((
            INVALID_PARAMS,
            format!("provide either {path_key} or {json_key}, not both"),
        ))),
        (None, None) => Err(Err((
            INVALID_PARAMS,
            format!("missing required argument {path_key} or {json_key}"),
        ))),
        (Some(p), None) => {
            let bytes = std::fs::read(&p)
                .map_err(|_| Ok(tool_error(&format!("cannot read the tape file, {p}"))))?;
            let text = String::from_utf8(bytes)
                .map_err(|_| Ok(tool_error(&format!("the file is not valid UTF-8, {p}"))))?;
            let tape = parse_tape_str(&text, &p).map_err(|msg| Ok(tool_error(&msg)))?;
            Ok((p, tape))
        }
        (None, Some(j)) => {
            let tape = parse_tape_str(&j, json_key).map_err(|msg| Ok(tool_error(&msg)))?;
            Ok((json_key.to_string(), tape))
        }
    }
}

fn call_tool(name: &str, args: &Value) -> Result<Value, (i64, String)> {
    let Some(pairs) = args.as_object() else {
        return Err((
            INVALID_PARAMS,
            "tool arguments must be an object".to_string(),
        ));
    };
    match name {
        "validate_tape" => {
            let (_label, tape) = match load_tape_arg(pairs, "path", "tape_json") {
                Ok(found) => found,
                Err(res) => return res,
            };
            let defects = validate_tape(&tape);
            let valid = defects.is_empty();
            let events = tape
                .get("events")
                .and_then(|v| v.as_array())
                .map(|items| items.len())
                .unwrap_or(0);
            let defect_vals: Vec<Value> = defects.iter().map(|d| txt(d)).collect();
            let structured = object(vec![
                ("valid", Value::Bool(valid)),
                ("events", Value::Int(events.to_string())),
                ("defects", Value::Array(defect_vals)),
            ]);
            Ok(tool_result(structured, !valid))
        }
        "digest_tape" => {
            let (_label, tape) = match load_tape_arg(pairs, "path", "tape_json") {
                Ok(found) => found,
                Err(res) => return res,
            };
            let expected = optional_str(pairs, "expected")?;
            let digest = match tape_digest(&tape) {
                Ok(d) => d,
                Err(err) => {
                    return Ok(tool_error(&format!(
                        "the tape cannot be digested, {}",
                        err.0
                    )))
                }
            };
            if let Some(exp) = expected {
                let normalized = exp.trim().to_lowercase();
                let matched = normalized == digest;
                let structured = object(vec![
                    ("digest", txt(&digest)),
                    ("expected", txt(&normalized)),
                    ("matched", Value::Bool(matched)),
                ]);
                Ok(tool_result(structured, !matched))
            } else {
                Ok(tool_result(object(vec![("digest", txt(&digest))]), false))
            }
        }
        "play_tape" => {
            let (label, tape) = match load_tape_arg(pairs, "path", "tape_json") {
                Ok(found) => found,
                Err(res) => return res,
            };
            let defects = validate_tape(&tape);
            if !defects.is_empty() {
                return Ok(tool_error(&format!(
                    "{label} is not a valid tape: {}",
                    defects.join("; ")
                )));
            }
            let transcript = render_tape(&tape);
            let events = tape
                .get("events")
                .and_then(|v| v.as_array())
                .map(|items| items.len())
                .unwrap_or(0);
            let outcome = tape.get("outcome").cloned().unwrap_or(Value::Null);
            Ok(tool_result(
                object(vec![
                    ("transcript", txt(&transcript)),
                    ("events", Value::Int(events.to_string())),
                    ("outcome", outcome),
                ]),
                false,
            ))
        }
        "screen_tape" => {
            let (label, tape) = match load_tape_arg(pairs, "path", "tape_json") {
                Ok(found) => found,
                Err(res) => return res,
            };
            let defects = validate_tape(&tape);
            if !defects.is_empty() {
                return Ok(tool_error(&format!(
                    "{label} is not a valid tape: {}",
                    defects.join("; ")
                )));
            }
            let report = match screen_tape(&tape) {
                Ok(r) => r,
                Err(err) => {
                    return Ok(tool_error(&format!(
                        "{label} cannot be digested, {}",
                        err.0
                    )))
                }
            };
            let clean = report.get("clean") == Some(&Value::Bool(true));
            Ok(tool_result(report, !clean))
        }
        "compare_tapes" => {
            let (label_a, tape_a) = match load_tape_arg(pairs, "first_path", "first_json") {
                Ok(found) => found,
                Err(res) => return res,
            };
            let (label_b, tape_b) = match load_tape_arg(pairs, "second_path", "second_json") {
                Ok(found) => found,
                Err(res) => return res,
            };
            for (label, tape) in [(&label_a, &tape_a), (&label_b, &tape_b)] {
                let defects = validate_tape(tape);
                if !defects.is_empty() {
                    return Ok(tool_error(&format!(
                        "{label} is not a valid tape: {}",
                        defects.join("; ")
                    )));
                }
            }
            match compare_tapes(&tape_a, &tape_b) {
                Ok(diff) => Ok(tool_result(diff, false)),
                Err(err) => Ok(tool_error(&format!("cannot digest tape: {}", err.0))),
            }
        }
        "rollup_tapes" => {
            let dir = require_str(pairs, "directory")?;
            let root = Path::new(&dir);
            if !root.is_dir() {
                return Ok(tool_error(&format!("no such source directory, {dir}")));
            }
            let mut records: Vec<Value> = Vec::new();
            for (name, path, is_file) in dir_entries(&dir, ".json", false) {
                let _display = path_display(&dir, &name);
                if !is_file {
                    records.push(object(vec![
                        ("file", txt(&name)),
                        ("reason", txt("not a file")),
                    ]));
                    continue;
                }
                let data = match std::fs::read(&path) {
                    Ok(d) => d,
                    Err(_) => {
                        records.push(object(vec![
                            ("file", txt(&name)),
                            ("reason", txt("unreadable")),
                            ("error", txt("cannot read the tape file")),
                        ]));
                        continue;
                    }
                };
                let text = match String::from_utf8(data) {
                    Ok(t) => t,
                    Err(_) => {
                        records.push(object(vec![
                            ("file", txt(&name)),
                            ("reason", txt("unreadable")),
                            ("error", txt("the file is not valid UTF-8")),
                        ]));
                        continue;
                    }
                };
                let tape = match parse(&text) {
                    Ok(t) => t,
                    Err(ParseError::TooLarge) => {
                        records.push(object(vec![
                            ("file", txt(&name)),
                            ("reason", txt("unreadable")),
                            ("error", txt("the file holds a number too large to read")),
                        ]));
                        continue;
                    }
                    Err(ParseError::Invalid) => {
                        records.push(object(vec![
                            ("file", txt(&name)),
                            ("reason", txt("unreadable")),
                            ("error", txt("the file is not valid JSON")),
                        ]));
                        continue;
                    }
                };
                let defects = validate_tape(&tape);
                if !defects.is_empty() {
                    records.push(object(vec![
                        ("file", txt(&name)),
                        ("reason", txt("invalid")),
                        (
                            "defects",
                            Value::Array(defects.iter().map(|d| txt(d)).collect()),
                        ),
                    ]));
                    continue;
                }
                match tape_digest(&tape) {
                    Err(error) => {
                        records.push(object(vec![
                            ("file", txt(&name)),
                            ("reason", txt("undigestible")),
                            ("error", txt(&error.0)),
                        ]));
                    }
                    Ok(digest) => {
                        records.push(object(vec![
                            ("file", txt(&name)),
                            ("tape", tape),
                            ("digest", txt(&digest)),
                        ]));
                    }
                }
            }
            let report = rollup_report(records, &dir);
            let excluded = report
                .get("excluded")
                .and_then(|v| v.as_array())
                .map(|items| items.len())
                .unwrap_or(0);
            Ok(tool_result(report, excluded > 0))
        }
        "convert_session" => {
            let source_path = optional_str(pairs, "source_path")?;
            let jsonl = optional_str(pairs, "jsonl")?;
            let output_path = optional_str(pairs, "output_path")?;
            let harness_raw = optional_str(pairs, "harness")?;
            let harness = match harness_raw.as_deref() {
                None => Harness::Auto,
                Some(raw) => match Harness::parse(raw) {
                    Some(h) => h,
                    None => {
                        return Err((
                            INVALID_PARAMS,
                            format!("unsupported harness '{raw}' (expected auto, claude-code, codex, gemini, or openai-jsonl)"),
                        ))
                    }
                },
            };
            let classify_tools = match pairs.iter().find(|(k, _)| k == &"classify_tools") {
                None | Some((_, Value::Null)) => false,
                Some((_, Value::Bool(b))) => *b,
                Some(_) => {
                    return Err((
                        INVALID_PARAMS,
                        "argument classify_tools must be a boolean".to_string(),
                    ))
                }
            };
            let opts = ConvertOptions {
                harness,
                classify_tools,
            };
            let tape = match (source_path.as_deref(), jsonl.as_deref()) {
                (Some(_), Some(_)) => {
                    return Err((
                        INVALID_PARAMS,
                        "provide either source_path or jsonl, not both".to_string(),
                    ))
                }
                (None, None) => {
                    return Err((
                        INVALID_PARAMS,
                        "missing required argument source_path or jsonl".to_string(),
                    ))
                }
                (Some(src), None) => {
                    let src_path = Path::new(src);
                    if !src_path.is_file() {
                        return Ok(tool_error(&format!("no such source file, {src}")));
                    }
                    if let Some(ref out) = output_path {
                        match paths_alias(Path::new(out), src_path) {
                            None => {
                                return Ok(tool_error(&format!(
                                    "the output path cannot be resolved, {out}"
                                )))
                            }
                            Some(true) => {
                                return Ok(tool_error(
                                    "convert output never overwrites the source file",
                                ))
                            }
                            Some(false) => {}
                        }
                    }
                    match convert_file_with(src_path, opts) {
                        Ok(t) => t,
                        Err(_) => {
                            return Ok(tool_error(&format!("cannot read the source file, {src}")))
                        }
                    }
                }
                (None, Some(raw)) => convert_bytes_with(raw.as_bytes(), opts),
            };
            let defects = validate_tape(&tape);
            if !defects.is_empty() {
                return Ok(tool_error(&format!(
                    "converted tape is invalid: {}",
                    defects.join("; ")
                )));
            }
            let digest = match tape_digest(&tape) {
                Ok(d) => d,
                Err(err) => {
                    return Ok(tool_error(&format!(
                        "the converted tape cannot be digested, {}",
                        err.0
                    )))
                }
            };
            if let Some(ref out) = output_path {
                let text = format!("{}\n", dumps_indent(&tape));
                if write_file_atomically(Path::new(out), &text).is_err() {
                    return Ok(tool_error(&format!("cannot write the tape file, {out}")));
                }
            }
            let events = tape
                .get("events")
                .and_then(|v| v.as_array())
                .map(|items| items.len())
                .unwrap_or(0);
            let run = tape.get("run");
            let redacted = run
                .and_then(|r| r.get("redacted_values"))
                .cloned()
                .unwrap_or_else(|| Value::Int("0".to_string()));
            let skipped = run
                .and_then(|r| r.get("skipped_lines"))
                .cloned()
                .unwrap_or_else(|| object(vec![]));
            let outcome = tape.get("outcome").cloned().unwrap_or(Value::Null);
            let mut fields = vec![
                ("tape", tape),
                ("digest", txt(&digest)),
                ("events", Value::Int(events.to_string())),
                ("outcome", outcome),
                ("redacted_values", redacted),
                ("skipped_lines", skipped),
            ];
            if let Some(out) = output_path {
                fields.push(("written_to", txt(&out)));
            }
            Ok(tool_result(object(fields), false))
        }
        "export_tape_html" => {
            let (label, tape) = match load_tape_arg(pairs, "path", "tape_json") {
                Ok(found) => found,
                Err(Ok(resp)) => return Ok(resp),
                Err(Err(e)) => return Err(e),
            };
            let output_path = optional_str(pairs, "output_path")?;
            let defects = validate_tape(&tape);
            if !defects.is_empty() {
                return Ok(tool_error(&format!(
                    "{label} is not a valid tape: {}",
                    defects.join("; ")
                )));
            }
            let html = match render_tape_html(&tape) {
                Ok(h) => h,
                Err(err) => {
                    return Ok(tool_error(&format!(
                        "the tape cannot be digested, {}",
                        err.0
                    )))
                }
            };
            if let Some(ref out) = output_path {
                if let Some(src) = optional_str(pairs, "path")? {
                    match paths_alias(Path::new(out), Path::new(&src)) {
                        None => {
                            return Ok(tool_error(&format!(
                                "the output path cannot be resolved, {out}"
                            )))
                        }
                        Some(true) => {
                            return Ok(tool_error(
                                "export-html output never overwrites the source tape",
                            ))
                        }
                        Some(false) => {}
                    }
                }
                if write_file_atomically(Path::new(out), &html).is_err() {
                    return Ok(tool_error(&format!("cannot write the HTML file, {out}")));
                }
            }
            let mut fields = vec![
                ("html", txt(&html)),
                ("bytes", Value::Int(html.len().to_string())),
            ];
            if let Some(out) = output_path {
                fields.push(("written_to", txt(&out)));
            }
            Ok(tool_result(object(fields), false))
        }
        _ => Err((INVALID_PARAMS, format!("unknown tool: {name}"))),
    }
}

fn handle_request(req: &Value) -> Option<Value> {
    let Some(pairs) = req.as_object() else {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "request must be a JSON object",
        ));
    };
    let get =
        |k: &str| -> Option<&Value> { pairs.iter().find(|(key, _)| key == &k).map(|(_, v)| v) };
    let id_val = get("id").cloned();
    if let Some(ref id) = id_val {
        if !valid_id(id) {
            return Some(error_response(
                Value::Null,
                INVALID_REQUEST,
                "invalid request id",
            ));
        }
    }
    let Some(Value::Str(version)) = get("jsonrpc") else {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "missing jsonrpc 2.0",
        ));
    };
    if version != &"2.0" {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "jsonrpc must be 2.0",
        ));
    }
    let Some(Value::Str(method_text)) = get("method") else {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "missing method",
        ));
    };
    let Some(method) = method_text.as_str() else {
        return Some(error_response(
            id_val.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "method must be valid UTF-8",
        ));
    };

    let id = id_val?;

    match method.as_str() {
        "initialize" => {
            let requested = get("params").and_then(|p| p.as_object()).and_then(|p| {
                p.iter()
                    .find(|(k, _)| k == &"protocolVersion")
                    .and_then(|(_, v)| match v {
                        Value::Str(t) => t.as_str(),
                        _ => None,
                    })
            });
            let chosen = match requested {
                Some(v) if SUPPORTED_VERSIONS.contains(&v.as_str()) => v,
                _ => DEFAULT_PROTOCOL_VERSION.to_string(),
            };
            Some(ok_response(
                id,
                object(vec![
                    ("protocolVersion", txt(&chosen)),
                    ("capabilities", object(vec![("tools", object(vec![]))])),
                    (
                        "serverInfo",
                        object(vec![
                            ("name", txt("flighttape")),
                            ("version", txt(env!("CARGO_PKG_VERSION"))),
                        ]),
                    ),
                ]),
            ))
        }
        "ping" => Some(ok_response(id, object(vec![]))),
        "tools/list" => Some(ok_response(id, object(vec![("tools", tool_definitions())]))),
        "tools/call" => {
            let Some(params) = get("params").and_then(|p| p.as_object()) else {
                return Some(error_response(id, INVALID_PARAMS, "missing params object"));
            };
            let tool_name = params
                .iter()
                .find(|(k, _)| k == &"name")
                .and_then(|(_, v)| match v {
                    Value::Str(t) => t.as_str(),
                    _ => None,
                });
            let Some(name) = tool_name else {
                return Some(error_response(id, INVALID_PARAMS, "missing tool name"));
            };
            let empty_args = object(vec![]);
            let args = params
                .iter()
                .find(|(k, _)| k == &"arguments")
                .map(|(_, v)| v)
                .unwrap_or(&empty_args);
            match call_tool(&name, args) {
                Ok(result) => Some(ok_response(id, result)),
                Err((code, msg)) => Some(error_response(id, code, &msg)),
            }
        }
        _ => Some(error_response(
            id,
            METHOD_NOT_FOUND,
            &format!("method not found: {method}"),
        )),
    }
}

fn read_bounded_line<R: BufRead>(reader: &mut R) -> std::io::Result<Option<Vec<u8>>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((MAX_MCP_LINE_BYTES + 1) as u64);
    let n = limited.read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > MAX_MCP_LINE_BYTES {
        let mut discard = [0u8; 4096];
        while !buf.ends_with(b"\n") {
            let m = reader.read(&mut discard)?;
            if m == 0 {
                break;
            }
            if discard[..m].contains(&b'\n') {
                break;
            }
        }
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "JSON-RPC line exceeded 1 MiB limit",
        ));
    }
    Ok(Some(buf))
}

/// Serve JSON-RPC 2.0 MCP requests over `reader` and `writer` until EOF.
pub fn serve_io<R: BufRead, W: Write>(reader: &mut R, writer: &mut W) -> std::io::Result<()> {
    loop {
        let line_bytes = match read_bounded_line(reader) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Ok(()),
            Err(_) => {
                let err = error_response(
                    Value::Null,
                    INVALID_REQUEST,
                    "JSON-RPC line exceeded 1 MiB limit",
                );
                write_json_line(writer, &err)?;
                continue;
            }
        };
        let Ok(text) = std::str::from_utf8(&line_bytes) else {
            let err = error_response(Value::Null, PARSE_ERROR, "input line is not valid UTF-8");
            write_json_line(writer, &err)?;
            continue;
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed = match parse(trimmed) {
            Ok(v) => v,
            Err(_) => {
                let err = error_response(Value::Null, PARSE_ERROR, "parse error");
                write_json_line(writer, &err)?;
                continue;
            }
        };
        if let Some(resp) = handle_request(&parsed) {
            write_json_line(writer, &resp)?;
        }
    }
}

fn write_json_line<W: Write>(writer: &mut W, value: &Value) -> std::io::Result<()> {
    let mut bytes = canonical_bytes(value)
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "cannot emit JSON"))?;
    bytes.push(b'\n');
    writer.write_all(&bytes)?;
    writer.flush()
}

/// Run the stdio MCP server over process stdin and stdout, returning exit code `0` or `1`.
pub fn run_mcp_stdio() -> i32 {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = std::io::BufReader::new(stdin.lock());
    let mut writer = stdout.lock();
    match serve_io(&mut reader, &mut writer) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}
