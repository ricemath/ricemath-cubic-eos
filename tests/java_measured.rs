//! Runs the Java measured-input test when a JDK is present.
use std::process::Command;

#[test]
fn java_measured_inputs_and_results() {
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
    let Ok(status) = Command::new("javac")
        .args(["--release", "22", "-Xlint:all", "-Werror", "-d"])
        .arg(&out)
        .args(&sources)
        .status()
    else {
        return;
    };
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
