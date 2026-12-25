//! Compiles and runs the Java compatibility and uncertainty replay tests when a JDK is present.
mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;

fn lib() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    ["release", "debug"]
        .iter()
        .map(|p| {
            root.join("target")
                .join(p)
                .join("libricemath_cubic_eos_capi.so")
        })
        .find(|p| p.exists())
}

fn run(class: &str, extra: &[&str]) {
    let Some(lib) = lib() else { return };
    if !tool_present::tool_present("javac", "--version") {
        return;
    }
    if !tool_present::tool_present("java", "-version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = std::env::temp_dir().join(format!("cubiceos_java_compat_classes_{class}"));
    let main = root.join("java/src/main/java/com/ricemath/cubiceos");
    let test = root.join("java/src/test/java/com/ricemath/cubiceos");
    let mut sources: Vec<PathBuf> = std::fs::read_dir(&main)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    sources.push(test.join("CompatTest.java"));
    sources.push(test.join("UncertainReplayTest.java"));
    let status = Command::new("javac")
        .args(["--release", "22", "-Xlint:all", "-Werror", "-d"])
        .arg(&out)
        .args(&sources)
        .status()
        .expect("run javac");
    assert!(status.success());
    let run = Command::new("java")
        .arg("--enable-native-access=ALL-UNNAMED")
        .arg(format!("-Dricemath.cubic-eos.lib={}", lib.display()))
        .arg("-cp")
        .arg(&out)
        .arg(format!("com.ricemath.cubiceos.{class}"))
        .args(extra)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn java_plain_calls_compile_and_keep_results() {
    run("CompatTest", &[]);
}

#[test]
fn java_uncertain_reference_replay() {
    run(
        "UncertainReplayTest",
        &["tests/data/uncertain_reference.tsv"],
    );
}
