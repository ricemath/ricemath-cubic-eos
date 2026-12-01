//! Executable README examples and checks for the documentation landing page.

#[test]
fn readme_has_task_sections_in_order() {
    // Given the landing page, when scanned, then its task sections appear in order.
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute a compressibility factor",
        "## Find a function",
        "## Check inputs and handle errors",
        "## Understand accuracy and validation",
        "## Citations and licence",
    ] {
        let found = rest.find(heading);
        assert!(found.is_some(), "missing or out-of-order section: {heading}");
        if let Some(offset) = found {
            rest = &rest[offset + heading.len()..];
        }
    }
}
