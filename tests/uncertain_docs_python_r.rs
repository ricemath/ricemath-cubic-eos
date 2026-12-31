//! Given the user pages of the Python and R bindings, prove that plain use comes first, that the
//! measured calls sit later beside the plain calls, that every in-scope function has coverage, and
//! that the documented Python example prints the documented lines.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SCOPE: [&str; 19] = [
    "m_factor",
    "alpha",
    "pure_a",
    "pure_da_dt",
    "pure_b",
    "wilson_k",
    "wilson_ln_k",
    "wilson_pressure",
    "ln_phi_shift",
    "z_roots",
    "z_phase",
    "alpha_derivs",
    "pure_a_derivs",
    "pressure_alpha",
    "z_alpha",
    "ln_phi_alpha",
    "saturation_pressure",
    "saturation_z",
    "saturation_temperature",
];

/// The functions that the reference table lacks; `uncertain_docs_coverage.py` covers them.
const EXTRA: [&str; 4] = ["m_factor", "alpha", "pure_a", "pure_da_dt"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The pages that exist, each with the heading that opens the measured part.
fn pages() -> Vec<(&'static str, &'static str)> {
    [
        ("python/README.md", "## Measured inputs"),
        ("docs/python.md", "## Plain and measured calls side by side"),
        ("r/README.md", "## Measured inputs"),
    ]
    .into_iter()
    .filter(|(p, _)| root().join(p).is_file())
    .collect()
}

#[test]
fn plain_calls_come_first() {
    let found = pages();
    assert_eq!(found.len(), 3, "a page is missing");
    for (path, heading) in found {
        let text = read(path);
        let at = text
            .find(heading)
            .unwrap_or_else(|| panic!("{path}: no {heading}"));
        let (before, after) = text.split_at(at);
        for word in ["uncertain", "std_dev", "measured", "standard deviation"] {
            assert!(
                !before.to_lowercase().contains(word) || path == "docs/python.md",
                "{path}: {word} before the later section"
            );
        }
        assert!(after.contains("Plain calls do not change") || after.contains("do not change"));
        assert!(after.contains("std_dev"), "{path}: no std_dev");
        assert!(after.contains("| Plain call | Measured call |") || path == "python/README.md");
    }
    let readme = read("python/README.md");
    assert!(readme.contains("pure_a(eos.Family.PR, methane, t)"));
}

#[test]
fn every_in_scope_function_has_plain_and_measured_coverage() {
    let table = read("tests/data/uncertain_reference.tsv");
    let r_page = read("r/README.md");
    let py_page = read("python/README.md");
    for name in SCOPE {
        let in_table = table.lines().any(|l| l.split('\t').next() == Some(name));
        assert!(
            in_table || EXTRA.contains(&name),
            "{name}: no measured coverage"
        );
        assert!(
            r_page.contains(&format!("`{name}`")),
            "{name}: not in r/README.md"
        );
        assert!(
            py_page.contains(&format!("`{name}`")),
            "{name}: not in python/README.md"
        );
    }
}

fn library() -> Option<PathBuf> {
    let build = Command::new("cargo")
        .args(["build", "--offline", "--manifest-path"])
        .arg(root().join("capi/Cargo.toml"))
        .output()
        .ok()?;
    assert!(build.status.success(), "the C library did not build");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root().join("target"), PathBuf::from)
        .join("debug");
    let path = target.join("libricemath_cubic_eos_capi.so");
    path.is_file().then_some(path)
}

#[test]
fn documented_python_example_prints_the_documented_lines() {
    if Command::new("python3").arg("-V").output().is_err() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("SKIPPED: python3 is not installed");
        return;
    }
    let Some(lib) = library() else {
        eprintln!("SKIPPED: no shared C library");
        return;
    };
    let script = "import sys, runpy; sys.path.insert(0, sys.argv[1] + '/python'); \
                  runpy.run_path(sys.argv[1] + '/python/examples/uncertain_example.py')";
    let out = Command::new("python3")
        .args(["-I", "-c", script])
        .arg(root())
        .env("RICEMATH_CUBIC_EOS_LIB", lib)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed = String::from_utf8(out.stdout).expect("utf-8");
    let readme = read("python/README.md");
    let marker = "The program prints:\n\n```text\n";
    let start = readme
        .find(&format!("{marker}plain"))
        .expect("output block")
        + marker.len();
    let block = readme[start..].split("```").next().expect("block end");
    assert_eq!(printed.trim_end(), block.trim_end());
    assert!(printed.contains("same bits True"));
}

#[test]
fn functions_outside_the_table_have_plain_and_measured_coverage() {
    if Command::new("python3").arg("-V").output().is_err() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("SKIPPED: python3 is not installed");
        return;
    }
    let Some(lib) = library() else {
        eprintln!("SKIPPED: no shared C library");
        return;
    };
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("python/tests/uncertain_docs_coverage.py"))
        .arg(root())
        .env("RICEMATH_CUBIC_EOS_LIB", lib)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed = String::from_utf8_lossy(&out.stdout);
    for name in EXTRA {
        assert!(printed.contains(&format!("OK {name}")), "{name}: {printed}");
    }
}
