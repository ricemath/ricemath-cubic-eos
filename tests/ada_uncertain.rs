//! Ada measured overloads of the Wilson functions: builds the example program and checks its output.

use std::path::Path;
use std::process::Command;

fn have(tool: &str) -> bool {
    Command::new(tool).arg("--version").output().is_ok()
}

fn run_example() -> Option<String> {
    if !have("gprbuild") {
        return None;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let build = root.join("target").join("ada_uncertain_test");
    let status = Command::new("gprbuild")
        .args(["-p", "-q", "-P", "ada/examples/uncertain_examples.gpr"])
        .env("ADA_BUILD_ROOT", &build)
        .current_dir(root)
        .status()
        .expect("run gprbuild");
    assert!(status.success(), "gprbuild failed");
    let out = Command::new(build.join("bin").join("uncertain_main"))
        .output()
        .expect("run example");
    assert!(out.status.success());
    Some(String::from_utf8(out.stdout).expect("utf8"))
}

#[test]
fn given_plain_literals_and_measured_inputs_when_run_then_nominal_bits_match_and_notes_show() {
    let Some(text) = run_example() else { return };
    let line = |key: &str| {
        text.lines()
            .find(|l| l.starts_with(key))
            .unwrap_or_else(|| panic!("no {key} line"))
            .to_string()
    };
    assert_eq!(line("same_value"), "same_value TRUE");
    assert!(line("measured").contains("+/-"));
    assert!(line("edge").ends_with("near_limit: omega"));
    assert_eq!(line("bad"), "bad invalid_input: std_dev");
    assert!(!line("measured").contains("near_limit"));
}
