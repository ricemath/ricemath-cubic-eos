//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a false
//! linter on its own small PATH. The crate package has no tools/ folder: then the tests pass with a message.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The repository root, or None (with a message) when the script is not in this package.
fn script_path() -> Option<PathBuf> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
    if script.is_file() {
        Some(script)
    } else {
        println!("skipped: tools/lint.sh is not in this package");
        None
    }
}

fn run(dir: &Path, program: &str, args: &[&str], path: &str) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("run command")
}

/// Supply shell utilities without exposing any installed language linters.
fn isolated_path(bin: &Path) -> String {
    for tool in [
        "sh", "dirname", "mktemp", "rm", "grep", "cat", "touch", "git", "sort", "cut", "tee",
    ] {
        // Keep executables read-only during parallel setup and spawning: copying them can race
        // with execution and report ETXTBSY. Links still expose only these selected utilities.
        std::os::unix::fs::symlink(Path::new("/usr/bin").join(tool), bin.join(tool))
            .expect("link shell utility");
    }
    bin.to_string_lossy().into_owned()
}

/// A repository with the script, the folders go/ and perl/, one commit and an origin ref at it.
fn make_repo(name: &str, script: &Path) -> Option<(PathBuf, String)> {
    let dir = std::env::temp_dir().join(format!("lint_script_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools")).expect("tools dir");
    fs::create_dir_all(dir.join("go")).expect("go dir");
    fs::create_dir_all(dir.join("perl/lib")).expect("perl dir");
    fs::copy(script, dir.join("tools/lint.sh")).expect("copy script");
    fs::write(dir.join("go/a.go"), "package a\n").expect("go file");
    fs::write(dir.join("perl/lib/A.pm"), "1;\n").expect("perl file");
    let bin = dir.join("fakebin");
    fs::create_dir_all(&bin).expect("bin dir");
    // Each fake linter fails when the file LINT_FAIL names its language exists.
    for (tool, marker) in [
        ("gofmt", "go"),
        ("go", "go"),
        ("golangci-lint", "go"),
        ("perlcritic", "perl"),
        ("podchecker", "perl"),
    ] {
        let body = format!(
            "#!/bin/sh\n[ ! -e \"{}/fail-{marker}\" ] || {{ echo finding >&2; exit 1; }}\n",
            dir.display()
        );
        fs::write(bin.join(tool), body).expect("fake tool");
        let _ = Command::new("chmod").arg("+x").arg(bin.join(tool)).output();
    }
    let path = isolated_path(&bin);
    if !run(&dir, "git", &["init", "-q"], &path).status.success() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: git"
        );
        println!("skipped: git is not installed");
        return None;
    }
    run(&dir, "git", &["add", "-A"], &path);
    run(&dir, "git", &["commit", "-q", "-m", "start"], &path);
    run(
        &dir,
        "git",
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
        &path,
    );
    Some((dir, path))
}

fn lint(dir: &Path, path: &str, args: &[&str]) -> (bool, String) {
    let mut all = vec!["tools/lint.sh"];
    all.extend_from_slice(args);
    let out = run(dir, "sh", &all, path);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

/// Given a clean branch, when the script runs with no argument, then it names no language.
#[test]
fn clean_branch_lints_nothing() {
    let Some(script) = script_path() else { return };
    let Some((dir, path)) = make_repo("clean", &script) else {
        return;
    };
    let (ok, text) = lint(&dir, &path, &[]);
    assert!(ok, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

/// Given a new file of one language that is not in git, when the script runs, then it lints this language only.
#[test]
fn new_file_lints_only_its_language() {
    let Some(script) = script_path() else { return };
    let Some((dir, path)) = make_repo("new", &script) else {
        return;
    };
    fs::write(dir.join("perl/lib/B.pm"), "1;\n").expect("new file");
    let (ok, text) = lint(&dir, &path, &[]);
    assert!(ok, "{text}");
    assert!(text.contains("lint: perl is done"), "{text}");
    assert!(!text.contains("lint: go"), "{text}");
}

/// Given a finding, when the script runs, then it exits 1 and names the language.
#[test]
fn finding_exits_one_and_names_language() {
    let Some(script) = script_path() else { return };
    let Some((dir, path)) = make_repo("red", &script) else {
        return;
    };
    fs::write(dir.join("fail-go"), "").expect("marker");
    fs::write(dir.join("go/b.go"), "package a\n").expect("new file");
    let (ok, text) = lint(&dir, &path, &[]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");
    assert!(!text.contains("lint: perl"), "{text}");
}

/// Given a tool that is not installed, when the script needs it, then it fails.
#[test]
fn missing_tool_fails() {
    let Some(script) = script_path() else { return };
    let Some((dir, path)) = make_repo("missing", &script) else {
        return;
    };
    let _ = fs::remove_file(dir.join("fakebin/perlcritic"));
    let (ok, text) = lint(&dir, &path, &["perl"]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
    assert!(text.contains("MISSING TOOL: perlcritic"), "{text}");
}

/// Given all tools, when explicitly linting Perl, then the isolated tools pass.
#[test]
fn present_tools_pass() {
    let Some(script) = script_path() else { return };
    let Some((dir, path)) = make_repo("present", &script) else {
        return;
    };
    let (ok, text) = lint(&dir, &path, &["perl"]);
    assert!(ok, "{text}");
    assert!(text.contains("lint: perl is done"), "{text}");
    assert!(!text.contains("MISSING TOOL:"), "{text}");
}

/// Given two missing tools, when linting Perl, then both are named before linting.
#[test]
fn all_missing_tools_are_reported() {
    let Some(script) = script_path() else { return };
    let Some((dir, path)) = make_repo("missing_both", &script) else {
        return;
    };
    fs::remove_file(dir.join("fakebin/perlcritic")).expect("remove fake perlcritic");
    fs::remove_file(dir.join("fakebin/podchecker")).expect("remove fake podchecker");
    let (ok, text) = lint(&dir, &path, &["perl"]);
    assert!(!ok, "{text}");
    for tool in ["perlcritic", "podchecker"] {
        assert!(text.contains(&format!("MISSING TOOL: {tool}")), "{text}");
    }
    assert!(!text.contains("not found"), "{text}");
}
