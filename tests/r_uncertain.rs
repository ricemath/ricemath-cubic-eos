//! Checks of the R measured-input binding that need no R installation.
mod tool_present;

use std::fs;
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
    "saturation_pressure",
    "saturation_z",
    "saturation_temperature",
    "alpha_derivs",
    "pure_a_derivs",
    "pressure_alpha",
    "z_alpha",
    "ln_phi_alpha",
];

#[test]
fn generated_r_files_are_current() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "r/tools/gen_wrappers.py", "--check"])
        .status()
        .expect("run python3");
    assert!(status.success());
}

#[test]
fn every_scoped_function_hands_measured_arguments_on() {
    let text = fs::read_to_string("r/R/functions.R").unwrap();
    for name in SCOPE {
        let call = format!("u <- .rm_uncertain(\"{name}\"");
        assert!(text.contains(&call), "{name} has no measured path");
    }
    let wrappers = fs::read_to_string("r/src/wrappers.c").unwrap();
    for name in SCOPE {
        assert!(wrappers.contains(&format!("rm_cubiceos_{name}_propagate(")));
    }
}

#[test]
fn the_package_has_no_new_imports() {
    let description = fs::read_to_string("r/DESCRIPTION").unwrap();
    assert!(!description.contains("Imports:"));
    let namespace = fs::read_to_string("r/NAMESPACE").unwrap();
    assert!(!namespace.contains("import("));
    assert!(!namespace.contains("importFrom("));
}
