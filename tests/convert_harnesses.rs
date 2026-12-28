use std::path::Path;

use flighttape::convert::{
    classify_tool, convert_bytes_with, convert_file_with, detect_harness, ConvertOptions, Harness,
};
use flighttape::identity::tape_digest;
use flighttape::screen::screen_tape;
use flighttape::validate::validate_tape;
use flighttape::value::{Text, Value};

fn str_at(val: &Value, key: &str) -> Option<String> {
    match val.get(key) {
        Some(Value::Str(t)) => t.as_str(),
        _ => None,
    }
}

#[test]
fn classify_tool_maps_cross_harness_names_and_mcp() {
    assert_eq!(classify_tool("Bash"), "shell");
    assert_eq!(classify_tool("exec_command"), "shell");
    assert_eq!(classify_tool("run_shell_command"), "shell");
    assert_eq!(classify_tool("shell"), "shell");
    assert_eq!(classify_tool("Read"), "read_file");
    assert_eq!(classify_tool("view_file"), "read_file");
    assert_eq!(classify_tool("Edit"), "edit_file");
    assert_eq!(classify_tool("apply_patch"), "edit_file");
    assert_eq!(classify_tool("Grep"), "search");
    assert_eq!(classify_tool("WebFetch"), "web_fetch");
    assert_eq!(classify_tool("invoke_subagent"), "agent");
    assert_eq!(
        classify_tool("mcp__github__list_prs"),
        "mcp:github.list_prs"
    );
    assert_eq!(
        classify_tool("mcp:flighttape.digest_tape"),
        "mcp:flighttape.digest_tape"
    );
    assert_eq!(classify_tool("custom_widget"), "other");
}

#[test]
fn auto_detect_and_convert_all_four_harnesses_cleanly() {
    let fixtures = [
        (
            "tests/fixtures/claude_session_synthetic.jsonl",
            Harness::ClaudeCode,
            "claude-code",
            "claude-code-jsonl",
        ),
        (
            "tests/fixtures/codex_session_synthetic.jsonl",
            Harness::Codex,
            "codex",
            "codex-jsonl",
        ),
        (
            "tests/fixtures/gemini_session_synthetic.json",
            Harness::Gemini,
            "gemini",
            "gemini-json",
        ),
        (
            "tests/fixtures/openai_session_synthetic.jsonl",
            Harness::OpenAiJsonl,
            "openai-jsonl",
            "openai-jsonl",
        ),
    ];

    let mut shell_classes = Vec::new();
    for (rel, expected_enum, expected_harness, expected_format) in fixtures {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(detect_harness(&bytes), expected_enum, "fixture {rel}");

        let opts = ConvertOptions {
            harness: Harness::Auto,
            classify_tools: true,
        };
        let tape = convert_file_with(&path, opts).unwrap();
        let defects = validate_tape(&tape);
        assert!(defects.is_empty(), "{rel} defects: {defects:?}");

        let run = tape.get("run").unwrap();
        assert_eq!(str_at(run, "harness").as_deref(), Some(expected_harness));
        assert_eq!(
            str_at(run, "source_format").as_deref(),
            Some(expected_format)
        );

        let report = screen_tape(&tape).unwrap();
        assert_eq!(report.get("clean"), Some(&Value::Bool(true)), "{rel}");

        let digest_a = tape_digest(&tape).unwrap();
        let digest_b = tape_digest(&convert_bytes_with(&bytes, opts)).unwrap();
        assert_eq!(digest_a, digest_b, "digest stability for {rel}");

        let events = tape.get("events").unwrap().as_array().unwrap();
        let first_call = events
            .iter()
            .find(|e| str_at(e, "kind").as_deref() == Some("tool_call"))
            .expect("fixture has tool_call");
        let cls = str_at(first_call, "tool_class").expect("tool_class emitted");
        if expected_enum != Harness::ClaudeCode {
            shell_classes.push(cls);
        }
    }

    assert_eq!(shell_classes, vec!["shell", "shell", "shell"]);
}

#[test]
fn validator_rejects_empty_tool_class_and_accepts_omitted() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/codex_session_synthetic.jsonl");
    let mut tape = convert_file_with(
        &path,
        ConvertOptions {
            harness: Harness::Codex,
            classify_tools: false,
        },
    )
    .unwrap();
    assert!(validate_tape(&tape).is_empty());

    if let Value::Object(pairs) = &mut tape {
        for (k, v) in pairs.iter_mut() {
            if k == &"events" {
                if let Value::Array(events) = v {
                    for ev in events.iter_mut() {
                        if let Value::Object(ep) = ev {
                            if ep.iter().any(|(ek, evv)| {
                                ek == &"kind" && evv == &Value::Str(Text::from_str("tool_call"))
                            }) {
                                ep.push((
                                    Text::from_str("tool_class"),
                                    Value::Str(Text::from_str("")),
                                ));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    let defects = validate_tape(&tape);
    assert!(defects.iter().any(|d| d.contains("tool_class")));
}

#[test]
fn codex_mcp_tool_class_is_normalized() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/codex_session_synthetic.jsonl");
    let tape = convert_file_with(
        &path,
        ConvertOptions {
            harness: Harness::Auto,
            classify_tools: true,
        },
    )
    .unwrap();
    let events = tape.get("events").unwrap().as_array().unwrap();
    let mcp_call = events
        .iter()
        .find(|e| str_at(e, "tool").as_deref() == Some("mcp__github__list_prs"))
        .expect("codex mcp call");
    assert_eq!(
        str_at(mcp_call, "tool_class").as_deref(),
        Some("mcp:github.list_prs")
    );
}
