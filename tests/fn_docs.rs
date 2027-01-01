//! Given Rust source, enforce documentation sections through the Python gate check.
use std::process::{Command, Output, Stdio};

/// Tells whether `python3` is missing; a test of the repository tools then skips with a reason.
fn python_missing() -> bool {
    let missing = Command::new("python3").arg("-V").output().is_err();
    if missing {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("SKIPPED: python3 is not installed");
    }
    missing
}
use std::{io::Write, path::Path};

fn check(source: &str) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args(["-I", "-c"])
        .arg(concat!(
            "import runpy, sys; ",
            "check = runpy.run_path(sys.argv[1])['check_source']; ",
            "errors = check(sys.stdin.read(), 'src/nested/sample.rs'); ",
            "print('\\n'.join(errors)); sys.exit(bool(errors))"
        ))
        .arg(script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const DOCS: &str = "/// # Usage\n/// Call this function.\n/// # Examples\n/// Example.\n/// # See also\n/// Related function.\n";

/// Given missing sections, when checked, then every missing section and location is reported.
#[test]
fn missing_sections_are_reported() {
    if python_missing() {
        return;
    }
    let output = check("pub fn absent() {}\n");
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostic.contains("src/nested/sample.rs:1: absent"));
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(diagnostic.contains(section), "{diagnostic}");
    }
}

/// Given complete docs, when a multiline public method returns Result, then Errors is required.
#[test]
fn result_requires_errors_and_attributes_preserve_docs() {
    if python_missing() {
        return;
    }
    let signature = "#[must_use]\n#[cfg(\n    feature = \"std\"\n)]\npub fn fallible<T>(\n    value: T,\n) -> core::result::Result<T, ()> { Ok(value) }\n";
    let output = check(&format!("{DOCS}{signature}"));
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostic.contains("# Errors"), "{diagnostic}");
    assert!(!diagnostic.contains("# Usage"), "{diagnostic}");
    assert!(
        check(&format!("{DOCS}/// # Errors\n/// On failure.\n{signature}"))
            .status
            .success()
    );
    let generic = "pub fn generic<F: Fn() -> ()>(f: F) -> Result<(), ()> { Ok(()) }";
    assert_eq!(check(&format!("{DOCS}{generic}")).status.code(), Some(1));
    let callback = "pub fn callback(f: fn() -> Result<(), ()>) -> usize { 0 }";
    assert!(check(&format!("{DOCS}{callback}")).status.success());
    assert!(
        check(&format!(
            "impl Example {{\n{DOCS}pub fn method(&self) {{}}\n}}"
        ))
        .status
        .success()
    );
}

/// Given examples and private items, when checked, then only real public functions count.
#[test]
fn comments_strings_private_items_and_fenced_headings() {
    if python_missing() {
        return;
    }
    let ignored = r####"
// pub fn comment() {}
/* outer /* pub fn nested() {} */ pub fn still_comment() {} */
const TEXT: &str = r###"pub fn raw_string() {}"###;
const OTHER: &str = "pub fn string() {}";
fn private() {}
pub(crate) fn internal() {}
"####;
    assert!(check(ignored).status.success());
    let fake = "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn undocumented() {}";
    assert_eq!(check(fake).status.code(), Some(1));
    let output = check(&format!("{DOCS}pub fn first() {{}}\npub fn second() {{}}"));
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8(output.stdout).unwrap().contains("second"));
}

/// Given the crate and gate, when checked, then documentation passes and both checks are wired in.
#[test]
fn crate_passes_and_gate_enforces_docs() {
    if python_missing() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
    assert!(gate.contains("--no-deps"));
}
