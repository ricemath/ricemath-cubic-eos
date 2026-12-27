//! Given a Linux build of the C library, its SONAME is the short name and a program linked by full path keeps only that name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const LIB_FILE: &str = "libricemath_cubic_eos_capi.so";
const SHORT_NAME: &str = "libricemath_cubic_eos_capi.so";

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(cmd: &mut Command) -> String {
    let started = cmd.output();
    assert!(started.is_ok(), "command must start: {started:?}");
    let Ok(out) = started else {
        return String::new();
    };
    assert!(
        out.status.success(),
        "command failed: {:?}\n{}",
        cmd,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Builds the shared library in a private target folder and returns its path.
fn built_library() -> PathBuf {
    let target = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-target");
    let root = manifest_dir().join("..");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    run(Command::new(cargo)
        .current_dir(&root)
        .env("CARGO_TARGET_DIR", &target)
        .args([
            "build",
            "--offline",
            "-p",
            "ricemath-cubic-eos-capi",
            "--lib",
        ]));
    let lib = target.join("debug").join(LIB_FILE);
    assert!(lib.is_file(), "missing {}", lib.display());
    lib
}

/// Returns the SONAME printed by readelf for an ELF file.
fn soname(path: &Path) -> String {
    let text = run(Command::new("readelf").arg("-d").arg(path));
    text.lines()
        .find(|l| l.contains("Library soname:"))
        .and_then(|l| l.split('[').nth(1))
        .and_then(|l| l.split(']').next())
        .unwrap_or("")
        .to_string()
}

#[test]
fn soname_is_the_short_name() {
    let lib = built_library();
    assert_eq!(soname(&lib), SHORT_NAME);
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = built_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    let made = std::fs::create_dir_all(&dir);
    assert!(made.is_ok(), "create folder: {made:?}");
    let exe = dir.join("smoke");
    let smoke = manifest_dir().join("tests").join("smoke.c");
    let include = manifest_dir().join("include");
    run(Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(&include)
        .arg(&smoke)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe));
    let needed: Vec<String> = run(Command::new("readelf").arg("-d").arg(&exe))
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1).and_then(|s| s.split(']').next()))
        .map(str::to_string)
        .collect();
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED list {needed:?} lacks {SHORT_NAME}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED list has a path: {needed:?}"
    );
}
