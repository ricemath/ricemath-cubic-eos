//! Given/When/Then regression tests for independent language gap files.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

fn tree(name: &str) -> Option<PathBuf> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    assert!(tool.is_file() || !Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
    if !tool.is_file() {
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_language_gaps_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    for folder in ["capi/include", "go", "java"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::write(root.join("go/api.go"), "").unwrap();
    fs::write(root.join("java/api.java"), "").unwrap();
    fs::write(
        root.join("capi/include/demo.h"),
        "void rm_demo_alpha(void);\nvoid rm_demo_beta(void);\n",
    )
    .unwrap();
    Some(root)
}

fn run(root: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
    )
}

fn good(root: &Path, args: &[&str]) {
    let (ok, text) = run(root, args);
    assert!(ok, "{text}");
}

fn text(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn given_two_languages_when_initializing_then_each_has_a_sorted_file() {
    let Some(root) = tree("initialize") else {
        return;
    };
    let (ok, message) = run(&root, &[]);
    assert!(
        !ok && message.contains("go: alpha is absent") && message.contains("java: alpha is absent")
    );
    good(&root, &["--write"]);
    for language in ["go", "java"] {
        assert_eq!(
            text(&root, &format!("tools/language_gaps/{language}.txt")),
            format!("{HEADER}alpha\nbeta\n")
        );
    }
    good(&root, &[]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn given_present_function_when_writing_then_only_its_language_file_changes() {
    let Some(root) = tree("shrink") else { return };
    good(&root, &["--write"]);
    let other = root.join("tools/language_gaps/java.txt");
    let bytes = fs::read(&other).unwrap();
    let modified = fs::metadata(&other).unwrap().modified().unwrap();
    fs::write(root.join("go/api.go"), "alpha").unwrap();
    let (ok, message) = run(&root, &[]);
    assert!(!ok && message.contains("go: alpha is there: run --write"));
    good(&root, &["--write"]);
    assert_eq!(
        text(&root, "tools/language_gaps/go.txt"),
        format!("{HEADER}beta\n")
    );
    assert_eq!(fs::read(&other).unwrap(), bytes);
    assert_eq!(fs::metadata(&other).unwrap().modified().unwrap(), modified);
    fs::write(root.join("go/api.go"), "alpha beta").unwrap();
    good(&root, &["--write"]);
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    fs::write(root.join("go/api.go"), "").unwrap();
    let (ok, message) = run(&root, &["--write"]);
    assert!(!ok && message.contains("go: alpha is absent"));
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    assert_eq!(fs::read(&other).unwrap(), bytes);
    // A newly absent function cannot be appended to an existing language file either.
    fs::write(root.join("java/api.java"), "alpha").unwrap();
    fs::write(root.join("go/api.go"), "alpha beta").unwrap();
    good(&root, &["--write"]);
    fs::write(root.join("java/api.java"), "").unwrap();
    let (ok, message) = run(&root, &["--write"]);
    assert!(!ok && message.contains("java: alpha is absent"));
    assert_eq!(
        text(&root, "tools/language_gaps/java.txt"),
        format!("{HEADER}beta\n")
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn given_invalid_gap_files_when_checking_or_writing_then_errors_are_preserved() {
    let Some(root) = tree("invalid") else { return };
    good(&root, &["--write"]);
    let invalid = root.join("tools/language_gaps/unknown.txt");
    fs::write(&invalid, format!("{HEADER}alpha\n")).unwrap();
    for mode in [vec![], vec!["--write"]] {
        let (ok, message) = run(&root, &mode);
        assert!(!ok && message.contains("unknown.txt") && message.contains("language"));
    }
    fs::remove_file(invalid).unwrap();
    let old = root.join("tools/language_gaps.txt");
    fs::write(&old, "alpha: go java\n").unwrap();
    for mode in [vec![], vec!["--write"]] {
        let (ok, message) = run(&root, &mode);
        assert!(!ok && message.contains("tools/language_gaps.txt"));
        assert!(message.contains("git rm tools/language_gaps.txt"));
        assert!(message.contains("python3 -I tools/check_language_functions.py --write"));
    }
    fs::remove_file(old).unwrap();
    fs::write(
        root.join("tools/language_gaps/go.txt"),
        format!("{HEADER}alpha: go\n"),
    )
    .unwrap();
    let (ok, message) = run(&root, &[]);
    assert!(!ok && message.contains("go.txt"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn given_exceptions_when_checking_then_invalid_reasons_and_unused_rows_still_fail() {
    let Some(root) = tree("exceptions") else {
        return;
    };
    good(&root, &["--write"]);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(
        root.join("docs/language-coverage.md"),
        "| go | alpha | later |\n",
    )
    .unwrap();
    let (ok, message) = run(&root, &[]);
    assert!(!ok && message.contains("this is no reason: later"));
    fs::write(
        root.join("docs/language-coverage.md"),
        "| go | gamma | no equivalent type |\n",
    )
    .unwrap();
    let (ok, message) = run(&root, &[]);
    assert!(!ok && message.contains("the exception is not necessary"));
    fs::remove_dir_all(root).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Gap test",
            "-c",
            "user.email=gap@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat())
    );
}

#[test]
fn given_independent_languages_when_merging_then_both_completions_survive() {
    let Some(root) = tree("merge") else { return };
    if Command::new("git").arg("--version").output().is_err() {
        fs::remove_dir_all(root).unwrap();
        return;
    }
    good(&root, &["--write"]);
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "Initial gaps"]);
    git(&root, &["checkout", "-qb", "go-completion"]);
    fs::write(root.join("go/api.go"), "alpha").unwrap();
    good(&root, &["--write"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "Complete alpha in Go"]);
    git(&root, &["checkout", "-qb", "java-completion", "HEAD~1"]);
    fs::write(root.join("java/api.java"), "alpha").unwrap();
    good(&root, &["--write"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "Complete alpha in Java"]);
    git(&root, &["merge", "--no-edit", "go-completion"]);
    for language in ["go", "java"] {
        assert_eq!(
            text(&root, &format!("tools/language_gaps/{language}.txt")),
            format!("{HEADER}beta\n")
        );
    }
    good(&root, &[]);
    fs::remove_dir_all(root).unwrap();
}
