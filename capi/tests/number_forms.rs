//! Number forms are generated from the shared index and preserve the C boundary contract.
use std::path::Path;
use std::process::Command;

#[test]
fn indexed_forms_are_generated_and_exceptions_are_documented() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let run = Command::new("python3")
        .current_dir(root)
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
}
