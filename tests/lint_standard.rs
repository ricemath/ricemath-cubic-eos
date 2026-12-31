//! Given repository lint policy, enforce its checks through the standard-library checker.
use std::io::Write;
use std::path::Path;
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

fn checker(arguments: &[&str]) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg("tools/lint/check_lints.py")
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

fn exceptions(source: &str) -> String {
    let mut child = Command::new("python3")
        .args(["-I", "-c"])
        .arg(concat!(
            "import runpy, sys; ",
            "check = runpy.run_path(sys.argv[1])['rust_exceptions']; ",
            "faults = []; count = check(sys.stdin.read(), 'src/probe.rs', faults); ",
            "print(count); print('\\n'.join(faults))"
        ))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py"))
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
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// Given valid policy files, when checked, then configuration and baseline checks pass.
#[test]
fn repository_conforms_to_standard() {
    if python_missing() {
        return;
    }
    let output = checker(&[]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("baseline exceptions")
    );
}

/// Given a valid copy, when policy is weakened, then each self-test mutation is rejected.
#[test]
fn self_test_rejects_policy_regressions() {
    if python_missing() {
        return;
    }
    let output = checker(&["--self-test"]);
    assert!(output.status.success(), "{output:?}");
}

/// Given nested lint attributes, when counted, then each lint counts and reasons are required.
#[test]
fn counts_lints_and_rejects_forbidden_attributes() {
    if python_missing() {
        return;
    }
    assert_eq!(
        exceptions(r#"#[cfg_attr(test, expect(dead_code, unused_imports, reason = "test"))]"#),
        "2\n\n"
    );
    assert!(
        exceptions("#[cfg_attr(test, allow(dead_code))]").contains("allow attribute is forbidden")
    );
    assert!(exceptions("#[expect(dead_code)]").contains("expect attribute needs a reason string"));
    assert_eq!(
        exceptions(
            r##"// #[allow(dead_code)]
const TEXT: &str = "#[expect(dead_code)]";
"##
        ),
        "0\n\n"
    );
}

/// Given quoted rationale, when checked, then its text cannot introduce lint attributes.
#[test]
fn rationale_text_does_not_change_lint_counts() {
    if python_missing() {
        return;
    }
    assert_eq!(
        exceptions(r#"#[expect(dead_code, reason = "avoid allow(dead_code), expect(unused)")]"#),
        "1\n\n"
    );
    assert_eq!(
        exceptions(r#"#[expect(dead_code, /* allow(unused) */ reason = "test")]"#),
        "1\n\n"
    );
}

/// Given the gate, when inspected, then all five language and policy steps are enforced.
#[test]
fn gate_runs_all_lint_steps() {
    let gate = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"))
        .unwrap();
    for step in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{step}\"")), "missing {step}");
    }
    assert!(gate.contains("python3 -I tools/lint/check_lints.py --self-test"));
}

/// The text of a joined file, made at run time by `tools/parts.py`.
fn joined(name: &str) -> String {
    let out = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "tools/parts.py", "--show", name])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Given the report example, when checked, then it needs no lint exceptions.
#[test]
fn validation_report_has_no_lint_exceptions() {
    if python_missing() {
        return;
    }
    assert_eq!(
        exceptions(include_str!("../examples/validation_report.rs")),
        "0\n\n"
    );
    assert!(
        !joined("tools/lint/baseline.txt")
            .lines()
            .any(|line| line.starts_with("examples/validation_report.rs "))
    );
}
