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
        assert!(
            found.is_some(),
            "missing or out-of-order section: {heading}"
        );
        if let Some(offset) = found {
            rest = &rest[offset + heading.len()..];
        }
    }
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let comps = [comp];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6); // temperature K, pressure Pa
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    assert!(z > r.b); // molar volume is Z R T / P in m³/mol
    Ok::<(), eos::Error>(())
}

#[test]
fn readme_rust_blocks_match_executable_tests() {
    // Given every README Rust block, when compared with the tests, then its body is present.
    let source = include_str!("doc_examples.rs");
    let compact_source: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    let readme = include_str!("../README.md");
    let mut count = 0;
    for fenced in readme.split("```rust\n").skip(1) {
        let body = fenced.split("```").next().unwrap_or_default();
        let compact_body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        assert_ne!(compact_body, "");
        assert!(compact_source.contains(&compact_body));
        count += 1;
    }
    assert_eq!(
        count, 1,
        "add a separate executable test for each new block"
    );
}

#[test]
fn readme_indexes_every_root_function_with_units() {
    // Given root re-exports, when each function is looked up, then its table row has units.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    let mut count = 0;
    for export in root.split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit("::").next().unwrap_or_default();
        for name in names.split(['{', '}', ',', ' ', '\n']) {
            if name.starts_with(char::is_lowercase) {
                let prefix = format!("| `{name}` |");
                let row = readme.lines().find(|line| line.starts_with(&prefix));
                assert!(row.is_some(), "missing function row: {name}");
                assert!(
                    row.unwrap_or_default().contains('('),
                    "missing units: {name}"
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 23);
}

fn quoted_values(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

#[test]
fn guides_have_task_sections_and_tested_blocks() -> std::io::Result<()> {
    // Given the four guides, when read, then each has units, errors, accuracy and a tested block.
    let source = include_str!("doc_examples.rs");
    let compact_source: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    for page in [
        "compute-pure-and-mixture-eos-parameters",
        "compute-compressibility-factors-and-fugacity",
        "compute-residual-properties",
        "compute-pressure-and-translated-volume",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path)?;
        assert!(guide.lines().count() <= 70, "{page}");
        for section in ["## Compute", "## Inputs", "## Handle errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(guide.contains(section), "{page}: {section}");
        }
        let mut count = 0;
        for fenced in guide.split("```rust\n").skip(1) {
            let body = fenced.split("```").next().unwrap_or_default();
            let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
            assert!(!compact.is_empty() && compact_source.contains(&compact), "{page}");
            count += 1;
        }
        assert_eq!(count, 1, "{page}: one example per page");
    }
    Ok(())
}

#[test]
fn package_and_repository_metadata_obey_limits() {
    // Given the metadata, when read, then descriptions and search lists obey their limits.
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (document, limit) in [(cargo, 200), (metadata, 350)] {
        let description = document
            .lines()
            .find(|line| line.starts_with("description = "))
            .unwrap_or_default();
        let values = quoted_values(description);
        assert_eq!(values.len(), 1);
        assert!(values.iter().all(|v| !v.is_empty() && v.len() <= limit));
    }
    for (document, key, minimum, maximum) in [
        (cargo, "keywords", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let line = document
            .lines()
            .find(|line| line.starts_with(&format!("{key} = ")))
            .unwrap_or_default();
        let values = quoted_values(line);
        assert!((minimum..=maximum).contains(&values.len()), "{key}");
        assert!(values.iter().all(|value| !value.is_empty()));
        if key != "search_phrases" {
            assert!(values.iter().all(|value| {
                value
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            }));
        }
    }
    let categories = cargo
        .lines()
        .find(|line| line.starts_with("categories = "))
        .unwrap_or_default();
    assert_eq!(
        quoted_values(categories),
        ["science", "mathematics", "no-std"]
    );
}
