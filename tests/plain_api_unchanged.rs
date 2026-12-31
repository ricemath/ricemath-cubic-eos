//! Plain API compatibility pins. Regenerate deliberately with:
//! `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --generate`
//! The tests only read pins; generation is an explicit benchmark command.
use std::collections::BTreeMap;
use std::fs;

#[path = "plain_support/mod.rs"]
mod plain_api;

// not here: error_kind: C-only helper of the error code, no numbers
// not here: error_kind_name: C-only helper of the error code, gives a text
// not here: ge_ln_phi: C name of ln_phi_ge, pinned under that name
// not here: ge_params: C name of the excess-Gibbs parameter functions, pinned under their names
// not here: kij_value: C name of the method KijModel::value
// not here: mixture_check: C-only check of a mixture; Mixture::new is the Rust form
// not here: note_text: C-only helper, gives a text
// not here: phase_envelope_size: C-only size helper, whole numbers only
// not here: version: gives a text

fn mismatches(
    pins: &str,
    current: &BTreeMap<String, String>,
) -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let mut failures = Vec::new();
    for pin in pins
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let (name, expected) = pin.split_once('\t').ok_or("invalid pin row")?;
        if current.get(name).map(String::as_str) != Some(expected) {
            failures.push(name.to_owned());
        }
    }
    Ok(failures)
}

// Given pinned signatures and bits, when the current API differs, then name the changed function.
#[test]
fn plain_signatures_and_result_bits_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    let pins = fs::read_to_string("tests/data/plain_api.txt")?;
    let current = plain_api::snapshot()?;
    assert_ne!(plain_api::serialize(&current)?, "");
    let failures = mismatches(&pins, &current)?;
    assert!(
        failures.is_empty(),
        "changed or missing functions: {failures:?}"
    );
    assert!(pins.lines().count() > 100, "empty compatibility baseline");
    Ok(())
}

// Given the public API, when the scope table is checked, then each function has a classification.
#[test]
fn uncertainty_table_covers_public_functions() -> Result<(), Box<dyn core::error::Error>> {
    let document = fs::read_to_string("docs/uncertainty-scope.md")?;
    let observations = plain_api::snapshot()?;
    for (name, _) in plain_api::signatures()? {
        if let Some(name) = name.strip_prefix("rust::") {
            let plain = ["_u_f32", "_u", "_propagate"]
                .iter()
                .find_map(|suffix| name.strip_suffix(suffix))
                .filter(|base| document.contains(&format!("| `{base}` | ")));
            if plain.is_some() || name.starts_with("uncertain::") {
                continue;
            }
            let prefix = format!("| `{name}` | ");
            let row = document.lines().find(|line| line.starts_with(&prefix));
            assert!(row.is_some(), "missing scope row: {name}");
            let row = row.ok_or("missing scope row")?;
            assert!(
                row.contains("In scope") || row.contains("Not in scope:"),
                "{name}"
            );
            if row.contains("| In scope |") {
                for precision in ["f64", "f32"] {
                    for point in 0..3 {
                        assert!(
                            observations.iter().any(|(key, value)| {
                                key.starts_with(&format!("bits::{name}::"))
                                    && key.ends_with(&format!("::{precision}"))
                                    && value
                                        .split(';')
                                        .any(|sample| sample.starts_with(&format!("{point}=")))
                            }),
                            "missing scalar observation: {name} {precision} {point}"
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

// Given changed or removed API rows, when checked, then reject each and permit additions.
#[test]
fn changed_signatures_and_bits_name_the_function() -> Result<(), Box<dyn core::error::Error>> {
    let baseline = "rust::eos::alpha\told signature\nbits::eos::alpha::f64::0\t1234\n";
    let current = BTreeMap::from([
        ("rust::eos::alpha".to_owned(), "new signature".to_owned()),
        ("bits::eos::alpha::f64::0".to_owned(), "1235".to_owned()),
    ]);
    assert_eq!(
        mismatches(baseline, &current)?,
        ["rust::eos::alpha", "bits::eos::alpha::f64::0"]
    );
    assert_eq!(mismatches(baseline, &BTreeMap::new())?.len(), 2);
    let extended = BTreeMap::from([
        ("rust::eos::alpha".to_owned(), "old signature".to_owned()),
        ("bits::eos::alpha::f64::0".to_owned(), "1234".to_owned()),
        ("rust::eos::new_function".to_owned(), "new".to_owned()),
    ]);
    assert_eq!(mismatches(baseline, &extended)?, Vec::<String>::new());
    Ok(())
}

// Given generic methods, private functions and comment examples, when scanned, then keep public signatures.
#[test]
fn scanner_distinguishes_methods_and_ignores_comments() {
    let source = "/// pub fn fake() {}\nimpl<'a, T: Float> Mixture<'a, T> {\n    pub fn count(&self) -> usize {\n}\nfn hidden() {}\npub fn scalar<T: Float>(\n x: T,\n) -> T {\n";
    let found = plain_api::rust_signatures("example", source);
    assert_eq!(found.len(), 2);
    assert!(found.contains_key("rust::example::Mixture::count"));
    assert_eq!(
        found.get("rust::example::scalar").map(String::as_str),
        Some("pubfnscalar<T:Float>(x:T,)->T")
    );
}

// Given Cargo.toml, when the libm line is read, then the version is exact: all ricemath libraries share one libm.
#[test]
fn libm_version_is_exact() -> Result<(), Box<dyn core::error::Error>> {
    let manifest = fs::read_to_string("Cargo.toml")?;
    let line = manifest
        .lines()
        .find(|line| line.starts_with("libm"))
        .ok_or("no libm line")?;
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
    assert!(!manifest.contains("force-soft-floats"));
    Ok(())
}

// Repository lists are excluded from the crate archive, as is this test target.
/// Given each assigned module, when its list is read, then each missing form has a reason.
#[test]
fn assigned_lists_have_examples_and_reasons() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for module in [
        "alpha",
        "envelope",
        "eos",
        "flash",
        "flash_energy",
        "flash_stable",
        "fugacity",
        "mixing",
        "mixing_ge",
        "rachford_rice",
        "residual",
        "roots",
        "volume",
        "wilson",
    ] {
        let list =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let mut count = 0;
        for line in list.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells[2..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "missing reason: {module}: {line}");
            }
            if cells[4] != "-" {
                assert!(!cells[7].is_empty(), "missing example: {module}: {line}");
            }
            count += 1;
        }
        assert!(count > 0, "empty list: {module}");
    }
}

