//! Given the language pages, check that each one names every function that its package has.
use std::fs;
use std::path::Path;
use std::process::Command;

const PAGES: [(&str, &[&str]); 6] = [
    (
        "wasm/js/README.md",
        &[
            "critical_point",
            "critical_point_from",
            "full_phase_envelope",
            "ph_flash",
            "phase_envelope",
            "phase_envelope_with_options",
            "ps_flash",
            "ln_phi_alpha",
            "mixture_ln_phi_alpha",
            "mixture_pressure_alpha",
            "mixture_z_alpha",
            "pressure_alpha",
            "pt_flash_stable",
            "pure_a_derivs",
            "z_alpha",
        ],
    ),
    (
        "r/README.md",
        &[
            "bubble_pressure",
            "dew_pressure",
            "mixture_d2a_dt2",
            "mixture_ln_phi_alpha",
            "mixture_params",
            "mixture_pressure_alpha",
            "mixture_z_alpha",
            "omega_b",
            "phase_compositions",
            "pt_flash",
            "pt_flash_stable",
            "rachford_rice",
            "residual_enthalpy",
            "residual_entropy",
            "residual_gibbs",
            "stability_test",
            "tangent_plane_distance",
            "translated_volume",
            "wilson_bubble_pressure",
            "wilson_bubble_temperature",
            "wilson_dew_pressure",
            "wilson_dew_temperature",
            "wilson_flash",
            "wilson_vapor_fraction",
        ],
    ),
    (
        "java/README.md",
        &[
            "alpha_derivs",
            "ln_phi_alpha",
            "mixture_ln_phi_alpha",
            "mixture_pressure_alpha",
            "mixture_z_alpha",
            "pressure_alpha",
            "pure_a_derivs",
            "z_alpha",
        ],
    ),
    (
        "csharp/README.md",
        &[
            "alpha_derivs",
            "ln_phi_alpha",
            "mixture_ln_phi_alpha",
            "mixture_pressure_alpha",
            "mixture_z_alpha",
            "pressure_alpha",
            "pt_flash_stable",
            "pure_a_derivs",
            "z_alpha",
        ],
    ),
    (
        "fortran/README.md",
        &[
            "alpha_derivs",
            "ln_phi_alpha",
            "mixture_ln_phi_alpha",
            "mixture_pressure_alpha",
            "mixture_z_alpha",
            "pressure_alpha",
            "pt_flash_stable",
            "pure_a_derivs",
            "z_alpha",
        ],
    ),
    (
        "cobol/README.md",
        &[
            "ln_phi_shift",
            "m_factor",
            "omega_a",
            "omega_b",
            "pure_b",
            "pure_da_dt",
            "rachford_rice",
            "saturation_pressure",
            "saturation_temperature",
            "saturation_z",
            "translated_volume",
            "wilson_ln_k",
            "wilson_pressure",
            "z_phase",
            "z_roots",
        ],
    ),
];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn key(name: &str) -> String {
    name.replace('_', "").to_lowercase()
}

/// Reads the plain-words paragraph that follows a `###` heading of a function.
fn plain_words(text: &str, name: &str) -> Option<String> {
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let heading = line.strip_prefix("### ").map(|rest| rest.trim_matches('`'));
        if heading.is_some_and(|rest| key(rest) == key(name)) {
            let body: Vec<&str> = lines
                .by_ref()
                .take_while(|next| !next.starts_with("##"))
                .collect();
            let at = body
                .iter()
                .position(|next| next.contains("**In plain words:**"))?;
            let first = body[at].split("**In plain words:**").nth(1)?;
            return Some(first.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    None
}

#[test]
fn each_listed_function_has_a_section_with_the_reference_words() {
    let reference = read("docs/pages/functions.md");
    for (page, names) in PAGES {
        let text = read(page);
        for name in names {
            let wanted = plain_words(&reference, name).unwrap();
            let found = plain_words(&text, name);
            assert_eq!(found.as_deref(), Some(wanted.as_str()), "{page}: {name}");
        }
    }
}

#[test]
fn a_function_a_language_does_not_have_is_on_the_not_in_this_language_line() {
    for (page, _) in PAGES {
        let text = read(page);
        let line = text
            .lines()
            .find(|line| line.starts_with("Not in this language: "))
            .unwrap();
        assert!(line.contains("force_scalar_kernel"), "{page}");
        for name in ["pt_flash_stable", "alpha_derivs"] {
            assert!(!line.contains(name), "{page}: {name} is in the language");
        }
    }
}

#[test]
fn the_page_check_passes_and_its_self_test_passes() {
    for arguments in [
        vec!["-I", "tools/check_pages.py"],
        vec!["-I", "tools/check_pages.py", "--self-test"],
    ] {
        let output = Command::new("python3")
            .args(&arguments)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

const USER_GUIDES: &[&str] = &[
    "cobol/README.md",
    "docs/excel-xll.md",
    "docs/excel.md",
    "docs/matlab.md",
];

#[test]
fn given_language_guides_when_read_then_build_words_stay_in_technical_notes() {
    for page in USER_GUIDES {
        let text = read(page);
        let mut fenced = false;
        for line in text
            .lines()
            .take_while(|line| *line != "## Technical notes")
        {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
            }
            if fenced {
                continue;
            }
            let plain = line.replace(['*', '`'], "").to_lowercase();
            for word in [
                "the gate",
                "gate.sh",
                "gate green",
                "owner step",
                "owner check",
                "the owner",
                "owner decision",
                "later task",
                "later row",
                "(d54)",
                "(d55)",
            ] {
                let found = plain.match_indices(word).any(|(at, _)| {
                    plain[at + word.len()..]
                        .chars()
                        .next()
                        .is_none_or(|next| !next.is_alphanumeric() && next != '_')
                });
                assert!(!found, "{page}: {line}");
            }
        }
    }
}

#[test]
fn given_language_guides_when_scanned_then_work_headings_are_absent() {
    for page in USER_GUIDES {
        let text = read(page);
        for line in text.lines() {
            assert!(
                ![
                    "## Status",
                    "## Lint and tests",
                    "## Lint",
                    "## Tests",
                    "## Test"
                ]
                .contains(&line),
                "{page}: {line}"
            );
            if line.starts_with('#') {
                assert!(
                    !line.to_lowercase().contains("(owner steps)"),
                    "{page}: {line}"
                );
            }
        }
    }
}

#[test]
fn given_language_guides_when_read_then_notes_and_footer_finish_the_page() {
    for page in USER_GUIDES {
        let text = read(page);
        let (_, notes) = text.split_once("\n## Technical notes\n").unwrap();
        assert!(!notes.lines().any(|line| line.starts_with("## ")), "{page}");
        let (_, footer) = notes.split_once("\n---\n").unwrap();
        assert!(footer.contains("Copyright (c) 2026"), "{page}");
        let (_, tail) = footer.split_once("at your option.").unwrap();
        let tail = tail.trim();
        assert!(
            tail.is_empty() || tail == "<!-- user-page -->",
            "{page}: {tail}"
        );
    }
}
