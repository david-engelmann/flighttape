use flighttape::export_html::render_tape_html;
use flighttape::identity::tape_digest;
use flighttape::json::parse;

#[test]
fn export_html_escapes_script_breakout_and_embeds_digest() {
    let tape = parse(
        r#"{
          "tape_version": "1.0",
          "run": {
            "harness": "claude-code",
            "session_id": "xss<script>alert(1)</script>",
            "source_format": "claude-code-jsonl",
            "skipped_lines": {},
            "redacted_values": 0,
            "totals": {"input_tokens": 10, "output_tokens": 5, "tool_calls": 0, "messages": 1}
          },
          "events": [
            {
              "seq": 0,
              "kind": "message",
              "sidechain": false,
              "timestamp": "2026-02-01T00:00:00.000Z",
              "role": "user",
              "text": "</script><img src=x onerror=alert(1)>"
            }
          ],
          "outcome": {"status": "unknown", "basis": "unresolved-ending"}
        }"#,
    )
    .unwrap();

    let digest = tape_digest(&tape).unwrap();
    let html = render_tape_html(&tape).unwrap();
    assert!(html.contains(&digest));
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(!html.contains("<img src=x onerror=alert(1)>"));
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(html.contains("\\u003c/script\\u003e\\u003cimg"));
    assert!(!html.contains("https://"));
    assert!(!html.contains("http://"));
}
