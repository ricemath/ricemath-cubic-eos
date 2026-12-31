//! Given the Python binding, prove the measured scalar path with offline test doubles.
//!
//! Each scenario of `python/tests/uncertain_scenarios.py` prints one `OK <scenario>` line. The check
//! builds the C library of `capi/`, then runs the script with `python3 -I`.
use std::path::{Path, PathBuf};
use std::process::Command;

const SCENARIOS: [&str; 7] = [
    "Plain Python compatibility",
    "Python measured scalar inputs",
    "Python preserves correlations",
    "Python rejects invalid inputs",
    "Python limits and corners",
    "Python jump handling",
    "Python overload order",
];

fn library(root: &Path) -> Option<PathBuf> {
    let build = Command::new("cargo")
        .args(["build", "--offline", "--manifest-path"])
        .arg(root.join("capi/Cargo.toml"))
        .output()
        .ok()?;
    assert!(build.status.success(), "the C library did not build");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root.join("target"), PathBuf::from)
        .join("debug");
    let path = target.join("libricemath_cubic_eos_capi.so");
    path.is_file().then_some(path)
}

#[test]
fn python_measured_scalar_scenarios_pass() {
    if Command::new("python3").arg("-V").output().is_err() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("SKIPPED: python3 is not installed");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(lib) = library(root) else {
        eprintln!("SKIPPED: no shared C library (non-Linux target)");
        return;
    };
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("python/tests/uncertain_scenarios.py"))
        .arg(root)
        .arg(root.join("tests/data/uncertain_reference.tsv"))
        .env("RICEMATH_CUBIC_EOS_LIB", lib)
        .output()
        .expect("python3 runs");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "uncertain_scenarios.py failed:\n{text}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for scenario in SCENARIOS {
        assert!(
            text.contains(&format!("OK {scenario}\n")),
            "missing {scenario}"
        );
    }
}
