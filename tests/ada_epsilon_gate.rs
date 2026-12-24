//! Guards the Ada tolerance: no file under ada/ may use the attribute 'Epsilon
//! (the declared-digits value); the gate uses `Real'Model_Epsilon`, the machine epsilon.

use std::fs;
use std::path::Path;

/// True when `line` uses the attribute `'Epsilon` (not `'Model_Epsilon` or a longer name).
fn uses_epsilon_attribute(line: &str) -> bool {
    let mut rest = line;
    while let Some(at) = rest.find("'Epsilon") {
        let after = rest[at + "'Epsilon".len()..].chars().next();
        if !matches!(after, Some(c) if c.is_ascii_alphanumeric() || c == '_') {
            return true;
        }
        rest = &rest[at + 1..];
    }
    false
}

fn walk(dir: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(dir).expect("read ada dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            walk(&path, out);
        } else if let Ok(text) = fs::read_to_string(&path) {
            for (n, line) in text.lines().enumerate() {
                if uses_epsilon_attribute(line) {
                    out.push(format!("{}:{}", path.display(), n + 1));
                }
            }
        }
    }
}

#[test]
fn given_ada_sources_when_scanned_then_no_epsilon_attribute() {
    let mut hits = Vec::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("ada"),
        &mut hits,
    );
    assert!(hits.is_empty(), "Real'Epsilon used at: {hits:?}");
}

#[test]
fn given_model_epsilon_when_scanned_then_not_flagged() {
    assert!(!uses_epsilon_attribute("return Real'Model_Epsilon;"));
    assert!(!uses_epsilon_attribute("Eps : constant Real := Epsilon;"));
    assert!(uses_epsilon_attribute("return Real'Epsilon / 2.0;"));
    assert!(uses_epsilon_attribute("x := Real'Epsilon"));
}

#[test]
fn given_gate_when_read_then_epsilon_check_is_present() {
    let gate = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"))
        .expect("read gate");
    assert!(gate.contains("'Epsilon([^A-Za-z0-9_]|$)"));
}
