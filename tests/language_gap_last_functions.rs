//! Given the language bindings, their fourteen final named gaps stay closed.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn given_completed_bindings_when_checked_then_fourteen_named_gaps_stay_closed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let checker = root.join("tools/check_language_functions.py");
    if !checker.is_file() {
        println!("repository language coverage files absent; skipping checkout-only check");
        return;
    }
    let output = Command::new("python3")
        .arg("-I")
        .arg(checker)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let targets: &[(&str, &[&str])] = &[
        (
            "go",
            &[
                "ge_ln_phi",
                "phase_envelope_size",
                "pure_a_derivs",
                "pure_a_derivs_propagate",
                "pure_a_derivs_u",
            ],
        ),
        ("java", &["phase_envelope_size"]),
        ("matlab", &["phase_envelope_size"]),
        (
            "perl",
            &[
                "ge_ln_phi",
                "ge_params",
                "kij_value",
                "mixture_check",
                "phase_envelope_size",
            ],
        ),
        ("r", &["phase_envelope_size", "version"]),
    ];
    for (language, functions) in targets {
        let path = root.join(format!("tools/language_gaps/{language}.txt"));
        let gaps = if path.exists() {
            fs::read_to_string(path).unwrap()
        } else {
            String::new()
        };
        for function in *functions {
            assert!(
                !gaps.lines().any(|line| line == *function),
                "{language}: {function} is still a gap"
            );
        }
    }
}
