//! UH-140: Read-only stdio MCP server (`unheard mcp`) and `mcp-config` tests.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use unheard::json;
use unheard::mcp::handle_message;
use unheard::value::Value;

fn parse_json(raw: &str) -> Value {
    let scalars: Vec<u32> = raw.chars().map(|c| c as u32).collect();
    json::parse(&scalars).expect("valid json")
}

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

#[test]
fn mcp_initialize_list_and_all_four_tools() {
    let init = handle_message(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#)
        .expect("init reply");
    let init_val = parse_json(&init);
    assert_eq!(
        init_val
            .get("result")
            .and_then(|r| r.get("serverInfo"))
            .and_then(|s| s.get("name")),
        Some(&Value::Str(unheard::Text::from_str("unheard")))
    );

    assert!(handle_message(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());

    let list = handle_message(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
        .expect("tools/list reply");
    let list_val = parse_json(&list);
    let tools = list_val
        .get("result")
        .and_then(|r| r.get("tools"))
        .and_then(|t| t.as_array())
        .expect("tools array");
    assert_eq!(tools.len(), 4);
    for tool in tools {
        let ann = tool.get("annotations").expect("annotations");
        assert_eq!(ann.get("readOnlyHint"), Some(&Value::Bool(true)));
        assert_eq!(ann.get("openWorldHint"), Some(&Value::Bool(false)));
    }

    let inspect = handle_message(
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"inspect_rules","arguments":{"rules_markdown":"\# Rules\n\n- Never use Grep\n- Keep notes brief"}}}"#.replace("\\#", "#").as_str(),
    )
    .expect("inspect reply");
    let inspect_val = parse_json(&inspect);
    let structured = inspect_val
        .get("result")
        .and_then(|r| r.get("structuredContent"))
        .expect("structured");
    assert_eq!(
        structured.get("summary").and_then(|s| s.get("checkable")),
        Some(&Value::Int("1".to_string()))
    );

    let rules_path = repo_path("examples/rules.md");
    let tapes_dir = repo_path("examples/tapes");
    let score_req = format!(
        r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"score_rules","arguments":{{"rules_path":"{}","tapes_dir":"{}"}}}}}}"#,
        rules_path.to_string_lossy().replace('\\', "\\\\"),
        tapes_dir.to_string_lossy().replace('\\', "\\\\"),
    );
    let score_reply = parse_json(&handle_message(&score_req).expect("score reply"));
    let score_struct = score_reply
        .get("result")
        .and_then(|r| r.get("structuredContent"))
        .expect("structured");
    assert_eq!(
        score_struct.get("tapes").and_then(|t| t.get("scored")),
        Some(&Value::Int("3".to_string()))
    );

    let tape_path = repo_path("examples/tapes/tape_c_clean.json");
    let validate_req = format!(
        r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"validate_tape","arguments":{{"tape_path":"{}"}}}}}}"#,
        tape_path.to_string_lossy().replace('\\', "\\\\"),
    );
    let validate_reply = parse_json(&handle_message(&validate_req).expect("validate reply"));
    assert_eq!(
        validate_reply
            .get("result")
            .and_then(|r| r.get("structuredContent"))
            .and_then(|s| s.get("valid")),
        Some(&Value::Bool(true))
    );

    let shapes_reply = parse_json(
        &handle_message(r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"list_shapes","arguments":{}}}"#)
            .expect("shapes reply"),
    );
    let shapes = shapes_reply
        .get("result")
        .and_then(|r| r.get("structuredContent"))
        .and_then(|s| s.get("shapes"))
        .and_then(|a| a.as_array())
        .expect("shapes array");
    assert_eq!(shapes.len(), 6);
}

#[test]
fn mcp_stdio_subprocess_roundtrip_and_mcp_config() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_unheard"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn unheard mcp");

    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":1,"method":"ping"}}"#).unwrap();
    }
    let output = child.wait_with_output().expect("wait");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf8");
    let val = parse_json(stdout.trim());
    assert_eq!(val.get("id"), Some(&Value::Int("1".to_string())));

    for client in ["claude-code", "codex", "cursor"] {
        let out = Command::new(env!("CARGO_BIN_EXE_unheard"))
            .args(["mcp-config", client])
            .output()
            .expect("mcp-config");
        assert!(out.status.success());
        let txt = String::from_utf8(out.stdout).expect("utf8");
        assert!(txt.contains("unheard"));
    }
}
