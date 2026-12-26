//! Given the release workflow, when its jobs are read, then each tests the unpacked crate package.
#![cfg(test)]
use std::fs;

fn jobs() -> Vec<(String, String)> {
    let text = fs::read_to_string(format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("release-ci.yml is readable");
    let after = text.split("\njobs:\n").nth(1).expect("jobs section");
    let mut out: Vec<(String, String)> = Vec::new();
    for line in after.lines() {
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// Given the three jobs, when read, then each unpacks the package and tests it there.
#[test]
fn each_job_tests_the_unpacked_package() {
    let jobs = jobs();
    assert_eq!(jobs.len(), 3);
    for (name, body) in &jobs {
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("unpacked"), "{name}");
        assert!(body.contains("LIB_CRATE"), "{name}");
    }
    let (_, emulated) = jobs
        .iter()
        .find(|(n, _)| n == "emulated")
        .expect("emulated job");
    assert!(emulated.contains("CROSS_CONFIG"));
    assert!(emulated.contains("cross test --release --target"));
}

/// Given the native and Alpine jobs, when read, then each checks for exactly one .crate file.
#[test]
fn native_and_alpine_check_one_crate_file() {
    for (name, body) in jobs() {
        if name == "native" || name == "musl" {
            assert!(body.contains("expected exactly one .crate file"), "{name}");
        }
    }
}

/// Given the Windows runner, when the native job runs, then its path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() {
    let jobs = jobs();
    let (_, native) = jobs
        .iter()
        .find(|(n, _)| n == "native")
        .expect("native job");
    assert!(native.contains("cygpath -u"));
    assert!(native.contains("\"$RUNNER_OS\" = Windows"));
}
