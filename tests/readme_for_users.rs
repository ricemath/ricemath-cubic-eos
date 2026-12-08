//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    README
        .lines()
        .scan(0_usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| *line == heading)
        .map(|(start, _)| start)
}

#[test]
fn first_line_is_the_crate_name() {
    // Given README.md, when the first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-cubic-eos"));
}

#[test]
fn introduction_comes_before_install() {
    // Given README.md, when the text after the title is read, then a description comes first.
    let after_title = README.lines().skip(1).find(|line| !line.trim().is_empty());
    let first = after_title.unwrap_or_default();
    assert!(!first.starts_with('#'), "no description after the title");
    assert!(first.contains("calculates"), "description: {first}");
}

#[test]
fn install_example_and_citations_are_in_order() {
    // Given README.md, when headings are found, then Install, Example and Citations are in order.
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
}

#[test]
fn install_has_cargo_add() {
    // Given README.md, when searched, then it shows the cargo add command and version line.
    assert!(README.contains("cargo add ricemath-cubic-eos"));
    assert!(README.contains("ricemath-cubic-eos = \"0.1\""));
}

#[test]
fn no_repository_work_text() {
    // Given README.md, when searched, then no text about repository work or publish state occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains: {banned}");
    }
}

#[test]
fn other_languages_come_after_example() {
    // Given README.md, when Other languages exists, then it comes after Example.
    if let Some(other) = position("## Other languages") {
        assert!(position("## Example").is_some_and(|example| example < other));
    }
}

#[test]
fn each_language_has_a_header_status_and_link() {
    // Given Other languages, when each header is read, then it has a status and its document link.
    let other = position("## Other languages").unwrap_or_default();
    assert!(other > 0, "missing ## Other languages");
    let section = &README[other..];
    let section = section.split("\n## ").next().unwrap_or_default();
    let mut previous = 0;
    for (heading, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let marker = format!("\n{heading}\n");
        let start = section.find(&marker);
        assert!(start.is_some(), "missing header: {heading}");
        let start = start.unwrap_or_default();
        assert!(start > previous, "out of order: {heading}");
        previous = start;
        let body = &section[start + marker.len()..];
        let body = body.split("\n### ").next().unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "missing status: {heading}"
        );
        assert!(
            body.contains(&format!("]({doc})")),
            "missing link: {heading}"
        );
    }
}
