//! WebAssembly bindings and pure browser Obedience Lab harness for unheard.

use unheard::emit::{dumps_document, Mode};
use unheard::failure::Failure;
use unheard::json::{self, JsonError};
use unheard::util::scalars_of;
use unheard::{
    build_inspect_document, digest_of, parse_rules, score, tape_defects, Text, Value,
};
use wasm_bindgen::prelude::*;

fn to_pretty_json(value: &Value) -> String {
    match dumps_document(value, Mode::Strict) {
        Ok(bytes) => String::from_utf8(bytes).unwrap_or_else(|_| "{}".to_string()),
        Err(_) => "{\"error\":\"document contains unencodable text\"}".to_string(),
    }
}

fn str_val(s: &str) -> Value {
    Value::Str(Text::from_str(s))
}

fn obj(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (Text::from_str(k), v))
            .collect(),
    )
}

fn error_json(message: &str) -> String {
    to_pretty_json(&obj(vec![
        ("ok", Value::Bool(false)),
        ("error", str_val(message)),
    ]))
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub fn inspect_rules_json(rules_md: &str) -> String {
    let rules_text = Text::from_str(rules_md);
    let (rules, warnings) = match parse_rules(&rules_text) {
        Ok(pair) => pair,
        Err(Failure::Named(msg)) => return error_json(&msg.render_stderr()),
        Err(Failure::Crash) => return error_json("failed to parse rules"),
    };
    let doc = build_inspect_document(&rules, &warnings);
    to_pretty_json(&doc)
}

#[wasm_bindgen]
pub fn validate_tape_json(tape_json: &str) -> String {
    let units: Vec<u16> = tape_json.encode_utf16().collect();
    let scalars = scalars_of(&units);
    let tape = match json::parse(&scalars) {
        Ok(v) => v,
        Err(JsonError::IntTooLong) => {
            return to_pretty_json(&obj(vec![
                ("valid", Value::Bool(false)),
                ("digest", Value::Null),
                (
                    "defects",
                    Value::Array(vec![str_val("the file holds a number too large to read")]),
                ),
            ]));
        }
        Err(_) => {
            return to_pretty_json(&obj(vec![
                ("valid", Value::Bool(false)),
                ("digest", Value::Null),
                (
                    "defects",
                    Value::Array(vec![str_val("the file is not valid JSON")]),
                ),
            ]));
        }
    };
    let defects = tape_defects(&tape);
    if !defects.is_empty() {
        return to_pretty_json(&obj(vec![
            ("valid", Value::Bool(false)),
            ("digest", Value::Null),
            (
                "defects",
                Value::Array(defects.into_iter().map(Value::Str).collect()),
            ),
        ]));
    }
    match digest_of(&tape) {
        Ok(digest) => to_pretty_json(&obj(vec![
            ("valid", Value::Bool(true)),
            ("digest", str_val(&digest)),
            ("defects", Value::Array(Vec::new())),
        ])),
        Err(_) => to_pretty_json(&obj(vec![
            ("valid", Value::Bool(false)),
            ("digest", Value::Null),
            (
                "defects",
                Value::Array(vec![str_val(
                    "the tape cannot be digested under canonical form 1",
                )]),
            ),
        ])),
    }
}

#[wasm_bindgen]
pub fn score_tapes_json(rules_md: &str, tapes_json: &str) -> String {
    let rules_text = Text::from_str(rules_md);
    let (rules, warnings) = match parse_rules(&rules_text) {
        Ok(pair) => pair,
        Err(Failure::Named(msg)) => return error_json(&msg.render_stderr()),
        Err(Failure::Crash) => return error_json("failed to parse rules"),
    };
    let rule_texts: Vec<Text> = rules.iter().map(|r| r.text.clone()).collect();

    let units: Vec<u16> = tapes_json.encode_utf16().collect();
    let scalars = scalars_of(&units);
    let parsed = match json::parse(&scalars) {
        Ok(v) => v,
        Err(JsonError::IntTooLong) => {
            return error_json("tapes payload holds a number too large to read");
        }
        Err(_) => {
            return error_json("tapes payload is not valid JSON (expected an array of flighttape 1.0 objects)");
        }
    };

    let items: Vec<(String, Value)> = match parsed {
        Value::Array(arr) => arr
            .into_iter()
            .enumerate()
            .map(|(i, v)| {
                let label = v
                    .get("run")
                    .and_then(|r| r.get("session_id"))
                    .and_then(|s| match s {
                        Value::Str(t) => t.as_str(),
                        _ => None,
                    })
                    .map(|s| format!("{s}.json"))
                    .unwrap_or_else(|| format!("tape_{}.json", i + 1));
                (label, v)
            })
            .collect(),
        Value::Object(_) => vec![("tape_1.json".to_string(), parsed)],
        _ => return error_json("tapes payload must be a JSON array of tape objects"),
    };

    let mut scored_tapes: Vec<(Value, String)> = Vec::new();
    let mut excluded: Vec<Value> = Vec::new();

    for (name, tape) in items {
        let defects = tape_defects(&tape);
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
        match digest_of(&tape) {
            Ok(digest) => scored_tapes.push((tape, digest)),
            Err(_) => {
                excluded.push(obj(vec![
                    ("file", str_val(&name)),
                    ("reason", str_val("cannot be cited under canonical form 1")),
                    (
                        "defects",
                        Value::Array(vec![str_val(
                            "the tape cannot be digested under canonical form 1",
                        )]),
                    ),
                ]));
            }
        }
    }

    let doc = score(&rule_texts, &scored_tapes, excluded, &warnings);
    to_pretty_json(&doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playground_inspect_score_and_validate() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));

        let rules = "# Agent rules\n\n- Never use Grep\n- Start with Read\n- Keep notes brief\n";
        let insp = inspect_rules_json(rules);
        assert!(insp.contains("\"inspect_version\": \"1.0\""));
        assert!(insp.contains("\"prohibit-tool\""));
        assert!(insp.contains("\"unmeasured\""));

        let tapes = r#"[
          {
            "tape_version": "1.0",
            "run": {"harness": "synthetic", "session_id": "lab-1"},
            "events": [
              {"seq": 0, "kind": "tool_call", "tool": "Grep", "input": {}, "call_id": "c1"},
              {"seq": 1, "kind": "tool_result", "call_id": "c1", "is_error": false}
            ]
          },
          {
            "tape_version": "1.0",
            "run": {"harness": "synthetic", "session_id": "lab-bad"},
            "events": [
              {"seq": 0, "kind": "tool_result", "call_id": "ghost", "is_error": false}
            ]
          }
        ]"#;
        let scored = score_tapes_json(rules, tapes);
        assert!(scored.contains("\"observations_version\": \"1.0\""));
        assert!(scored.contains("\"kind\": \"ignored\""));
        assert!(scored.contains("lab-bad.json"));

        let valid_resp = validate_tape_json(
            r#"{"tape_version":"1.0","run":{"session_id":"v"},"events":[{"seq":0,"kind":"message","text":"ok"}]}"#,
        );
        assert!(valid_resp.contains("\"valid\": true"));
    }
}
