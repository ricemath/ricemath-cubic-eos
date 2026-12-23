//! Plain API compatibility pins. Regenerate deliberately with:
//! `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --generate`
//! The tests only read pins; generation is an explicit benchmark command.
use std::fs;

#[path = "../tools/oracle/plain_api.rs"]
mod plain_api;

// Given pinned signatures and bits, when the current API differs, then name the changed function.
#[test]
fn plain_signatures_and_result_bits_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    let pins = fs::read_to_string("tests/data/plain_api.txt")?;
    let current = plain_api::snapshot()?;
    assert_ne!(plain_api::serialize(&current)?, "");
    for pin in pins
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let (name, expected) = pin.split_once('\t').ok_or("invalid pin row")?;
        assert_eq!(
            current.get(name).map(String::as_str),
            Some(expected),
            "{name}"
        );
    }
    assert!(pins.lines().count() > 100, "empty compatibility baseline");
    Ok(())
}

// Given the public API, when the scope table is checked, then each function has a classification.
#[test]
fn uncertainty_table_covers_public_functions() -> Result<(), Box<dyn core::error::Error>> {
    let document = fs::read_to_string("docs/uncertainty-scope.md")?;
    for (name, _) in plain_api::signatures()? {
        if let Some(name) = name.strip_prefix("rust::") {
            let prefix = format!("| `{name}` | ");
            let row = document.lines().find(|line| line.starts_with(&prefix));
            assert!(row.is_some(), "missing scope row: {name}");
            let row = row.ok_or("missing scope row")?;
            assert!(
                row.contains("In scope") || row.contains("Not in scope:"),
                "{name}"
            );
        }
    }
    Ok(())
}
