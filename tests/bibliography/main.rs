//! Given a small sample crate, prove each failure of `tools/bibliography.py --check`.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "pub fn alpha() {}\n\n/// Plain.\npub fn beta() {}\n\npub fn beta_u() {}\n";
const WORKS: &str = "[soave1972]\nkind = \"paper\"\nauthors = [\"Soave, G.\"]\ntitle = \"T\"\nyear = 1972\nchecked = \"Crossref register, 2026-12-25\"\n";
const FUNCTIONS: &str = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [\n  { work = \"soave1972\", locator = \"missing\", read = \"none\", role = \"formula\" },\n]\n\n[\"beta\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#beta\"\n\n[\"beta_u\"]\nkind = \"same-as\"\nof = \"beta\"\n";
const METHODS: &str = "# Methods\n\n## alpha\n\nText.\n\n## beta\n\nText.\n";
const GAPS: &str = "alpha\twork not read\n";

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

fn put(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, text).unwrap();
}

fn tool(root: &Path, flag: &str) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Makes a sample in a folder of its own, writes the generated files, and checks it is clean.
fn sample(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("bibliography-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    put(&root, "src/lib.rs", LIB);
    put(&root, "README.md", "# Sample\n");
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCTIONS);
    put(&root, "docs/bibliography/first-gaps.txt", GAPS);
    put(&root, "docs/missing-citations.txt", GAPS);
    put(&root, "docs/methods/m.md", METHODS);
    fs::create_dir_all(root.join("spec")).unwrap();
    // beta_u is same-as of a complete function; alpha is the one gap
    assert!(tool(&root, "--write").0);
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "a clean sample must pass: {text}");
    root
}

/// Changes one file of a clean sample, writes the generated files again and returns the check result.
fn fails_after(name: &str, path: &str, from: &str, to: &str) -> String {
    let root = sample(name);
    let full = root.join(path);
    let text = fs::read_to_string(&full).unwrap();
    assert!(text.contains(from), "sample text changed: {from}");
    fs::write(&full, text.replace(from, to)).unwrap();
    let (ok, text) = tool(&root, "--check");
    assert!(!ok, "the check must fail: {text}");
    text
}

#[test]
fn a_public_function_with_no_entry_fails_and_is_named() {
    if python_missing() {
        return;
    }
    let root = sample("new_fn");
    put(
        &root,
        "src/lib.rs",
        &format!("{LIB}\npub fn gamma() {{}}\n"),
    );
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(text.contains("gamma: no entry"), "{text}");
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    if python_missing() {
        return;
    }
    let root = sample("late_gap");
    put(
        &root,
        "docs/missing-citations.txt",
        &format!("{GAPS}beta\tlate\n"),
    );
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(text.contains("beta"), "{text}");
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    if python_missing() {
        return;
    }
    let root = sample("missing_gap");
    put(&root, "docs/missing-citations.txt", "");
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(text.contains("alpha: not complete"), "{text}");
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    if python_missing() {
        return;
    }
    let root = sample("complete_gap");
    put(
        &root,
        "docs/missing-citations.txt",
        &format!("{GAPS}beta\treason\n"),
    );
    put(
        &root,
        "docs/bibliography/first-gaps.txt",
        &format!("{GAPS}beta\treason\n"),
    );
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(text.contains("beta: the function is complete"), "{text}");
}

#[test]
fn a_gap_name_that_is_not_in_src_fails() {
    if python_missing() {
        return;
    }
    let root = sample("ghost");
    put(
        &root,
        "docs/missing-citations.txt",
        &format!("{GAPS}ghost\treason\n"),
    );
    put(
        &root,
        "docs/bibliography/first-gaps.txt",
        &format!("{GAPS}ghost\treason\n"),
    );
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(
        text.contains("ghost: in docs/missing-citations.txt but no such public function"),
        "{text}"
    );
}

#[test]
fn a_ref_that_names_no_work_fails() {
    if python_missing() {
        return;
    }
    let text = fails_after(
        "nowork",
        "docs/bibliography/functions.toml",
        "work = \"soave1972\"",
        "work = \"nobody1900\"",
    );
    assert!(text.contains("nobody1900"), "{text}");
}

#[test]
fn a_via_ref_without_via_and_a_direct_ref_without_locator_fail() {
    if python_missing() {
        return;
    }
    let text = fails_after(
        "via",
        "docs/bibliography/functions.toml",
        "read = \"none\"",
        "read = \"via\"",
    );
    assert!(text.contains("read is via; write via"), "{text}");
    assert!(text.contains("needs a locator"), "{text}");
}

#[test]
fn a_missing_heading_fails() {
    if python_missing() {
        return;
    }
    let text = fails_after("heading", "docs/methods/m.md", "## beta", "## other");
    assert!(text.contains("beta"), "{text}");
}

#[test]
fn a_made_file_is_written_again_and_not_compared() {
    if python_missing() {
        return;
    }
    let root = sample("stale");
    put(&root, "docs/bibliography/works.bib", "hand edit\n");
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "{text}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("soave1972"), "{bib}");
}

#[test]
fn a_spec_citation_needs_its_work_key_and_may_not_read_more_than_the_register() {
    if python_missing() {
        return;
    }
    let root = sample("spec");
    let spec = "citations:\n  - source: \"Soave, G. (1972), T\"\n    locator: \"missing\"\n    read: none\n";
    put(&root, "spec/x.yaml", spec);
    let (ok, text) = tool(&root, "--check");
    assert!(!ok && text.contains("add 'work: soave1972'"), "{text}");
    let direct = spec
        .replace("    locator", "    work: soave1972\n    locator")
        .replace("read: none", "read: direct");
    put(&root, "spec/x.yaml", &direct);
    let (ok, text) = tool(&root, "--check");
    assert!(
        !ok && text.contains("more than the register says"),
        "{text}"
    );
}

#[test]
fn the_register_of_this_repository_is_clean() {
    if python_missing() {
        return;
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("docs/bibliography/works.toml").is_file() {
        let made = Command::new("python3")
            .current_dir(here)
            .args(["-I", "tools/parts.py", "--write"])
            .status();
        assert!(made.unwrap().success());
    }
    let (ok, text) = tool(here, "--check");
    assert!(ok, "{text}");
}

/// Given generated forms, when citations are checked, then only their plain functions need entries.
#[test]
fn generated_forms_inherit_plain_citations() {
    if python_missing() {
        return;
    }
    let root = sample("generated_forms");
    put(
        &root,
        "src/generated/nested/forms.rs",
        "pub fn alpha_ratio() {}\n",
    );
    let (ok, text) = tool(&root, "--check");
    assert!(ok, "generated forms inherit citations: {text}");
    put(&root, "src/handwritten.rs", "pub fn gamma_ratio() {}\n");
    let (ok, text) = tool(&root, "--check");
    assert!(!ok);
    assert!(text.contains("gamma_ratio: no entry"), "{text}");
}
