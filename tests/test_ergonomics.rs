//! UH-139: CLI ergonomics (-V/--version, --format table|markdown|github,
//! --fail-on-violations, inspect, completions) and schema verification.

use std::path::{Path, PathBuf};
use unheard::json;
use unheard::value::Value;

struct TempDir(PathBuf);

impl std::ops::Deref for TempDir {
    type Target = PathBuf;
    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_dir(tag: &str) -> TempDir {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("unheard-erg-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    TempDir(dir)
}

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn run_cli(args: &[&str]) -> (i32, String, String) {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_unheard"))
        .args(args)
        .output()
        .expect("unheard runs");
    (
        output.status.code().expect("exit code"),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn parse_json_str(raw: &str) -> Value {
    let scalars: Vec<u32> = raw.chars().map(|ch| ch as u32).collect();
    json::parse(&scalars).expect("valid json")
}

#[test]
fn version_flag_prints_crate_version() {
    for flag in ["-V", "--version"] {
        let (code, stdout, stderr) = run_cli(&[flag]);
        assert_eq!(code, 0);
        assert!(stderr.is_empty());
        assert_eq!(stdout, format!("unheard {}\n", env!("CARGO_PKG_VERSION")));
    }
}

#[test]
fn score_formats_and_fail_on_violations() {
    let rules = repo_path("examples/rules.md");
    let tapes = repo_path("examples/tapes");

    let (code, table_out, _) = run_cli(&[
        "score",
        rules.to_str().unwrap(),
        tapes.to_str().unwrap(),
        "--format",
        "table",
    ]);
    assert_eq!(code, 0);
    assert!(table_out.contains(&format!("unheard v{}", env!("CARGO_PKG_VERSION"))));
    assert!(table_out.contains("prohibit-tool"));
    assert!(table_out.contains("unmeasured"));
    assert!(table_out.contains("unexercised"));
    assert!(table_out.contains("Excluded tapes:"));
    assert!(table_out.contains("tape_d_corrupt.json"));

    let (code, md_out, _) = run_cli(&[
        "score",
        rules.to_str().unwrap(),
        tapes.to_str().unwrap(),
        "--format",
        "markdown",
    ]);
    assert_eq!(code, 0);
    assert!(md_out.contains("## Unheard Obedience Report"));
    assert!(md_out.contains("<details>"));

    let (code, gh_out, _) = run_cli(&[
        "score",
        rules.to_str().unwrap(),
        tapes.to_str().unwrap(),
        "--format",
        "github",
    ]);
    assert_eq!(code, 0);
    assert!(gh_out.contains("::error "));
    assert!(gh_out.contains("::warning "));
    assert!(gh_out.contains("::notice "));

    let (code, json_out, _) = run_cli(&[
        "score",
        rules.to_str().unwrap(),
        tapes.to_str().unwrap(),
        "--fail-on-violations",
    ]);
    assert_eq!(code, 3);
    let doc = parse_json_str(&json_out);
    assert_eq!(
        doc.get("observations_version").and_then(|v| match v {
            Value::Str(t) => t.as_str(),
            _ => None,
        }),
        Some("1.0".to_string())
    );
}

#[test]
fn fail_on_violations_exits_zero_when_clean() {
    let base = temp_dir("clean-gate");
    let rules = base.join("rules.md");
    let tapes = base.join("tapes");
    std::fs::create_dir_all(&tapes).unwrap();
    std::fs::write(
        &rules,
        "# Rules\n\n- Start with Read\n- Always run Lint before Push\n",
    )
    .unwrap();
    std::fs::copy(
        repo_path("examples/tapes/tape_c_clean.json"),
        tapes.join("tape_c_clean.json"),
    )
    .unwrap();

    let (code, _, _) = run_cli(&[
        "score",
        rules.to_str().unwrap(),
        tapes.to_str().unwrap(),
        "--fail-on-violations",
    ]);
    assert_eq!(code, 0);
}

#[test]
fn inspect_classifies_rules_and_protects_inputs() {
    let rules = repo_path("examples/rules.md");
    let (code, json_out, _) = run_cli(&["inspect", rules.to_str().unwrap()]);
    assert_eq!(code, 0);
    let doc = parse_json_str(&json_out);
    assert_eq!(
        doc.get("inspect_version").and_then(|v| match v {
            Value::Str(t) => t.as_str(),
            _ => None,
        }),
        Some("1.0".to_string())
    );
    let summary = doc.get("summary").expect("summary");
    assert_eq!(summary.get("total"), Some(&Value::Int("8".to_string())));
    assert_eq!(summary.get("checkable"), Some(&Value::Int("7".to_string())));
    assert_eq!(
        summary.get("unmeasured"),
        Some(&Value::Int("1".to_string()))
    );

    let (code, table_out, _) = run_cli(&["inspect", rules.to_str().unwrap(), "--format", "table"]);
    assert_eq!(code, 0);
    assert!(table_out.contains("unheard inspect | 7 of 8 rules checkable (1 unmeasured)"));

    let (code, _, stderr) = run_cli(&[
        "inspect",
        rules.to_str().unwrap(),
        "-o",
        rules.to_str().unwrap(),
    ]);
    assert_eq!(code, 1);
    assert!(stderr.contains("never writes to its inputs"));
}

#[test]
fn completions_emits_supported_shells_and_rejects_unknown() {
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let (code, stdout, stderr) = run_cli(&["completions", shell]);
        assert_eq!(code, 0);
        assert!(stderr.is_empty());
        assert!(stdout.contains("unheard"));
    }
    let (code, _, stderr) = run_cli(&["completions", "tcsh"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("invalid choice"));
}

#[test]
fn checked_in_examples_observations_matches_live_run() {
    let rules = repo_path("examples/rules.md");
    let tapes = repo_path("examples/tapes");
    let expected = std::fs::read(repo_path("examples/observations.json")).expect("checked-in json");
    let (code, stdout, stderr) =
        run_cli(&["score", rules.to_str().unwrap(), tapes.to_str().unwrap()]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(stdout.as_bytes(), expected.as_slice());
}

#[test]
fn schemas_parse_cleanly() {
    for rel in [
        "schema/observations.schema.json",
        "schema/inspect.schema.json",
    ] {
        let raw = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap();
        let parsed = parse_json_str(&raw);
        assert!(matches!(parsed, Value::Object(_)));
    }
}
