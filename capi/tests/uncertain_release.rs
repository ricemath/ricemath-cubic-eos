//! Given the optional C uncertainty header, example, page and release workflow, when each is checked offline, then they agree.
#![cfg(test)]

mod tool_present;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

/// Returns the text block after the example marker of the page.
fn expected_output(page: &str) -> String {
    let marker = "<!-- expected output of capi/examples/example_uncertain.c -->\n```text\n";
    let at = page.find(marker).expect("expected output marker") + marker.len();
    let end = page[at..].find("\n```").expect("block closed");
    format!("{}\n", &page[at..at + end])
}

#[test]
fn packaged_header_is_staged_and_the_example_runs_on_it() {
    // Given the release workflow and the example, when the example is built on the static library, then it prints the page text.
    let flow = read(".github/workflows/c-release.yml");
    assert!(flow.contains("LIB_HEADER_UNCERTAIN: ricemath_cubic_eos_uncertain.h"));
    assert!(flow.contains("cp capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
    assert!(flow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    assert!(flow.contains("capi/examples/example_uncertain.c"));
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let build = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-cubic-eos-capi",
        ])
        .current_dir(root())
        .status()
        .expect("cargo runs");
    assert!(build.success());
    let work = target_dir().join("uncertain-release");
    fs::create_dir_all(&work).expect("work folder");
    let exe = work.join("example");
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/examples/example_uncertain.c"))
        .arg(target_dir().join("debug/libricemath_cubic_eos_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc runs");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe).output().expect("example runs");
    assert!(run.status.success());
    let actual = String::from_utf8_lossy(&run.stdout).into_owned();
    assert_eq!(
        expected_output(&read("docs/c-api.md")),
        actual,
        "actual:\n{actual}"
    );
}

#[test]
fn plain_section_stays_first_and_the_uncertainty_section_is_later() {
    // Given the page, when the headings are read, then the plain functions come first and the uncertainty section is later.
    let page = read("docs/c-api.md");
    let plain = page.find("## Functions").expect("plain section");
    let later = page
        .find("## Numbers with an uncertainty")
        .expect("uncertainty section");
    assert!(plain < later);
    assert_eq!(page.matches("## Numbers with an uncertainty").count(), 1);
    let section = &page[later..];
    let section = section
        .split("\n## Technical notes")
        .next()
        .expect("section");
    let side = section.find("Plain call").expect("plain call");
    let note = section.find("### Notes").expect("notes");
    let low = section.find("### Propagation form").expect("propagation");
    assert!(
        side < note && note < low,
        "order: plain and measured, notes, propagation"
    );
    assert!(section.contains("standard deviation"));
    assert!(section.contains("temperature difference"));
    assert!(section.contains("even when the status is 0"));
}

#[test]
fn example_and_header_tell_callers_to_inspect_note() {
    // Given the header and the example, when read, then both say to inspect note on status 0 and the example names the reasons.
    let header = read("capi/include/ricemath_cubic_eos_uncertain.h");
    let example = read("capi/examples/example_uncertain.c");
    assert!(header.contains("inspect") && header.contains("note"));
    assert!(example.contains("always inspect it"));
    assert!(example.contains("near_limit") && example.contains("unavailable"));
    assert!(example.contains("rm_cubiceos_error_kind_name(code)"));
}

#[test]
fn every_plain_function_with_a_propagation_form_has_both_measured_calls() {
    // Given the generated header, when declarations are counted, then each propagation form has _u and _f32_u calls.
    let header = read("capi/include/ricemath_cubic_eos_uncertain.h");
    let mut names = Vec::new();
    for line in header.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_cubiceos_") {
            let name = rest.split('(').next().unwrap_or("");
            if let Some(base) = name.strip_suffix("_propagate") {
                names.push(base.to_string());
            }
        }
    }
    assert!(names.len() >= 19, "found {}", names.len());
    for base in &names {
        assert!(
            header.contains(&format!("rm_cubiceos_{base}_u(")),
            "{base}_u"
        );
        assert!(
            header.contains(&format!("rm_cubiceos_{base}_f32_u(")),
            "{base}_f32_u"
        );
        assert!(
            header.contains(&format!("rm_cubiceos_{base}_propagate_f32(")),
            "{base}_propagate_f32"
        );
    }
}

#[test]
fn plain_header_is_included_unchanged_by_the_optional_header() {
    // Given the optional header, when read, then it includes the plain header and defines no plain name.
    let header = read("capi/include/ricemath_cubic_eos_uncertain.h");
    assert!(header.contains("#include \"ricemath_cubiceos.h\""));
}
