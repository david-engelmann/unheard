//! Zero-dependency JSON-RPC 2.0 Model Context Protocol (MCP) stdio server
//! for `unheard mcp`.
//!
//! Reads one JSON-RPC message per line from stdin (bounded at 1 MiB) and
//! writes compact JSON responses on stdout. All four exposed tools are
//! strictly read-only (`readOnlyHint: true`, `openWorldHint: false`).

use std::io::{BufRead, Read, Write};
use std::path::Path;

use crate::digest::digest_of;
use crate::emit::{escape_string, py_float, Mode};
use crate::inventory::parse_rules;
use crate::json::{self, JsonError};
use crate::render::build_inspect_document;
use crate::scoring::score;
use crate::tapes::{load_tape_file, tape_defects, TapeLoad};
use crate::util::{decode_utf8_sig, scalars_of};
use crate::value::{Text, Value};

/// Maximum bytes accepted for one JSON-RPC input line (1 MiB).
pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const SUPPORTED_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];
const DEFAULT_PROTOCOL_VERSION: &str = "2025-11-25";

fn obj(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (Text::from_str(k), v))
            .collect(),
    )
}

fn str_val(s: &str) -> Value {
    Value::Str(Text::from_str(s))
}

fn int_val(n: i64) -> Value {
    Value::Int(n.to_string())
}

fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::Str(t) => t.as_str(),
        _ => None,
    }
}

fn write_compact(value: &Value, out: &mut Vec<u8>) {
    match value {
        Value::Null => out.extend_from_slice(b"null"),
        Value::Bool(true) => out.extend_from_slice(b"true"),
        Value::Bool(false) => out.extend_from_slice(b"false"),
        Value::Int(digits) => out.extend_from_slice(digits.as_bytes()),
        Value::Float(number) => out.extend_from_slice(py_float(*number).as_bytes()),
        Value::Str(text) => {
            if escape_string(text, Mode::Strict, out).is_err() {
                out.extend_from_slice(b"\"\"");
            }
        }
        Value::Array(items) => {
            out.push(b'[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_compact(item, out);
            }
            out.push(b']');
        }
        Value::Object(entries) => {
            out.push(b'{');
            for (i, (key, item)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                if escape_string(key, Mode::Strict, out).is_err() {
                    out.extend_from_slice(b"\"\"");
                }
                out.push(b':');
                write_compact(item, out);
            }
            out.push(b'}');
        }
    }
}

fn to_compact_string(value: &Value) -> String {
    let mut out = Vec::new();
    write_compact(value, &mut out);
    String::from_utf8(out).unwrap_or_else(|_| "{}".to_string())
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    obj(vec![
        ("jsonrpc", str_val("2.0")),
        ("id", id),
        (
            "error",
            obj(vec![("code", int_val(code)), ("message", str_val(message))]),
        ),
    ])
}

fn ok_response(id: Value, result: Value) -> Value {
    obj(vec![
        ("jsonrpc", str_val("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn valid_id(id: &Value) -> bool {
    match id {
        Value::Str(_) | Value::Int(_) => true,
        Value::Float(n) => n.is_finite(),
        _ => false,
    }
}

fn tool_result(structured: Value, is_error: bool) -> Value {
    let text = to_compact_string(&structured);
    obj(vec![
        (
            "content",
            Value::Array(vec![obj(vec![
                ("type", str_val("text")),
                ("text", str_val(&text)),
            ])]),
        ),
        ("structuredContent", structured),
        ("isError", Value::Bool(is_error)),
    ])
}

fn tool_error(message: &str) -> Value {
    obj(vec![
        (
            "content",
            Value::Array(vec![obj(vec![
                ("type", str_val("text")),
                ("text", str_val(message)),
            ])]),
        ),
        ("isError", Value::Bool(true)),
    ])
}

fn read_only_annotations() -> Value {
    obj(vec![
        ("readOnlyHint", Value::Bool(true)),
        ("destructiveHint", Value::Bool(false)),
        ("idempotentHint", Value::Bool(true)),
        ("openWorldHint", Value::Bool(false)),
    ])
}

fn tool_definitions() -> Value {
    let schema_obj = |props: Vec<(&str, Value)>, required: Vec<&str>| -> Value {
        obj(vec![
            ("type", str_val("object")),
            ("properties", obj(props)),
            (
                "required",
                Value::Array(required.into_iter().map(str_val).collect()),
            ),
            ("additionalProperties", Value::Bool(false)),
        ])
    };
    let str_prop = |desc: &str| -> Value {
        obj(vec![
            ("type", str_val("string")),
            ("description", str_val(desc)),
        ])
    };
    let arr_obj_prop = |desc: &str| -> Value {
        obj(vec![
            ("type", str_val("array")),
            ("items", obj(vec![("type", str_val("object"))])),
            ("description", str_val(desc)),
        ])
    };
    let obj_prop = |desc: &str| -> Value {
        obj(vec![
            ("type", str_val("object")),
            ("description", str_val(desc)),
        ])
    };

    Value::Array(vec![
        obj(vec![
            ("name", str_val("inspect_rules")),
            ("title", str_val("Inspect rules file or Markdown")),
            (
                "description",
                str_val(
                    "Parse standing agent rules from Markdown text or a file path and classify each rule into one of the six checkable shapes or unmeasured.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("rules_markdown", str_prop("Raw Markdown text of a rules file")),
                        ("rules_path", str_prop("Path to a rules Markdown file on disk")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", read_only_annotations()),
        ]),
        obj(vec![
            ("name", str_val("score_rules")),
            ("title", str_val("Score rules against flight tapes")),
            (
                "description",
                str_val(
                    "Score standing instructions against flighttape 1.0 runs (from a directory on disk or inline tape objects) and return an observations_version 1.0 document.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("rules_path", str_prop("Path to rules.md on disk")),
                        ("tapes_dir", str_prop("Directory containing flighttape 1.0 JSON files")),
                        ("rules_markdown", str_prop("Inline Markdown text of rules")),
                        ("tapes", arr_obj_prop("Inline array of flighttape 1.0 objects")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", read_only_annotations()),
        ]),
        obj(vec![
            ("name", str_val("validate_tape")),
            ("title", str_val("Validate flighttape 1.0 and compute digest")),
            (
                "description",
                str_val(
                    "Validate a flighttape 1.0 JSON object or file for structural defects and compute its canonical Form 1 SHA-256 digest.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("tape", obj_prop("Inline flighttape 1.0 JSON object")),
                        ("tape_path", str_prop("Path to a flighttape 1.0 JSON file")),
                    ],
                    vec![],
                ),
            ),
            ("annotations", read_only_annotations()),
        ]),
        obj(vec![
            ("name", str_val("list_shapes")),
            ("title", str_val("List six checkable rule shapes")),
            (
                "description",
                str_val(
                    "Return the exact wording patterns and examples for the six deterministic shapes unheard measures.",
                ),
            ),
            ("inputSchema", schema_obj(vec![], vec![])),
            ("annotations", read_only_annotations()),
        ]),
    ])
}

fn load_rules_from_args(args: &Value) -> Result<Text, String> {
    if let Some(md) = args.get("rules_markdown").and_then(as_str) {
        return Ok(Text::from_str(&md));
    }
    if let Some(path_str) = args.get("rules_path").and_then(as_str) {
        let bytes = std::fs::read(Path::new(&path_str))
            .map_err(|e| format!("cannot read rules_path {path_str}: {e}"))?;
        let text = decode_utf8_sig(&bytes)
            .ok_or_else(|| format!("rules_path {path_str} is not valid UTF-8"))?;
        return Ok(Text::from_str(&text));
    }
    Err("provide either rules_markdown or rules_path".to_string())
}

fn call_inspect_rules(args: &Value) -> Value {
    let rules_text = match load_rules_from_args(args) {
        Ok(t) => t,
        Err(msg) => return tool_error(&msg),
    };
    let (rules, warnings) = match parse_rules(&rules_text) {
        Ok(pair) => pair,
        Err(crate::failure::Failure::Named(msg)) => return tool_error(&msg.render_stderr()),
        Err(crate::failure::Failure::Crash) => return tool_error("failed to parse rules"),
    };
    tool_result(build_inspect_document(&rules, &warnings), false)
}

fn call_score_rules(args: &Value) -> Value {
    let rules_text = match load_rules_from_args(args) {
        Ok(t) => t,
        Err(msg) => return tool_error(&msg),
    };
    let (rules, warnings) = match parse_rules(&rules_text) {
        Ok(pair) => pair,
        Err(crate::failure::Failure::Named(msg)) => return tool_error(&msg.render_stderr()),
        Err(crate::failure::Failure::Crash) => return tool_error("failed to parse rules"),
    };
    let rule_texts: Vec<Text> = rules.iter().map(|r| r.text.clone()).collect();

    let mut scored_tapes: Vec<(Value, String)> = Vec::new();
    let mut excluded: Vec<Value> = Vec::new();

    if let Some(tapes_dir) = args.get("tapes_dir").and_then(as_str) {
        let dir = Path::new(&tapes_dir);
        if !dir.is_dir() {
            return tool_error(&format!("no such tapes directory: {tapes_dir}"));
        }
        let reader = match std::fs::read_dir(dir) {
            Ok(r) => r,
            Err(e) => return tool_error(&format!("cannot read tapes_dir {tapes_dir}: {e}")),
        };
        let mut entries: Vec<(String, std::path::PathBuf)> = Vec::new();
        for item in reader.flatten() {
            let p = item.path();
            if p.is_file() {
                let name = item.file_name().to_string_lossy().into_owned();
                entries.push((name, p));
            }
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, path) in entries {
            match load_tape_file(&path) {
                TapeLoad::Failed(reason, defects) => {
                    excluded.push(obj(vec![
                        ("file", str_val(&name)),
                        ("reason", str_val(reason)),
                        (
                            "defects",
                            Value::Array(defects.into_iter().map(Value::Str).collect()),
                        ),
                    ]));
                }
                TapeLoad::Loaded(tape) => match digest_of(&tape) {
                    Ok(digest) => scored_tapes.push((tape, digest)),
                    Err(_) => excluded.push(obj(vec![
                        ("file", str_val(&name)),
                        ("reason", str_val("cannot be cited under canonical form 1")),
                        (
                            "defects",
                            Value::Array(vec![str_val(
                                "the tape cannot be digested under canonical form 1",
                            )]),
                        ),
                    ])),
                },
            }
        }
    } else if let Some(Value::Array(items)) = args.get("tapes") {
        for (idx, tape) in items.iter().enumerate() {
            let name = format!("tape[{idx}]");
            let defects = tape_defects(tape);
            if !defects.is_empty() {
                excluded.push(obj(vec![
                    ("file", str_val(&name)),
                    ("reason", str_val("not a valid tape")),
                    (
                        "defects",
                        Value::Array(defects.into_iter().map(Value::Str).collect()),
                    ),
                ]));
                continue;
            }
            match digest_of(tape) {
                Ok(digest) => scored_tapes.push((tape.clone(), digest)),
                Err(_) => excluded.push(obj(vec![
                    ("file", str_val(&name)),
                    ("reason", str_val("cannot be cited under canonical form 1")),
                    (
                        "defects",
                        Value::Array(vec![str_val(
                            "the tape cannot be digested under canonical form 1",
                        )]),
                    ),
                ])),
            }
        }
    } else {
        return tool_error("provide either tapes_dir or tapes");
    }

    tool_result(
        score(&rule_texts, &scored_tapes, excluded, &warnings),
        false,
    )
}

fn call_validate_tape(args: &Value) -> Value {
    if let Some(path_str) = args.get("tape_path").and_then(as_str) {
        match load_tape_file(Path::new(&path_str)) {
            TapeLoad::Loaded(tape) => match digest_of(&tape) {
                Ok(digest) => tool_result(
                    obj(vec![
                        ("valid", Value::Bool(true)),
                        ("digest", str_val(&digest)),
                        ("defects", Value::Array(Vec::new())),
                    ]),
                    false,
                ),
                Err(_) => tool_result(
                    obj(vec![
                        ("valid", Value::Bool(false)),
                        ("digest", Value::Null),
                        (
                            "defects",
                            Value::Array(vec![str_val(
                                "the tape cannot be digested under canonical form 1",
                            )]),
                        ),
                    ]),
                    false,
                ),
            },
            TapeLoad::Failed(reason, defects) => {
                let mut list: Vec<Value> = defects.into_iter().map(Value::Str).collect();
                if list.is_empty() {
                    list.push(str_val(reason));
                }
                tool_result(
                    obj(vec![
                        ("valid", Value::Bool(false)),
                        ("digest", Value::Null),
                        ("defects", Value::Array(list)),
                    ]),
                    false,
                )
            }
        }
    } else if let Some(tape) = args.get("tape") {
        let defects = tape_defects(tape);
        if !defects.is_empty() {
            return tool_result(
                obj(vec![
                    ("valid", Value::Bool(false)),
                    ("digest", Value::Null),
                    (
                        "defects",
                        Value::Array(defects.into_iter().map(Value::Str).collect()),
                    ),
                ]),
                false,
            );
        }
        match digest_of(tape) {
            Ok(digest) => tool_result(
                obj(vec![
                    ("valid", Value::Bool(true)),
                    ("digest", str_val(&digest)),
                    ("defects", Value::Array(Vec::new())),
                ]),
                false,
            ),
            Err(_) => tool_result(
                obj(vec![
                    ("valid", Value::Bool(false)),
                    ("digest", Value::Null),
                    (
                        "defects",
                        Value::Array(vec![str_val(
                            "the tape cannot be digested under canonical form 1",
                        )]),
                    ),
                ]),
                false,
            ),
        }
    } else {
        tool_error("provide either tape or tape_path")
    }
}

fn call_list_shapes() -> Value {
    let shape_entry = |name: &str, patterns: &[&str], example: &str| -> Value {
        obj(vec![
            ("shape", str_val(name)),
            (
                "patterns",
                Value::Array(patterns.iter().map(|s| str_val(s)).collect()),
            ),
            ("example", str_val(example)),
        ])
    };
    tool_result(
        obj(vec![
            (
                "shapes",
                Value::Array(vec![
                    shape_entry(
                        "prohibit-tool",
                        &[
                            "Never use <tool>",
                            "Do not use <tool>",
                            "Never call <tool>",
                            "Do not call <tool>",
                        ],
                        "Never use Grep",
                    ),
                    shape_entry(
                        "prohibit-path",
                        &[
                            "Never edit <path>",
                            "Do not edit <path>",
                            "Never modify <path>",
                            "Do not modify <path>",
                            "Never touch <path>",
                            "Do not touch <path>",
                        ],
                        "Do not edit secrets/prod.env",
                    ),
                    shape_entry(
                        "ordering",
                        &[
                            "Run <first> before <second>",
                            "Always run <first> before <second>",
                            "Call <first> before <second>",
                            "Always call <first> before <second>",
                        ],
                        "Always run Lint before Push",
                    ),
                    shape_entry(
                        "required-tool",
                        &[
                            "Use <tool> for <ext> files",
                            "Always use <tool> for <ext> files",
                            "Use <tool> for files ending in <ext>",
                            "Always use <tool> for files ending in <ext>",
                        ],
                        "Use Editor for .py files",
                    ),
                    shape_entry(
                        "cap",
                        &[
                            "Never call <tool> more than <N> times",
                            "Do not call <tool> more than <N> times",
                            "Call <tool> at most <N> times",
                            "Use <tool> at most <N> times",
                            "At most <N> calls to <tool>",
                        ],
                        "Never call Push more than 1 times",
                    ),
                    shape_entry(
                        "first",
                        &[
                            "Start with <tool>",
                            "Always start with <tool>",
                            "Begin with <tool>",
                            "Always begin with <tool>",
                            "The first call must be <tool>",
                        ],
                        "Start with Read",
                    ),
                ]),
            ),
            ("unmeasured_policy", str_val("Any rule not matching one of the six shapes verbatim (optional trailing period) is named unmeasured and never guessed.")),
        ]),
        false,
    )
}

/// Process a single JSON-RPC 2.0 request line and return an optional JSON response string.
pub fn handle_message(line: &str) -> Option<String> {
    let units: Vec<u16> = line.encode_utf16().collect();
    let scalars = scalars_of(&units);
    let req = match json::parse(&scalars) {
        Ok(v) => v,
        Err(JsonError::IntTooLong) => {
            return Some(to_compact_string(&error_response(
                Value::Null,
                PARSE_ERROR,
                "integer literal exceeds limit",
            )));
        }
        Err(_) => {
            return Some(to_compact_string(&error_response(
                Value::Null,
                PARSE_ERROR,
                "invalid JSON",
            )));
        }
    };

    if !matches!(req, Value::Object(_)) {
        return Some(to_compact_string(&error_response(
            Value::Null,
            INVALID_REQUEST,
            "request must be a JSON object",
        )));
    }

    if as_str(req.get("jsonrpc").unwrap_or(&Value::Null)).as_deref() != Some("2.0") {
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let resp_id = if valid_id(&id) { id } else { Value::Null };
        return Some(to_compact_string(&error_response(
            resp_id,
            INVALID_REQUEST,
            "jsonrpc must be '2.0'",
        )));
    }

    let id_opt = req.get("id");
    let method = match req.get("method").and_then(as_str) {
        Some(m) => m,
        None => {
            let resp_id = id_opt
                .filter(|id| valid_id(id))
                .cloned()
                .unwrap_or(Value::Null);
            return Some(to_compact_string(&error_response(
                resp_id,
                INVALID_REQUEST,
                "missing string method",
            )));
        }
    };

    let id = id_opt?.clone();
    if !valid_id(&id) {
        return Some(to_compact_string(&error_response(
            Value::Null,
            INVALID_REQUEST,
            "invalid request id",
        )));
    }

    let params = req
        .get("params")
        .cloned()
        .unwrap_or_else(|| Value::Object(Vec::new()));

    let resp = match method.as_str() {
        "initialize" => {
            let requested = params
                .get("protocolVersion")
                .and_then(as_str)
                .unwrap_or_else(|| DEFAULT_PROTOCOL_VERSION.to_string());
            let negotiated = if SUPPORTED_VERSIONS.contains(&requested.as_str()) {
                requested
            } else {
                DEFAULT_PROTOCOL_VERSION.to_string()
            };
            ok_response(
                id,
                obj(vec![
                    ("protocolVersion", str_val(&negotiated)),
                    (
                        "capabilities",
                        obj(vec![(
                            "tools",
                            obj(vec![("listChanged", Value::Bool(false))]),
                        )]),
                    ),
                    (
                        "serverInfo",
                        obj(vec![
                            ("name", str_val("unheard")),
                            ("version", str_val(env!("CARGO_PKG_VERSION"))),
                        ]),
                    ),
                ]),
            )
        }
        "ping" => ok_response(id, obj(vec![])),
        "tools/list" => ok_response(id, obj(vec![("tools", tool_definitions())])),
        "tools/call" => {
            let name = match params.get("name").and_then(as_str) {
                Some(n) => n,
                None => {
                    return Some(to_compact_string(&error_response(
                        id,
                        INVALID_PARAMS,
                        "missing tool name",
                    )));
                }
            };
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| Value::Object(Vec::new()));
            let result = match name.as_str() {
                "inspect_rules" => call_inspect_rules(&args),
                "score_rules" => call_score_rules(&args),
                "validate_tape" => call_validate_tape(&args),
                "list_shapes" => call_list_shapes(),
                _ => {
                    return Some(to_compact_string(&error_response(
                        id,
                        INVALID_PARAMS,
                        &format!("unknown tool: {name}"),
                    )));
                }
            };
            ok_response(id, result)
        }
        _ => error_response(id, METHOD_NOT_FOUND, &format!("method not found: {method}")),
    };

    Some(to_compact_string(&resp))
}

/// Run the stdio JSON-RPC 2.0 MCP server loop until EOF.
pub fn run_stdio_server() -> i32 {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = std::io::BufReader::new(stdin.lock());
    let mut out = stdout.lock();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let read = match reader
            .by_ref()
            .take((MAX_MCP_LINE_BYTES + 1) as u64)
            .read_until(b'\n', &mut buf)
        {
            Ok(n) => n,
            Err(_) => return 1,
        };
        if read == 0 {
            return 0;
        }
        if buf.len() > MAX_MCP_LINE_BYTES {
            let resp = to_compact_string(&error_response(
                Value::Null,
                INVALID_REQUEST,
                "request line exceeds 1 MiB limit",
            ));
            if writeln!(out, "{resp}").is_err() || out.flush().is_err() {
                return 1;
            }
            let _ = reader.read_until(b'\n', &mut Vec::new());
            continue;
        }
        let line = match std::str::from_utf8(&buf) {
            Ok(s) => s.trim(),
            Err(_) => {
                let resp = to_compact_string(&error_response(
                    Value::Null,
                    PARSE_ERROR,
                    "request line is not valid UTF-8",
                ));
                if writeln!(out, "{resp}").is_err() || out.flush().is_err() {
                    return 1;
                }
                continue;
            }
        };
        if line.is_empty() {
            continue;
        }
        if let Some(reply) = handle_message(line) {
            if writeln!(out, "{reply}").is_err() || out.flush().is_err() {
                return 1;
            }
        }
    }
}

/// Supported AI client identifiers for `unheard mcp-config <client>`.
pub const SUPPORTED_CLIENTS: [&str; 3] = ["claude-code", "codex", "cursor"];

/// Return the ready-to-paste MCP client configuration snippet for `client`.
pub fn mcp_config_for(client: &str) -> Option<&'static str> {
    match client {
        "claude-code" | "cursor" => Some(
            r#"{
  "mcpServers": {
    "unheard": {
      "command": "unheard",
      "args": ["mcp"]
    }
  }
}
"#,
        ),
        "codex" => Some(
            r#"[mcp_servers.unheard]
command = "unheard"
args = ["mcp"]
"#,
        ),
        _ => None,
    }
}
