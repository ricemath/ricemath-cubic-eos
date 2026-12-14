//! Given the C release workflow, its text keeps the release rules.
use std::fs;

const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(rel: &str) -> String {
    fs::read_to_string(format!("{}/../{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default()
}

fn check(text: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !text.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec.split('@').nth(1).unwrap_or("");
        let sha = sha.split_whitespace().next().unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    for t in TARGETS {
        if !text.contains(&format!("target: {t}")) {
            return Err(format!("missing target {t}"));
        }
    }
    if !text.contains("SHA256SUMS.txt") {
        return Err("no SHA256SUMS.txt".into());
    }
    let release = text
        .split("\n  release:\n")
        .nth(1)
        .ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release has no if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release is not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes_the_check() {
    let t = read(".github/workflows/c-release.yml");
    assert!(!t.is_empty());
    assert_eq!(check(&t), Ok(()));
}

#[test]
fn removing_the_push_gate_fails() {
    let t = read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(check(&t).is_err());
}

#[test]
fn dispatch_in_release_condition_fails() {
    let t = read(".github/workflows/c-release.yml").replace(
        "if: github.event_name == 'push' &&",
        "if: github.event_name == 'push' || github.event_name == 'workflow_dispatch' &&",
    );
    assert!(check(&t).is_err());
}

#[test]
fn removing_a_sha_pin_fails() {
    let t = read(".github/workflows/c-release.yml").replace(
        "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
        "actions/upload-artifact@v7",
    );
    assert!(check(&t).is_err());
}

#[test]
fn docs_have_the_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-cubic-eos/releases"));
    assert!(d.contains("ricemath-cubic-eos-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}
