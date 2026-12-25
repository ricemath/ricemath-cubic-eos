//! COBOL measured (-U) calls: builds `cobol/examples/uncertain.cob` against the C library and checks
//! its output against `tests/data/uncertain_reference.tsv`. Skipped when `cobc` is not installed.
mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const KEY: &str = "190.564,4599200.0,0.01142,152.4512,100000.0";

fn run_example(root: &Path) -> Option<String> {
    static OUT: OnceLock<Option<String>> = OnceLock::new();
    OUT.get_or_init(|| build_and_run(root)).clone()
}

fn build_and_run(root: &Path) -> Option<String> {
    if !tool_present::tool_present("cobc", "--version") {
        return None;
    }
    let build = Command::new("cargo")
        .args(["build", "--offline", "--release", "--manifest-path"])
        .arg(root.join("capi/Cargo.toml"))
        .output()
        .ok()?;
    assert!(build.status.success(), "the C library did not build");
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    let lib = target.join("release/libricemath_cubic_eos_capi.a");
    let dir = target.join("cobol_uncertain_test");
    std::fs::create_dir_all(&dir).expect("create build folder");
    let exe = dir.join("uncertain");
    let status = Command::new("cobc")
        .args(["-x", "-free", "-static", "-I"])
        .arg(root.join("cobol/copy"))
        .arg("-o")
        .arg(&exe)
        .arg(root.join("cobol/examples/uncertain.cob"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm"])
        .output()
        .expect("run cobc");
    assert!(status.status.success(), "cobc failed");
    let out = Command::new(&exe).output().expect("run example");
    assert!(out.status.success());
    Some(String::from_utf8(out.stdout).expect("utf8"))
}

/// Value and gradient of the `wilson_k` reference row for the example inputs.
fn reference(root: &Path) -> (f64, Vec<f64>) {
    let text =
        std::fs::read_to_string(root.join("tests/data/uncertain_reference.tsv")).expect("table");
    let row = text
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|f| f.len() >= 8 && f[0] == "wilson_k" && f[1] == "0" && f[4] == KEY)
        .expect("reference row");
    let grad = row[7]
        .split(',')
        .map(|g| g.parse().expect("gradient"))
        .collect();
    (row[6].parse().expect("value"), grad)
}

/// Numbers of the first block that follows `marker` (or the start): value, `std_dev`, gradient.
fn block(text: &str, marker: Option<&str>) -> (f64, f64, Vec<f64>, String) {
    let mut lines = text.lines();
    if let Some(m) = marker {
        lines.find(|l| *l == m).expect("marker");
    }
    let mut value = f64::NAN;
    let mut sd = f64::NAN;
    let mut grad = Vec::new();
    let mut note = String::new();
    let num = |s: &str| s.trim().parse::<f64>().expect("number");
    for l in lines {
        if let Some(r) = l.strip_prefix("value ") {
            let (v, s) = r.split_once(" std_dev ").expect("std_dev");
            (value, sd) = (num(v), num(s));
        } else if let Some(r) = l.strip_prefix("gradient ") {
            grad.push(num(r.split_whitespace().nth(1).expect("gradient")));
        } else if let Some(r) = l.strip_prefix("note ") {
            note = r.to_string();
            break;
        }
    }
    (value, sd, grad, note)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1e-300)
}

#[test]
fn given_the_reference_row_when_cobol_runs_then_value_deviation_and_gradient_agree() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(text) = run_example(root) else {
        return;
    };
    let (rv, rg) = reference(root);
    let (v, sd, g, note) = block(&text, None);
    assert!(close(v, rv), "value {v} vs {rv}");
    assert_eq!(g.len(), 5);
    for (a, b) in g.iter().zip(&rg) {
        assert!(close(*a, *b), "gradient {a} vs {b}");
    }
    let u = [1.0, 0.0, 0.0, 0.5, 1000.0];
    let t: Vec<f64> = rg.iter().zip(u).map(|(g, u)| g * u).collect();
    let indep = t.iter().map(|x| x * x).sum::<f64>().sqrt();
    assert!(close(sd, indep), "std_dev {sd} vs {indep}");
    assert!(note.contains("normal"));
    // Full correlated variance sum, correlation 0.5 between T and P.
    let full = (indep * indep + 2.0 * 0.5 * t[3] * t[4]).sqrt();
    let (_, csd, _, _) = block(&text, Some("correlated"));
    assert!(close(csd, full), "correlated std_dev {csd} vs {full}");
}

#[test]
fn given_exact_inputs_when_cobol_runs_then_bits_match_the_plain_call() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(text) = run_example(root) else {
        return;
    };
    assert!(text.lines().any(|l| l == "same_value TRUE"));
}

#[test]
fn given_errors_limits_and_jumps_when_cobol_runs_then_notes_and_statuses_are_named() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(text) = run_example(root) else {
        return;
    };
    let has = |p: &str| text.lines().any(|l| l.contains(p));
    assert!(!has("status +0000000008"), "the correlation is valid");
    assert!(has("status +0000000007") && has("field std_dev"));
    assert!(has("status +0000000001") && has("field t reason"));
    let (_, _, _, edge) = block(&text, Some("edge"));
    assert!(edge.contains("near_limit") && edge.contains("input +0000000003"));
    assert!(has("status +0000000009"), "jump gives unavailable");
    let (v, s, g, corner) = block(&text, Some("corner"));
    assert!(v.is_finite() && corner.contains("near_limit"));
    assert!(close(s, g[0].abs() * 0.5), "scaled gradient {s}");
}

#[test]
fn given_the_copybooks_when_regenerated_then_they_are_unchanged() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gen_cobol_uncertain.py", "--check"])
        .current_dir(root)
        .output()
        .expect("run python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
