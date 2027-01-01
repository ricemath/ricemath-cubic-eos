//! The remaining mixture APIs document their uncertainty form or an explicit reason.
#![cfg(test)]

use std::{fs, path::PathBuf};

#[test]
fn named_functions_have_no_unfinished_uncertainty_marks() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("number-form lists are absent from the unpacked package");
        return;
    }
    for (module, name) in [
        ("alpha", "mixture_ln_phi_alpha"),
        ("alpha", "mixture_z_alpha"),
        ("envelope", "critical_point"),
        ("envelope", "critical_point_from"),
        ("flash_energy", "ph_flash"),
        ("flash_energy", "ps_flash"),
        ("fugacity", "ln_phi"),
        ("mixing_ge", "ln_phi_ge"),
        ("rachford_rice", "phase_compositions"),
        ("rachford_rice", "rachford_rice"),
    ] {
        let text = fs::read_to_string(lists.join(format!("{module}.tsv")))
            .unwrap_or_else(|error| panic!("{module}::{name}: {error}"));
        let mut lines = text.lines();
        let header: Vec<_> = lines
            .next()
            .expect("number-form header")
            .split('\t')
            .collect();
        let reason_index = header
            .iter()
            .position(|&column| column == "reason")
            .expect("reason column");
        let uncertain_index = header
            .iter()
            .position(|&column| column == "uncertain")
            .expect("uncertain column");
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: missing number-form row"));
        let columns: Vec<_> = row.split('\t').collect();
        let reason = columns.get(reason_index).expect("reason field");
        assert!(!reason.contains("to do"), "{module}::{name}: {reason}");
        assert!(
            columns.get(uncertain_index) == Some(&"yes") || reason.contains("uncertain: "),
            "{module}::{name}: no uncertainty form or reason"
        );
    }
}
