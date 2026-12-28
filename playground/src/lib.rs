//! WebAssembly bindings for the zero-server flighttape Tape Studio & Tamper Lab.

use flighttape::slice::{check_selection, parse_bound, SliceErrorOrDigest};
use flighttape::value::object;
use flighttape::{
    compare_tapes, convert_bytes_with, convert_lines, dumps_indent, parse, render_tape,
    render_tape_html, screen_tape, slice_tape, tape_digest, validate_tape, ConvertOptions,
    Harness, ParseError, Text, Value,
};
use wasm_bindgen::prelude::*;

fn txt(s: &str) -> Value {
    Value::Str(Text::from_str(s))
}

fn to_pretty_json(value: &Value) -> String {
    format!("{}\n", dumps_indent(value))
}

fn err_doc(msg: &str) -> String {
    to_pretty_json(&object(vec![
        ("ok", Value::Bool(false)),
        ("error", txt(msg)),
    ]))
}

fn parse_tape_input(raw: &str, label: &str) -> Result<Value, String> {
    match parse(raw) {
        Ok(v) => Ok(v),
        Err(ParseError::TooLarge) => Err(format!("{label} holds a number too large to read")),
        Err(ParseError::Invalid) => Err(format!("{label} is not valid JSON")),
    }
}

/// Convert raw Claude Code JSONL lines into a validated, path-redacted `1.0` tape,
/// returning `{ ok, tape, tape_json, digest, valid, defects, screen, playback }`.
#[wasm_bindgen]
pub fn convert_jsonl_json(jsonl: &str) -> String {
    let lines: Vec<Option<String>> = jsonl
        .split('\n')
        .map(|line| Some(line.trim_end_matches('\r').to_string()))
        .collect();
    let tape = convert_lines(lines);
    let defects = validate_tape(&tape);
    let valid = defects.is_empty();
    let defect_vals: Vec<Value> = defects.iter().map(|d| txt(d)).collect();
    if !valid {
        return to_pretty_json(&object(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                txt(&format!(
                    "converted tape is invalid: {}",
                    defects.join("; ")
                )),
            ),
            ("defects", Value::Array(defect_vals)),
        ]));
    }
    let digest = match tape_digest(&tape) {
        Ok(d) => d,
        Err(e) => return err_doc(&format!("cannot digest tape: {}", e.0)),
    };
    let screen = match screen_tape(&tape) {
        Ok(r) => r,
        Err(e) => return err_doc(&format!("cannot screen tape: {}", e.0)),
    };
    let playback = render_tape(&tape);
    let tape_json = format!("{}\n", dumps_indent(&tape));
    to_pretty_json(&object(vec![
        ("ok", Value::Bool(true)),
        ("valid", Value::Bool(true)),
        ("defects", Value::Array(Vec::new())),
        ("digest", txt(&digest)),
        ("screen", screen),
        ("playback", txt(&playback)),
        ("tape", tape),
        ("tape_json", txt(&tape_json)),
    ]))
}

/// Convert raw agent session text (`auto`, `claude-code`, `codex`, `gemini`, or `openai-jsonl`)
/// into a validated, path-redacted `1.0` tape with optional canonical `tool_class` annotations.
#[wasm_bindgen]
pub fn convert_session_json(raw: &str, harness: &str, classify_tools: bool) -> String {
    let parsed_harness = match Harness::parse(harness) {
        Some(h) => h,
        None => {
            return err_doc(&format!(
                "unsupported harness '{harness}' (expected auto, claude-code, codex, gemini, or openai-jsonl)"
            ))
        }
    };
    let tape = convert_bytes_with(
        raw.as_bytes(),
        ConvertOptions {
            harness: parsed_harness,
            classify_tools,
        },
    );
    let defects = validate_tape(&tape);
    if !defects.is_empty() {
        let defect_vals: Vec<Value> = defects.iter().map(|d| txt(d)).collect();
        return to_pretty_json(&object(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                txt(&format!(
                    "converted tape is invalid: {}",
                    defects.join("; ")
                )),
            ),
            ("defects", Value::Array(defect_vals)),
        ]));
    }
    let digest = match tape_digest(&tape) {
        Ok(d) => d,
        Err(e) => return err_doc(&format!("cannot digest tape: {}", e.0)),
    };
    let screen = match screen_tape(&tape) {
        Ok(r) => r,
        Err(e) => return err_doc(&format!("cannot screen tape: {}", e.0)),
    };
    let playback = render_tape(&tape);
    let tape_json = format!("{}\n", dumps_indent(&tape));
    to_pretty_json(&object(vec![
        ("ok", Value::Bool(true)),
        ("valid", Value::Bool(true)),
        ("defects", Value::Array(Vec::new())),
        ("digest", txt(&digest)),
        ("screen", screen),
        ("playback", txt(&playback)),
        ("tape", tape),
        ("tape_json", txt(&tape_json)),
    ]))
}

/// Export a validated tape JSON document as a standalone zero-network offline HTML viewer.
#[wasm_bindgen]
pub fn export_html_from_tape(tape_json: &str) -> String {
    let tape = match parse_tape_input(tape_json, "tape") {
        Ok(t) => t,
        Err(msg) => return err_doc(&msg),
    };
    let defects = validate_tape(&tape);
    if !defects.is_empty() {
        return err_doc(&format!("tape is invalid: {}", defects.join("; ")));
    }
    match render_tape_html(&tape) {
        Ok(html) => to_pretty_json(&object(vec![
            ("ok", Value::Bool(true)),
            ("html", txt(&html)),
            ("bytes", Value::Int(html.len().to_string())),
        ])),
        Err(e) => err_doc(&format!("cannot export HTML: {}", e.0)),
    }
}

/// Parse, validate, digest, verify against `expected_digest`, screen, and render
/// playback for a `flighttape` JSON document.
#[wasm_bindgen]
pub fn inspect_tape_json(tape_json: &str, expected_digest: &str) -> String {
    let tape = match parse_tape_input(tape_json, "tape") {
        Ok(t) => t,
        Err(msg) => return err_doc(&msg),
    };
    let defects = validate_tape(&tape);
    let valid = defects.is_empty();
    let defect_vals: Vec<Value> = defects.iter().map(|d| txt(d)).collect();
    let digest_res = tape_digest(&tape);
    let (digest_val, digest_err) = match &digest_res {
        Ok(d) => (txt(d), Value::Null),
        Err(e) => (Value::Null, txt(&e.0)),
    };
    let expected_norm = expected_digest.trim().to_lowercase();
    let verified = if expected_norm.is_empty() {
        Value::Null
    } else {
        match &digest_res {
            Ok(d) => Value::Bool(d == &expected_norm),
            Err(_) => Value::Bool(false),
        }
    };
    let screen = if valid {
        match screen_tape(&tape) {
            Ok(s) => s,
            Err(_) => Value::Null,
        }
    } else {
        Value::Null
    };
    let playback = if valid {
        txt(&render_tape(&tape))
    } else {
        Value::Null
    };
    to_pretty_json(&object(vec![
        ("ok", Value::Bool(true)),
        ("valid", Value::Bool(valid)),
        ("defects", Value::Array(defect_vals)),
        ("digest", digest_val),
        ("digest_error", digest_err),
        (
            "expected",
            if expected_norm.is_empty() {
                Value::Null
            } else {
                txt(&expected_norm)
            },
        ),
        ("verified", verified),
        ("screen", screen),
        ("playback", playback),
        ("tape", tape),
    ]))
}

/// Compare two validated `flighttape` JSON documents, returning `{ ok, document }`
/// or `{ ok: false, error }`.
#[wasm_bindgen]
pub fn compare_tapes_json(first_json: &str, second_json: &str) -> String {
    let first = match parse_tape_input(first_json, "first tape") {
        Ok(t) => t,
        Err(msg) => return err_doc(&msg),
    };
    let second = match parse_tape_input(second_json, "second tape") {
        Ok(t) => t,
        Err(msg) => return err_doc(&msg),
    };
    for (label, tape) in [("first tape", &first), ("second tape", &second)] {
        let defects = validate_tape(tape);
        if !defects.is_empty() {
            return err_doc(&format!("{label} is invalid: {}", defects.join("; ")));
        }
    }
    match compare_tapes(&first, &second) {
        Ok(doc) => to_pretty_json(&object(vec![("ok", Value::Bool(true)), ("document", doc)])),
        Err(e) => err_doc(&format!("cannot compare tapes: {}", e.0)),
    }
}

/// Slice a validated `flighttape` JSON document by sequence bounds and comma-separated kinds.
#[wasm_bindgen]
pub fn slice_tape_json(tape_json: &str, from_seq: &str, to_seq: &str, kinds_csv: &str) -> String {
    let from_opt = if from_seq.trim().is_empty() {
        None
    } else {
        Some(from_seq.trim())
    };
    let to_opt = if to_seq.trim().is_empty() {
        None
    } else {
        Some(to_seq.trim())
    };
    let (from_bound, to_bound) =
        match (parse_bound(from_opt, "--from"), parse_bound(to_opt, "--to")) {
            (Ok(f), Ok(t)) => (f, t),
            (Err(e), _) | (_, Err(e)) => return err_doc(&e.0),
        };
    let kinds: Option<Vec<String>> = {
        let items: Vec<String> = kinds_csv
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        if items.is_empty() {
            None
        } else {
            Some(items)
        }
    };
    if let Err(e) = check_selection(from_bound.as_ref(), to_bound.as_ref(), kinds.as_deref()) {
        return err_doc(&e.0);
    }
    let tape = match parse_tape_input(tape_json, "tape") {
        Ok(t) => t,
        Err(msg) => return err_doc(&msg),
    };
    let defects = validate_tape(&tape);
    if !defects.is_empty() {
        return err_doc(&format!("tape is invalid: {}", defects.join("; ")));
    }
    let sliced = match slice_tape(
        &tape,
        from_bound.map(|b| b.value),
        to_bound.map(|b| b.value),
        kinds,
    ) {
        Ok(s) => s,
        Err(SliceErrorOrDigest::Slice(e)) => return err_doc(&e.0),
        Err(SliceErrorOrDigest::Digest(e)) => return err_doc(&e.0),
    };
    let slice_digest = match tape_digest(&sliced) {
        Ok(d) => d,
        Err(e) => return err_doc(&e.0),
    };
    let slice_of = sliced
        .get("run")
        .and_then(|r| r.get("slice_of"))
        .cloned()
        .unwrap_or(Value::Null);
    let playback = render_tape(&sliced);
    let sliced_text = format!("{}\n", dumps_indent(&sliced));
    to_pretty_json(&object(vec![
        ("ok", Value::Bool(true)),
        ("digest", txt(&slice_digest)),
        ("slice_of", slice_of),
        ("playback", txt(&playback)),
        ("tape", sliced),
        ("tape_json", txt(&sliced_text)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_JSONL: &str = concat!(
        r#"{"type":"user","sessionId":"studio-001","timestamp":"2026-02-02T10:00:00Z","message":{"role":"user","content":"Check /Users/alice/infra/prod.env"}}"#,
        "\n",
        r#"{"type":"assistant","sessionId":"studio-001","timestamp":"2026-02-02T10:00:04Z","message":{"role":"assistant","content":[{"type":"tool_use","id":"t1","name":"Read","input":{"path":"/Users/alice/infra/prod.env"}}],"usage":{"input_tokens":100,"output_tokens":20}}}"#,
        "\n",
        r#"{"type":"user","sessionId":"studio-001","timestamp":"2026-02-02T10:00:05Z","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t1","content":"PORT=8080"}]}}"#,
        "\n",
        r#"{"type":"assistant","sessionId":"studio-001","timestamp":"2026-02-02T10:00:09Z","message":{"role":"assistant","content":[{"type":"text","text":"Checked prod.env."}],"usage":{"input_tokens":35,"output_tokens":15}}}"#,
        "\n"
    );

    #[test]
    fn convert_inspect_tamper_compare_and_slice_round_trip() {
        let conv = parse(&convert_jsonl_json(SAMPLE_JSONL)).unwrap();
        assert_eq!(conv.get("ok"), Some(&Value::Bool(true)));
        let digest = match conv.get("digest").unwrap() {
            Value::Str(t) => t.as_str().unwrap(),
            _ => panic!("digest"),
        };
        let tape_json = match conv.get("tape_json").unwrap() {
            Value::Str(t) => t.as_str().unwrap(),
            _ => panic!("tape_json"),
        };
        assert_eq!(
            conv.get("screen").unwrap().get("clean"),
            Some(&Value::Bool(true))
        );

        let insp = parse(&inspect_tape_json(&tape_json, &digest)).unwrap();
        assert_eq!(insp.get("verified"), Some(&Value::Bool(true)));

        let tampered = tape_json.replacen("Checked prod.env.", "Checked dev.env.", 1);
        let bad_insp = parse(&inspect_tape_json(&tampered, &digest)).unwrap();
        assert_eq!(bad_insp.get("verified"), Some(&Value::Bool(false)));

        let sliced = parse(&slice_tape_json(&tape_json, "0", "2", "")).unwrap();
        assert_eq!(sliced.get("ok"), Some(&Value::Bool(true)));
        assert_eq!(
            sliced.get("slice_of").unwrap().get("digest"),
            Some(&txt(&digest))
        );

        let sliced_json = match sliced.get("tape_json").unwrap() {
            Value::Str(t) => t.as_str().unwrap(),
            _ => panic!("sliced tape_json"),
        };
        let cmp = parse(&compare_tapes_json(&tape_json, &sliced_json)).unwrap();
        assert_eq!(cmp.get("ok"), Some(&Value::Bool(true)));

        let multi = parse(&convert_session_json(SAMPLE_JSONL, "auto", true)).unwrap();
        assert_eq!(multi.get("ok"), Some(&Value::Bool(true)));
        let multi_json = match multi.get("tape_json").unwrap() {
            Value::Str(t) => t.as_str().unwrap(),
            _ => panic!("multi tape_json"),
        };
        assert!(multi_json.contains("\"tool_class\": \"read_file\""));

        let html_res = parse(&export_html_from_tape(&multi_json)).unwrap();
        assert_eq!(html_res.get("ok"), Some(&Value::Bool(true)));
    }
}
