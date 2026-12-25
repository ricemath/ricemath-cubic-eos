//! Runs the Java measured-input test when a JDK is present.
mod tool_present;

use std::process::Command;

#[test]
fn java_measured_inputs_and_results() {
    if !tool_present::tool_present("javac", "--version") {
        return;
    }
    if !tool_present::tool_present("java", "-version") {
        return;
    }
    let out = std::env::temp_dir().join("cubiceos_java_measured_classes");
    let dir = "java/src/main/java/com/ricemath/cubiceos";
    let mut sources: Vec<String> = [
        "Measured",
        "UncertainResult",
        "CubicEosException",
        "ErrorKind",
    ]
    .iter()
    .map(|n| format!("{dir}/{n}.java"))
    .collect();
    sources.push("java/src/test/java/com/ricemath/cubiceos/MeasuredTest.java".to_string());
    let status = Command::new("javac")
        .args(["--release", "22", "-Xlint:all", "-Werror", "-d"])
        .arg(&out)
        .args(&sources)
        .status()
        .expect("run javac");
    assert!(status.success());
    let run = Command::new("java")
        .arg("-cp")
        .arg(&out)
        .arg("com.ricemath.cubiceos.MeasuredTest")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
