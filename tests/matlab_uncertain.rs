//! Given the generated MATLAB gateway, prove that every in-scope function has a measured adapter.
//!
//! The Octave tests of `matlab/tests/test_uncertain.m` run in `tools/gate.sh`. This test reads
//! `docs/uncertainty-scope.md`, the generated table and `docs/matlab.md` as text.
use std::fs;
use std::path::Path;

fn read(root: &Path, relative: &str) -> String {
    fs::read_to_string(root.join(relative)).expect("the file is readable")
}

fn in_scope(root: &Path) -> Vec<String> {
    read(root, "docs/uncertainty-scope.md")
        .lines()
        .filter(|line| line.contains("| In scope |"))
        .filter_map(|line| line.split('`').nth(1))
        .filter_map(|path| path.rsplit("::").next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_in_scope_function_has_a_measured_matlab_adapter() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = read(root, "matlab/generated/ricemath_cubiceos_mex_table.h");
    let names = in_scope(root);
    assert_eq!(
        names.len(),
        19,
        "the scope document lists 19 in-scope functions"
    );
    for name in names {
        assert!(
            table.contains(&format!("{{\"{name}\", ucall_{name}, ucall_{name}_f32,")),
            "no measured adapter for {name}"
        );
        let wrapper = format!("matlab/generated/+ricemath/+cubiceos/{name}.m");
        assert!(root.join(&wrapper).is_file(), "no plain wrapper {wrapper}");
    }
}

#[test]
fn matlab_page_has_the_uncertainty_section_after_plain_usage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = read(root, "docs/matlab.md");
    let section = page
        .find("## Numbers with an uncertainty")
        .expect("the uncertainty section exists");
    let plain = page.find("## Quick start").expect("the quick start exists");
    assert!(plain < section, "plain usage comes first");
    let text = &page[section..];
    for needle in [
        "The plain calls above do not change.",
        "treats the inputs as independent",
        "g(i) * g(j) * u(i) * u(j) * r(i, j)",
        "full correlation matrix",
        "cannot tell a RiceMath `Uncertain` handle",
        "ricemath:cubiceos:near_limit",
        "struct array",
        "std_dev",
    ] {
        assert!(text.contains(needle), "missing in the section: {needle}");
    }
}

#[test]
fn gateway_inspects_structs_only_after_the_plain_path_fails() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let call = read(root, "matlab/src/ricemath_cubiceos_call.m");
    let guard = call
        .find("if ~full_real(args{i})")
        .expect("the plain check exists");
    let divert = call
        .find("ricemath_cubiceos_uncertain(name")
        .expect("the measured hook exists");
    assert!(
        guard < divert,
        "the struct test sits inside the failed plain check"
    );
}
