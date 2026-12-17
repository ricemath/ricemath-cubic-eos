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
fn languages_line_and_description_come_before_install() {
    // Given README.md, when the start is read, then the Languages line and a description precede Install.
    let languages = README.find("**Languages:**");
    let description = README.find("This library helps you calculate");
    let install = position("## Install");
    assert!(languages.is_some() && description.is_some() && install.is_some());
    assert!(languages < description && description < install);
}

#[test]
fn sections_are_in_the_planned_order() {
    // Given README.md, when headings are found, then they are in the planned order.
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let found = position(heading);
        assert!(found.is_some(), "missing: {heading}");
        let found = found.unwrap_or_default();
        assert!(found > previous, "out of order: {heading}");
        previous = found;
    }
    assert!(position("## Other languages").is_none());
}

#[test]
fn install_has_cargo_add() {
    // Given README.md, when searched, then it shows the cargo add command and version line.
    assert!(README.contains("cargo add ricemath-cubic-eos"));
    assert!(README.contains("ricemath-cubic-eos = \"0.1\""));
    assert!(README.contains("use ricemath_cubic_eos as eos;"));
}

#[test]
fn every_function_section_has_all_parts_in_order() {
    // Given each function section, when read, then it has the seven parts in order.
    let mut count = 0;
    for part in README.split("\n### `").skip(1) {
        let section = part.split("\n## ").next().unwrap_or_default();
        let section = section.split("\n### ").next().unwrap_or_default();
        let mut previous = 0;
        for label in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            let found = section.find(label);
            assert!(found.is_some(), "missing {label} in `{part:.30}`");
            let found = found.unwrap_or_default();
            assert!(found >= previous, "out of order {label} in `{part:.30}`");
            previous = found;
        }
        count += 1;
    }
    assert_eq!(count, 62);
}

#[test]
fn release_notes_footer_and_licence_are_present() {
    // Given README.md, when searched, then release notes, footer and licence are present.
    let notes = position("## Release notes").unwrap_or_default();
    let notes = &README[notes..];
    assert!(notes.contains("0.1.2 — 2026-12-14"));
    assert!(notes.contains("0.1.1 — 2026-12-08"));
    assert!(notes.contains("0.1.0 — 2026-12-07"));
    assert!(notes.find("0.1.2 — 2026-12-14") < notes.find("0.1.1 — 2026-12-08"));
    assert!(notes.find("0.1.1 — 2026-12-08") < notes.find("0.1.0 — 2026-12-07"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn every_link_is_absolute_or_inside_the_page() {
    // Given README.md, when links are read, then each is absolute or a # link.
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "link: {target}"
        );
    }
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
        "not yet published",
    ] {
        assert!(!README.contains(banned), "README contains: {banned}");
    }
}

#[test]
fn function_inputs_and_results_name_their_types() {
    // Given each function, when its inputs and result are read, then their types are explicit.
    for part in README.split("\n### `").skip(1) {
        let section = part.split("\n## ").next().unwrap_or_default();
        let section = section.split("\n### ").next().unwrap_or_default();
        let inputs = section.split("- **Inputs:**").nth(1).unwrap_or_default();
        let inputs = inputs.split("- **Result:**").next().unwrap_or_default();
        let mut items = 0;
        for item in inputs.lines().filter(|line| line.starts_with("  - ")) {
            let parts = item
                .split_once(": type ")
                .and_then(|(name, rest)| Some((name, rest.split_once("; unit ")?)))
                .and_then(|(name, (kind, rest))| Some((name, kind, rest.split_once(". ")?)));
            assert!(
                parts.is_some_and(|(name, kind, (unit, meaning))| {
                    [name.trim_start_matches("  - "), kind, unit, meaning]
                        .iter()
                        .all(|text| !text.trim().is_empty())
                }),
                "incomplete input item in {part:.30}: {item}"
            );
            items += 1;
        }
        assert!(items > 0, "no input item in {part:.30}");
        let result = section.split("- **Result:**").nth(1).unwrap_or_default();
        assert!(
            result.starts_with(" Type: `"),
            "missing result type in {part:.30}"
        );
    }
}

#[test]
fn tables_and_rust_lines_fit_a_narrow_column() {
    // Given README.md, when tables and Rust blocks are measured, then none is too wide.
    let mut fence = None;
    for line in README.lines() {
        if let Some(language) = line.strip_prefix("```") {
            fence = if fence.is_some() {
                None
            } else {
                Some(language)
            };
        } else if fence == Some("rust") {
            assert!(line.chars().count() <= 72, "long code line: {line}");
        } else if fence.is_none() && line.starts_with('|') {
            assert!(line.split('|').count() <= 5, "wide table: {line}");
        }
    }
}

#[test]
fn footer_occurs_only_once_at_the_end() {
    // Given the page, when footer markers are counted, then only the final footer contains them.
    assert_eq!(README.matches("<!-- user-page -->").count(), 1);
    assert_eq!(README.matches("**[justanyone.com]").count(), 1);
}
