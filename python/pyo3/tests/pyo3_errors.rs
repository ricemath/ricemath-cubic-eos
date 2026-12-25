//! Tests of the pyo3 package: workspace layout, pins, import and the error classes.
//!
//! The Python checks run `python3 -I` on the built module. The ctypes layer needs the C
//! library: `RICEMATH_CUBIC_EOS_LIB`, else `target/release/libricemath_cubic_eos_capi.so` of
//! the repository (the gate builds it before this step).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The folder of this package.
fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The repository root.
fn root() -> PathBuf {
    package().join("../..")
}

/// The lines of the table `[name]` of a TOML text, without blank lines.
fn table<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let head = format!("[{name}]");
    text.lines()
        .skip_while(|l| *l != head)
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect()
}

/// Copies the built module to `<target>/tmp/pyo3-stage/_native_pyo3.abi3.so`; returns the folder.
fn stage() -> PathBuf {
    static STAGE: OnceLock<PathBuf> = OnceLock::new();
    STAGE.get_or_init(copy_module).clone()
}

/// Makes the copy of `stage` (once per test process: the tests run in parallel).
fn copy_module() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    let built = exe
        .ancestors()
        .map(|d| d.join("lib_native_pyo3.so"))
        .find(|f| f.is_file())
        .expect("the module lib_native_pyo3.so is built in a folder above the test");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pyo3-stage");
    fs::create_dir_all(&dir).expect("stage folder");
    fs::copy(&built, dir.join("_native_pyo3.abi3.so")).expect("copy of the module");
    dir
}

/// The C library for the ctypes layer.
fn capi() -> PathBuf {
    let lib = std::env::var_os("RICEMATH_CUBIC_EOS_LIB").map_or_else(
        || root().join("target/release/libricemath_cubic_eos_capi.so"),
        PathBuf::from,
    );
    assert!(
        lib.is_file(),
        "the C library {} is not built (cargo build --release -p ricemath-cubic-eos-capi)",
        lib.display()
    );
    lib
}

/// The start of each Python check: import the package and add the staged module to it.
const PRELUDE: &str = r"
import sys
sys.path.insert(0, sys.argv[1])
import pyrmathcubiceos
pyrmathcubiceos.__path__.append(sys.argv[2])
import pyrmathcubiceos._native_pyo3 as nat
from pyrmathcubiceos import _errors as ref
from pyrmathcubiceos._native import ErrorDetail
";

/// Runs `PRELUDE` and `body` under `python3 -I`; panics with the output when it fails.
fn python(body: &str) -> String {
    let out = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg(format!("{PRELUDE}{body}"))
        .arg(root().join("python"))
        .arg(stage())
        .env("RICEMATH_CUBIC_EOS_LIB", capi())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .expect("python3 runs");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "python3 failed\nstdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

#[test]
fn pyo3_package_is_outside_the_root_workspace() {
    let out = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--format-version",
            "1",
            "--no-deps",
        ])
        .current_dir(root())
        .output()
        .expect("cargo metadata runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta = String::from_utf8_lossy(&out.stdout);
    assert!(
        !meta.contains("pyrmathcubiceos-pyo3"),
        "python/pyo3 is a root workspace member"
    );
    assert!(meta.contains("ricemath-cubic-eos-capi"));

    let text = fs::read_to_string(root().join("Cargo.toml")).expect("root Cargo.toml");
    assert_eq!(
        table(&text, "workspace"),
        [
            "members = [\"capi\", \"wasm\"]",
            "exclude = [\"python/pyo3\"]"
        ]
    );
    assert_eq!(text.matches("python/pyo3").count(), 1);
}

#[test]
fn pyo3_package_builds_clean() {
    let ours = fs::read_to_string(package().join("Cargo.toml")).expect("package Cargo.toml");
    let theirs = fs::read_to_string(root().join("Cargo.toml")).expect("root Cargo.toml");
    for kind in ["rust", "clippy"] {
        let copied = table(&ours, &format!("workspace.lints.{kind}"));
        assert_ne!(copied.len(), 0);
        assert_eq!(copied, table(&theirs, &format!("workspace.lints.{kind}")));
    }
    let pins: Vec<&str> = ours.lines().filter(|l| l.starts_with("pyo3 ")).collect();
    assert_eq!(pins.len(), 1);
    let pin = pins[0];
    assert!(pin.contains("version = \"=0.30.1\""), "{pin}");
    assert!(
        pin.contains("\"extension-module\"") && !pin.contains("abi3"),
        "{pin}"
    );
    assert!(ours.contains("abi3 = [\"pyo3/abi3-py311\"]"));
    assert!(ours.contains("default = [\"abi3\"]"));
    assert!(ours.contains("free-threaded = []"));
    assert!(!ours.contains("numpy"));
    assert_eq!(
        table(&ours, "lib"),
        ["name = \"_native_pyo3\"", "crate-type = [\"cdylib\"]"]
    );

    let lock = fs::read_to_string(package().join("Cargo.lock")).expect("package Cargo.lock");
    let versions: Vec<&str> = lock
        .split("[[package]]")
        .filter(|p| p.contains("\nname = \"pyo3\"\n"))
        .collect();
    assert_eq!(versions.len(), 1);
    assert!(versions[0].contains("\nversion = \"0.30.1\"\n"));

    let source = fs::read_to_string(package().join("src/lib.rs")).expect("lib.rs");
    assert!(
        !source.contains("unsafe"),
        "the pyo3 module has unsafe code"
    );
}

#[test]
fn pyo3_module_imports() {
    let out = python("print(nat.__name__, nat.CubicEosError.__module__)\n");
    assert_eq!(
        out.trim(),
        "pyrmathcubiceos._native_pyo3 pyrmathcubiceos._native_pyo3"
    );
}

#[test]
fn error_classes_match_the_ctypes_layer() {
    let out = python(
        r#"
names = [n for n, v in vars(ref).items() if isinstance(v, type) and issubclass(v, Exception)]
assert len(names) == 7, names
for n in names:
    a, b = getattr(ref, n), getattr(nat, n)
    assert a.__name__ == b.__name__ == n
    assert [c.__name__ for c in a.__bases__] == [c.__name__ for c in b.__bases__], n
    assert a.__doc__ == b.__doc__, n
    assert a.kind == b.kind == 0, n
    assert [c.__name__ for c in a.__mro__] == [c.__name__ for c in b.__mro__], n
assert {k: c.__name__ for k, c in ref._CLASSES.items()} == {
    k: c.__name__ for k, c in nat._CLASSES.items()
}
assert ref.KIND_NAMES == nat.KIND_NAMES
for k, c in nat._CLASSES.items():
    d = ErrorDetail(field=b"tc", reason=b"r")
    try:
        ref.check(k, d)
    except ref.CubicEosError as e:
        a = e
    b = nat._error_for_status(k, "tc", "r")
    assert sorted(vars(a)) == sorted(vars(b)), (sorted(vars(a)), sorted(vars(b)))
    assert a.kind == b.kind == k
print(len(names))
"#,
    );
    assert_eq!(out.trim(), "7");
}

#[test]
fn each_status_maps_to_the_same_class() {
    let out = python(
        r#"
def same(a, b):
    assert type(a).__name__ == type(b).__name__, (a, b)
    assert str(a) == str(b) and a.args == b.args, (str(a), str(b))
    assert vars(a) == vars(b), (vars(a), vars(b))

count = 0
for status in [1, 2, 3, 4, 5, 6, 1 + 256 * 3, 2 + 256, 7, 99, 255, 256 + 77]:
    d = ErrorDetail(field=b"comp", reason=b"must be finite")
    try:
        ref.check(status, d)
    except ref.CubicEosError as e:
        a = e
    b = nat._error_for_status(status, "comp", "must be finite")
    same(a, b)
    if status & 255 not in ref._CLASSES:
        assert type(b) is nat.CubicEosError
    count += 1

for which, inputs in [
    ("invalid_input", ["t", "comp", "detail"]),
    ("invalid_input", []),
    ("invalid_input_kij", ["t", "mixture"]),
    ("no_value", ["t"]),
    ("no_convergence", ["t", "p"]),
]:
    try:
        nat._raise_core(which, inputs)
    except nat.CubicEosError as e:
        b = e
    d = ErrorDetail(field=b.name.encode(), reason=b.reason.encode())
    try:
        ref.check(b.status, d)
    except ref.CubicEosError as e:
        a = e
    same(a, b)
    count += 1

base = nat._error_for_status(5, "", "x")
assert isinstance(base, nat.CubicEosError) and isinstance(base, RuntimeError)
assert isinstance(nat._error_for_status(1, "", ""), ValueError)
assert isinstance(nat._error_for_status(3, "", ""), ArithmeticError)
print(count)
"#,
    );
    assert_eq!(out.trim(), "17");
}

#[test]
fn core_errors_have_the_c_status() {
    let out = python(
        r#"
for which, inputs, status in [
    ("invalid_input", ["t", "comp", "detail"], 1 + 256 * 2),
    ("invalid_input", [], 1),
    ("invalid_input_kij", ["t", "mixture"], 1 + 256 * 2),
    ("no_value", ["t"], 2),
    ("no_convergence", ["t"], 3),
]:
    try:
        nat._raise_core(which, inputs)
    except nat.CubicEosError as e:
        assert e.status == status, (which, e.status, status)
try:
    nat._raise_core("none", [])
except ValueError as e:
    assert not isinstance(e, nat.CubicEosError)
print("ok")
"#,
    );
    assert_eq!(out.trim(), "ok");
}
