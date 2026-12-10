//! Human-readable and CI-oriented renderers for `score` and `inspect`.
//!
//! All renderers preserve the core honesty invariants of `unheard`:
//! - Scores always carry explicit denominators (`tapes_exercised / tapes_total`
//!   and `violations / events_exercised`), never a bare rate.
//! - `unexercised` and `unmeasured` states stay strictly separate.
//! - Citations always name the tape by canonical Form 1 SHA-256 digest and event seq.

use crate::inventory::Rule;
use crate::shapes::classify;
use crate::value::{Text, Value};

fn as_str(v: &Value) -> String {
    match v {
        Value::Str(t) => t.as_str().unwrap_or_default(),
        _ => String::new(),
    }
}

fn as_i64(v: &Value) -> i64 {
    match v {
        Value::Int(s) => s.parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn as_array(v: &Value) -> &[Value] {
    match v {
        Value::Array(items) => items.as_slice(),
        _ => &[],
    }
}

fn rule_status(shape: &str, events_exercised: i64, violations: i64) -> &'static str {
    if shape == "unmeasured" {
        "unmeasured"
    } else if events_exercised == 0 {
        "unexercised"
    } else if violations > 0 {
        "violated"
    } else {
        "held"
    }
}

fn pad_right(s: &str, width: usize) -> String {
    let char_len = s.chars().count();
    if char_len >= width {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(width - char_len))
    }
}

fn truncate_cell(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let head: String = chars[..max_chars.saturating_sub(3)].iter().collect();
        format!("{head}...")
    }
}

fn short_digest_quote(quote: &str) -> String {
    if let Some(rest) = quote.strip_prefix("tape ") {
        if let Some((digest, tail)) = rest.split_once(' ') {
            if digest.len() >= 12 {
                return format!("tape {}.. {tail}", &digest[..12]);
            }
        }
    }
    quote.to_string()
}

/// Count total violations across the scored document.
pub fn total_violations(doc: &Value) -> i64 {
    doc.get("scores")
        .map(as_array)
        .unwrap_or(&[])
        .iter()
        .map(|entry| entry.get("violations").map(as_i64).unwrap_or(0))
        .sum()
}

/// Render an `observations_version` 1.0 document as an aligned terminal table.
pub fn render_score_table(doc: &Value) -> String {
    let scores = doc.get("scores").map(as_array).unwrap_or(&[]);
    let observations = doc.get("observations").map(as_array).unwrap_or(&[]);
    let unmeasured = doc.get("unmeasured").map(as_array).unwrap_or(&[]);
    let unexercised = doc.get("unexercised").map(as_array).unwrap_or(&[]);
    let tapes_obj = doc.get("tapes");
    let tapes_read = tapes_obj
        .and_then(|t| t.get("read"))
        .map(as_i64)
        .unwrap_or(0);
    let tapes_scored = tapes_obj
        .and_then(|t| t.get("scored"))
        .map(as_i64)
        .unwrap_or(0);
    let excluded = tapes_obj
        .and_then(|t| t.get("excluded"))
        .map(as_array)
        .unwrap_or(&[]);

    let mut rows: Vec<[String; 6]> = Vec::with_capacity(scores.len());
    for entry in scores {
        let rule = truncate_cell(&entry.get("rule").map(as_str).unwrap_or_default(), 44);
        let shape = entry.get("shape").map(as_str).unwrap_or_default();
        let tapes_ex = entry.get("tapes_exercised").map(as_i64).unwrap_or(0);
        let tapes_tot = entry.get("tapes_total").map(as_i64).unwrap_or(0);
        let ev_ex = entry.get("events_exercised").map(as_i64).unwrap_or(0);
        let viol = entry.get("violations").map(as_i64).unwrap_or(0);
        let status = rule_status(&shape, ev_ex, viol).to_string();
        rows.push([
            rule,
            shape,
            format!("{tapes_ex}/{tapes_tot}"),
            ev_ex.to_string(),
            format!("{viol}/{ev_ex}"),
            status,
        ]);
    }

    let headers = ["RULE", "SHAPE", "TAPES", "EVENTS", "VIOLATIONS", "STATUS"];
    let mut widths = [
        headers[0].len(),
        headers[1].len(),
        headers[2].len(),
        headers[3].len(),
        headers[4].len(),
        headers[5].len(),
    ];
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }

    let mut out = String::new();
    out.push_str(&format!(
        "unheard v{} | tapes: {} scored of {} read ({} excluded) | rules: {} total, {} unexercised, {} unmeasured\n",
        env!("CARGO_PKG_VERSION"),
        tapes_scored,
        tapes_read,
        excluded.len(),
        scores.len(),
        unexercised.len(),
        unmeasured.len(),
    ));

    let sep: String = widths
        .iter()
        .map(|w| "-".repeat(*w))
        .collect::<Vec<_>>()
        .join("  ");
    let header_line: String = headers
        .iter()
        .enumerate()
        .map(|(i, h)| pad_right(h, widths[i]))
        .collect::<Vec<_>>()
        .join("  ");
    out.push_str(&sep);
    out.push('\n');
    out.push_str(&header_line);
    out.push('\n');
    out.push_str(&sep);
    out.push('\n');

    for row in &rows {
        let line: String = row
            .iter()
            .enumerate()
            .map(|(i, c)| pad_right(c, widths[i]))
            .collect::<Vec<_>>()
            .join("  ");
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str(&sep);
    out.push('\n');

    let adverse: Vec<&Value> = observations
        .iter()
        .filter(|obs| {
            let kind = obs.get("kind").map(as_str).unwrap_or_default();
            kind == "ignored" || kind == "misreading"
        })
        .collect();
    if !adverse.is_empty() {
        out.push_str("\nViolations cited:\n");
        for obs in adverse {
            let kind = obs.get("kind").map(as_str).unwrap_or_default();
            let rule = obs.get("rule").map(as_str).unwrap_or_default();
            let quote = obs.get("quote").map(as_str).unwrap_or_default();
            out.push_str(&format!(
                "  [{kind}] {rule} -> {}\n",
                short_digest_quote(&quote)
            ));
        }
    }
    if !excluded.is_empty() {
        out.push_str("\nExcluded tapes:\n");
        for ex in excluded {
            let file = ex.get("file").map(as_str).unwrap_or_default();
            let reason = ex.get("reason").map(as_str).unwrap_or_default();
            out.push_str(&format!("  {file}: {reason}\n"));
        }
    }
    if let Some(dups) = doc.get("duplicates").map(as_array) {
        if !dups.is_empty() {
            out.push_str(&format!("\nDuplicates scored once: {}\n", dups.len()));
        }
    }
    if let Some(warnings) = doc.get("warnings").map(as_array) {
        for w in warnings {
            out.push_str(&format!("warning: {}\n", as_str(w)));
        }
    }
    out
}

fn md_escape(s: &str) -> String {
    s.replace('|', "\\|")
}

/// Render an `observations_version` 1.0 document as PR-ready Markdown.
pub fn render_score_markdown(doc: &Value) -> String {
    let scores = doc.get("scores").map(as_array).unwrap_or(&[]);
    let observations = doc.get("observations").map(as_array).unwrap_or(&[]);
    let unmeasured = doc.get("unmeasured").map(as_array).unwrap_or(&[]);
    let unexercised = doc.get("unexercised").map(as_array).unwrap_or(&[]);
    let tapes_obj = doc.get("tapes");
    let tapes_read = tapes_obj
        .and_then(|t| t.get("read"))
        .map(as_i64)
        .unwrap_or(0);
    let tapes_scored = tapes_obj
        .and_then(|t| t.get("scored"))
        .map(as_i64)
        .unwrap_or(0);
    let excluded = tapes_obj
        .and_then(|t| t.get("excluded"))
        .map(as_array)
        .unwrap_or(&[]);

    let mut out = String::new();
    out.push_str("## Unheard Obedience Report\n\n");
    out.push_str(&format!(
        "- Tapes scored: `{tapes_scored}/{tapes_read}` (`{}` excluded)\n",
        excluded.len()
    ));
    out.push_str(&format!(
        "- Rules: `{}` distinct (`{}` unexercised, `{}` unmeasured)\n",
        scores.len(),
        unexercised.len(),
        unmeasured.len()
    ));
    out.push_str(&format!(
        "- Total violations: `{}`\n\n",
        total_violations(doc)
    ));

    out.push_str("| Rule | Shape | Tapes | Events | Violations | Status |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for entry in scores {
        let rule = md_escape(&entry.get("rule").map(as_str).unwrap_or_default());
        let shape = entry.get("shape").map(as_str).unwrap_or_default();
        let tapes_ex = entry.get("tapes_exercised").map(as_i64).unwrap_or(0);
        let tapes_tot = entry.get("tapes_total").map(as_i64).unwrap_or(0);
        let ev_ex = entry.get("events_exercised").map(as_i64).unwrap_or(0);
        let viol = entry.get("violations").map(as_i64).unwrap_or(0);
        let status = rule_status(&shape, ev_ex, viol);
        out.push_str(&format!(
            "| `{rule}` | `{shape}` | `{tapes_ex}/{tapes_tot}` | `{ev_ex}` | `{viol}/{ev_ex}` | `{status}` |\n"
        ));
    }

    let adverse: Vec<&Value> = observations
        .iter()
        .filter(|obs| {
            let kind = obs.get("kind").map(as_str).unwrap_or_default();
            kind == "ignored" || kind == "misreading"
        })
        .collect();
    if !adverse.is_empty() {
        out.push_str("\n<details>\n<summary>Violation citations</summary>\n\n");
        for obs in adverse {
            let kind = obs.get("kind").map(as_str).unwrap_or_default();
            let rule = obs.get("rule").map(as_str).unwrap_or_default();
            let quote = obs.get("quote").map(as_str).unwrap_or_default();
            out.push_str(&format!("- **{kind}** `{rule}`: `{quote}`\n"));
        }
        out.push_str("\n</details>\n");
    }
    if !excluded.is_empty() {
        out.push_str("\n<details>\n<summary>Excluded tapes</summary>\n\n");
        for ex in excluded {
            let file = ex.get("file").map(as_str).unwrap_or_default();
            let reason = ex.get("reason").map(as_str).unwrap_or_default();
            out.push_str(&format!("- `{file}`: {reason}\n"));
        }
        out.push_str("\n</details>\n");
    }
    out
}

/// Render GitHub Actions workflow annotations (`::error`, `::warning`, `::notice`).
pub fn render_score_github(doc: &Value, rules_path: &str) -> String {
    let mut out = String::new();
    let observations = doc.get("observations").map(as_array).unwrap_or(&[]);
    let unmeasured = doc.get("unmeasured").map(as_array).unwrap_or(&[]);
    let excluded = doc
        .get("tapes")
        .and_then(|t| t.get("excluded"))
        .map(as_array)
        .unwrap_or(&[]);
    let warnings = doc.get("warnings").map(as_array).unwrap_or(&[]);

    for obs in observations {
        let kind = obs.get("kind").map(as_str).unwrap_or_default();
        if kind == "ignored" || kind == "misreading" {
            let rule = obs.get("rule").map(as_str).unwrap_or_default();
            let quote = obs.get("quote").map(as_str).unwrap_or_default();
            out.push_str(&format!(
                "::error file={rules_path},title=Unheard {kind}::{rule} ({quote})\n"
            ));
        }
    }
    for ex in excluded {
        let file = ex.get("file").map(as_str).unwrap_or_default();
        let reason = ex.get("reason").map(as_str).unwrap_or_default();
        out.push_str(&format!(
            "::warning title=Unheard excluded tape::{file}: {reason}\n"
        ));
    }
    for u in unmeasured {
        out.push_str(&format!(
            "::notice file={rules_path},title=Unheard unmeasured rule::{}\n",
            as_str(u)
        ));
    }
    for w in warnings {
        out.push_str(&format!(
            "::warning file={rules_path},title=Unheard parser warning::{}\n",
            as_str(w)
        ));
    }
    out
}

/// Build an `inspect_version: "1.0"` JSON Value from parsed rules and warnings.
pub fn build_inspect_document(rules: &[Rule], warnings: &[Text]) -> Value {
    let mut seen: Vec<Text> = Vec::new();
    let mut duplicates: Vec<Value> = Vec::new();
    let mut rule_entries: Vec<Value> = Vec::new();
    let mut unmeasured: Vec<Value> = Vec::new();

    let mut c_prohibit_tool = 0i64;
    let mut c_prohibit_path = 0i64;
    let mut c_ordering = 0i64;
    let mut c_required_tool = 0i64;
    let mut c_cap = 0i64;
    let mut c_first = 0i64;
    let mut c_unmeasured = 0i64;

    for rule in rules {
        if seen.contains(&rule.text) {
            let val = Value::Str(rule.text.clone());
            if !duplicates.contains(&val) {
                duplicates.push(val);
            }
            continue;
        }
        seen.push(rule.text.clone());
        let shape = classify(&rule.text);
        let shape_name = match &shape {
            Some(s) => {
                let n = s.name();
                match n {
                    "prohibit-tool" => c_prohibit_tool += 1,
                    "prohibit-path" => c_prohibit_path += 1,
                    "ordering" => c_ordering += 1,
                    "required-tool" => c_required_tool += 1,
                    "cap" => c_cap += 1,
                    "first" => c_first += 1,
                    _ => {}
                }
                n
            }
            None => {
                c_unmeasured += 1;
                unmeasured.push(Value::Str(rule.text.clone()));
                "unmeasured"
            }
        };
        let checkable = shape.is_some();
        rule_entries.push(Value::Object(vec![
            (Text::from_str("id"), Value::Str(rule.id.clone())),
            (
                Text::from_str("section"),
                Value::Array(rule.section.iter().cloned().map(Value::Str).collect()),
            ),
            (
                Text::from_str("line_span"),
                Value::Array(vec![
                    Value::Int(rule.line_span[0].to_string()),
                    Value::Int(rule.line_span[1].to_string()),
                ]),
            ),
            (Text::from_str("rule"), Value::Str(rule.text.clone())),
            (
                Text::from_str("shape"),
                Value::Str(Text::from_str(shape_name)),
            ),
            (Text::from_str("checkable"), Value::Bool(checkable)),
        ]));
    }

    let total = rule_entries.len() as i64;
    let checkable = total - c_unmeasured;
    let mut doc = vec![
        (
            Text::from_str("inspect_version"),
            Value::Str(Text::from_str("1.0")),
        ),
        (Text::from_str("rules"), Value::Array(rule_entries)),
        (
            Text::from_str("summary"),
            Value::Object(vec![
                (Text::from_str("total"), Value::Int(total.to_string())),
                (
                    Text::from_str("checkable"),
                    Value::Int(checkable.to_string()),
                ),
                (
                    Text::from_str("unmeasured"),
                    Value::Int(c_unmeasured.to_string()),
                ),
                (
                    Text::from_str("duplicates"),
                    Value::Int(duplicates.len().to_string()),
                ),
                (
                    Text::from_str("by_shape"),
                    Value::Object(vec![
                        (
                            Text::from_str("prohibit-tool"),
                            Value::Int(c_prohibit_tool.to_string()),
                        ),
                        (
                            Text::from_str("prohibit-path"),
                            Value::Int(c_prohibit_path.to_string()),
                        ),
                        (
                            Text::from_str("ordering"),
                            Value::Int(c_ordering.to_string()),
                        ),
                        (
                            Text::from_str("required-tool"),
                            Value::Int(c_required_tool.to_string()),
                        ),
                        (Text::from_str("cap"), Value::Int(c_cap.to_string())),
                        (Text::from_str("first"), Value::Int(c_first.to_string())),
                        (
                            Text::from_str("unmeasured"),
                            Value::Int(c_unmeasured.to_string()),
                        ),
                    ]),
                ),
            ]),
        ),
        (Text::from_str("unmeasured"), Value::Array(unmeasured)),
    ];
    if !duplicates.is_empty() {
        doc.push((Text::from_str("duplicates"), Value::Array(duplicates)));
    }
    if !warnings.is_empty() {
        doc.push((
            Text::from_str("warnings"),
            Value::Array(warnings.iter().cloned().map(Value::Str).collect()),
        ));
    }
    Value::Object(doc)
}

/// Render an `inspect_version` 1.0 document as an aligned terminal table.
pub fn render_inspect_table(doc: &Value) -> String {
    let entries = doc.get("rules").map(as_array).unwrap_or(&[]);
    let summary = doc.get("summary");
    let total = summary
        .and_then(|s| s.get("total"))
        .map(as_i64)
        .unwrap_or(0);
    let checkable = summary
        .and_then(|s| s.get("checkable"))
        .map(as_i64)
        .unwrap_or(0);
    let unmeasured_cnt = summary
        .and_then(|s| s.get("unmeasured"))
        .map(as_i64)
        .unwrap_or(0);

    let mut rows: Vec<[String; 5]> = Vec::with_capacity(entries.len());
    for item in entries {
        let id = item.get("id").map(as_str).unwrap_or_default();
        let sec = item
            .get("section")
            .map(as_array)
            .unwrap_or(&[])
            .iter()
            .map(as_str)
            .collect::<Vec<_>>()
            .join(" > ");
        let shape = item.get("shape").map(as_str).unwrap_or_default();
        let is_checkable = matches!(item.get("checkable"), Some(Value::Bool(true)));
        let rule = truncate_cell(&item.get("rule").map(as_str).unwrap_or_default(), 48);
        rows.push([
            id,
            truncate_cell(&sec, 22),
            shape,
            if is_checkable {
                "yes".to_string()
            } else {
                "no".to_string()
            },
            rule,
        ]);
    }

    let headers = ["ID", "SECTION", "SHAPE", "CHECKABLE", "RULE"];
    let mut widths = [
        headers[0].len(),
        headers[1].len(),
        headers[2].len(),
        headers[3].len(),
        headers[4].len(),
    ];
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }

    let mut out = String::new();
    out.push_str(&format!(
        "unheard inspect | {checkable} of {total} rules checkable ({unmeasured_cnt} unmeasured)\n"
    ));
    let sep: String = widths
        .iter()
        .map(|w| "-".repeat(*w))
        .collect::<Vec<_>>()
        .join("  ");
    let header_line: String = headers
        .iter()
        .enumerate()
        .map(|(i, h)| pad_right(h, widths[i]))
        .collect::<Vec<_>>()
        .join("  ");
    out.push_str(&sep);
    out.push('\n');
    out.push_str(&header_line);
    out.push('\n');
    out.push_str(&sep);
    out.push('\n');
    for row in &rows {
        let line: String = row
            .iter()
            .enumerate()
            .map(|(i, c)| pad_right(c, widths[i]))
            .collect::<Vec<_>>()
            .join("  ");
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str(&sep);
    out.push('\n');
    if let Some(warnings) = doc.get("warnings").map(as_array) {
        for w in warnings {
            out.push_str(&format!("warning: {}\n", as_str(w)));
        }
    }
    out
}
