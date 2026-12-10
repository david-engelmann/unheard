//! Deterministic microbenchmark harness for unheard.
//!
//! Measures rules inventory parsing, six-shape classification, flighttape
//! validation, canonical Form 1 SHA-256 digesting, and end-to-end scoring
//! with zero external dependencies.

use std::path::Path;
use std::time::Instant;

use unheard::{classify, digest_of, load_tape_file, parse_rules, score, TapeLoad, Text, Value};

fn run_bench_loop<F: FnMut()>(name: &str, iters: u64, mut f: F) {
    for _ in 0..500 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed = start.elapsed();
    let secs = elapsed.as_secs_f64();
    let ns_per_op = (elapsed.as_nanos() as f64) / (iters as f64);
    let ops_per_sec = (iters as f64) / secs;
    println!("{name}: {iters} iters in {secs:.3}s ({ns_per_op:.0} ns/op, {ops_per_sec:.0} ops/s)");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules_raw = std::fs::read_to_string(repo_root.join("examples/rules.md"))?;
    let rules_text = Text::from_str(&rules_raw);
    let (rules, _) = parse_rules(&rules_text).map_err(|_| "failed to parse examples/rules.md")?;
    let rule_texts: Vec<Text> = rules.iter().map(|r| r.text.clone()).collect();

    let tape_a_path = repo_root.join("examples/tapes/tape_a.json");
    let tape_b_path = repo_root.join("examples/tapes/tape_b.json");
    let tape_a = match load_tape_file(&tape_a_path) {
        TapeLoad::Loaded(v) => v,
        TapeLoad::Failed(reason, _) => return Err(reason.into()),
    };
    let tape_b = match load_tape_file(&tape_b_path) {
        TapeLoad::Loaded(v) => v,
        TapeLoad::Failed(reason, _) => return Err(reason.into()),
    };
    let digest_a = digest_of(&tape_a).map_err(|_| "digest_a failed")?;
    let digest_b = digest_of(&tape_b).map_err(|_| "digest_b failed")?;
    let scored_tapes: Vec<(Value, String)> = vec![(tape_a.clone(), digest_a), (tape_b, digest_b)];

    let sample_rule = Text::from_str("Use Editor for files ending in .py.");

    run_bench_loop("parse_rules (examples/rules.md)", 20_000, || {
        let parsed = parse_rules(&rules_text).unwrap();
        std::hint::black_box(parsed);
    });
    run_bench_loop("classify (single rule)", 100_000, || {
        let shape = classify(&sample_rule);
        std::hint::black_box(shape);
    });
    run_bench_loop("classify (all rules in suite)", 20_000, || {
        let mut count = 0usize;
        for r in &rule_texts {
            if classify(r).is_some() {
                count += 1;
            }
        }
        std::hint::black_box(count);
    });
    run_bench_loop("digest_of (canonical form 1 + sha256)", 10_000, || {
        let d = digest_of(&tape_a).unwrap();
        std::hint::black_box(d);
    });
    run_bench_loop("score (rules + 2 flighttapes)", 10_000, || {
        let doc = score(&rule_texts, &scored_tapes, Vec::new(), &[]);
        std::hint::black_box(doc);
    });

    Ok(())
}
