use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use flighttape::json::parse;
use flighttape::value::{Text, Value};

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_flighttape")
}

struct TmpDir(PathBuf);

impl TmpDir {
    fn new(name: &str) -> Self {
        let mut dir = std::env::temp_dir();
        let pid = std::process::id();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        dir.push(format!("flighttape-mcp-test-{name}-{pid}-{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        TmpDir(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TmpDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn send_recv(stdin: &mut impl Write, reader: &mut impl BufRead, line: &str) -> Value {
    writeln!(stdin, "{line}").unwrap();
    stdin.flush().unwrap();
    let mut resp = String::new();
    reader.read_line(&mut resp).unwrap();
    parse(resp.trim()).expect("valid JSON-RPC response")
}

#[test]
fn mcp_stdio_round_trip_all_seven_tools_and_guards() {
    let tmp = TmpDir::new("roundtrip");
    let tape_a = tmp.path("a.tape.json");
    let tape_b = tmp.path("b.tape.json");
    let tape_a_str = tape_a.to_str().unwrap().replace('\\', "\\\\");
    let tape_b_str = tape_b.to_str().unwrap().replace('\\', "\\\\");
    let session_a =
        concat!(env!("CARGO_MANIFEST_DIR"), "/examples/session-a.jsonl").replace('\\', "\\\\");
    let session_b =
        concat!(env!("CARGO_MANIFEST_DIR"), "/examples/session-b.jsonl").replace('\\', "\\\\");
    let dir_str = tmp.0.to_str().unwrap().replace('\\', "\\\\");

    let mut child = Command::new(bin_path())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let mut stdin = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());

    // 1. initialize
    let init = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","clientInfo":{"name":"test","version":"1.0"}}}"#,
    );
    let result = init.get("result").unwrap();
    assert_eq!(
        result.get("serverInfo").unwrap().get("name"),
        Some(&Value::Str(Text::from_str("flighttape")))
    );

    // 2. notification emits nothing; ping responds
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
    )
    .unwrap();
    let ping = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#,
    );
    assert!(ping.get("result").is_some());

    // 3. tools/list has 7 tools with expected readOnlyHint annotations
    let list = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#,
    );
    let tools = list
        .get("result")
        .unwrap()
        .get("tools")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(tools.len(), 8);
    for tool in tools {
        let name = tool.get("name").unwrap();
        let ro = tool
            .get("annotations")
            .unwrap()
            .get("readOnlyHint")
            .unwrap();
        if name == &Value::Str(Text::from_str("convert_session"))
            || name == &Value::Str(Text::from_str("export_tape_html"))
        {
            assert_eq!(ro, &Value::Bool(false));
        } else {
            assert_eq!(ro, &Value::Bool(true));
        }
    }

    // 4. convert_session writes both example tapes atomically
    let conv_a = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"convert_session","arguments":{{"source_path":"{session_a}","output_path":"{tape_a_str}"}}}}}}"#
        ),
    );
    let conv_a_sc = conv_a
        .get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap();
    let digest_a = match conv_a_sc.get("digest").unwrap() {
        Value::Str(t) => t.as_str().unwrap(),
        _ => panic!("digest string"),
    };
    assert_eq!(
        digest_a,
        "a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79"
    );

    let conv_b = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"convert_session","arguments":{{"source_path":"{session_b}","output_path":"{tape_b_str}"}}}}}}"#
        ),
    );
    assert_eq!(
        conv_b.get("result").unwrap().get("isError"),
        Some(&Value::Bool(false))
    );

    // 5. validate_tape, digest_tape, play_tape, screen_tape
    let val = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{{"name":"validate_tape","arguments":{{"path":"{tape_a_str}"}}}}}}"#
        ),
    );
    assert_eq!(
        val.get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap()
            .get("valid"),
        Some(&Value::Bool(true))
    );

    let ver = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{{"name":"digest_tape","arguments":{{"path":"{tape_a_str}","expected":"{digest_a}"}}}}}}"#
        ),
    );
    assert_eq!(
        ver.get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap()
            .get("matched"),
        Some(&Value::Bool(true))
    );

    let play = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{{"name":"play_tape","arguments":{{"path":"{tape_a_str}"}}}}}}"#
        ),
    );
    let transcript = match play
        .get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap()
        .get("transcript")
        .unwrap()
    {
        Value::Str(t) => t.as_str().unwrap(),
        _ => panic!("transcript string"),
    };
    assert!(transcript.contains("readme-example-001"));

    let screen = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"screen_tape","arguments":{{"path":"{tape_a_str}"}}}}}}"#
        ),
    );
    assert_eq!(
        screen
            .get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap()
            .get("clean"),
        Some(&Value::Bool(true))
    );

    // 6. compare_tapes and rollup_tapes
    let cmp = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{{"name":"compare_tapes","arguments":{{"first_path":"{tape_a_str}","second_path":"{tape_b_str}"}}}}}}"#
        ),
    );
    assert_eq!(
        cmp.get("result").unwrap().get("isError"),
        Some(&Value::Bool(false))
    );

    let roll = send_recv(
        &mut stdin,
        &mut reader,
        &format!(
            r#"{{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{{"name":"rollup_tapes","arguments":{{"directory":"{dir_str}"}}}}}}"#
        ),
    );
    assert_eq!(
        roll.get("result")
            .unwrap()
            .get("structuredContent")
            .unwrap()
            .get("counts")
            .unwrap()
            .get("tapes"),
        Some(&Value::Int("2".to_string()))
    );

    // 7. Error handling: malformed JSON, unknown method, oversized frame (>1 MiB), lone surrogate id
    let bad_json = send_recv(&mut stdin, &mut reader, "{not-json");
    assert_eq!(
        bad_json.get("error").unwrap().get("code"),
        Some(&Value::Int("-32700".to_string()))
    );

    let unknown_method = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":12,"method":"bogus/method"}"#,
    );
    assert_eq!(
        unknown_method.get("error").unwrap().get("code"),
        Some(&Value::Int("-32601".to_string()))
    );

    let surrogate_id = send_recv(
        &mut stdin,
        &mut reader,
        r#"{"jsonrpc":"2.0","id":"\ud800","method":"ping"}"#,
    );
    assert_eq!(
        surrogate_id.get("error").unwrap().get("code"),
        Some(&Value::Int("-32600".to_string()))
    );

    let oversized = format!(
        r#"{{"jsonrpc":"2.0","id":13,"method":"ping","pad":"{}"}}"#,
        "x".repeat(1024 * 1024 + 64)
    );
    let too_big = send_recv(&mut stdin, &mut reader, &oversized);
    assert_eq!(
        too_big.get("error").unwrap().get("code"),
        Some(&Value::Int("-32600".to_string()))
    );

    drop(stdin);
    let status = child.wait().unwrap();
    assert!(status.success());
}
