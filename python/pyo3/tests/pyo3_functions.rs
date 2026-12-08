//! Tests of the pyo3 functions: names and signatures, results, buffers, errors and stubs.
//!
//! Each check compares the pyo3 module with the ctypes layer over the C library
//! (`RICEMATH_CUBIC_EOS_LIB`, else `target/release/libricemath_cubic_eos_capi.so`).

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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pyo3-stage-functions");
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
const PRELUDE: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
import pyrmathcubiceos
pyrmathcubiceos.__path__.append(sys.argv[2])
import pyrmathcubiceos._native_pyo3 as nat
from pyrmathcubiceos import _errors as ref
import array, ast, inspect, pathlib, struct
import pyrmathcubiceos as api
from pyrmathcubiceos._functions import FUNCTIONS, Component, Roots
DONE = [
    "omega_a", "omega_b", "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b",
    "wilson_k", "wilson_ln_k", "wilson_pressure", "translated_volume", "ln_phi_shift",
    "z_roots", "z_phase", "rachford_rice",
]
FORMS = ("", "_f32")

def bits(v):
    if isinstance(v, float):
        return struct.pack("<d", v)
    assert isinstance(v, Roots), v
    return (v.count, [struct.pack("<d", z) for z in v.z])

def outcome(f, *args):
    try:
        return ("ok", type(f(*args)).__name__, bits(f(*args)))
    except Exception as e:
        return ("err", type(e).__name__, str(e), sorted(vars(e).items()) if vars(e) else None)

def same(name, *args):
    a = outcome(getattr(api, name), *args)
    b = outcome(getattr(nat, name), *args)
    assert a == b, (name, args, a, b)
    return a
"#;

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
fn public_names_and_signatures_match() {
    let out = python(
        r#"
names = sorted(n + s for n in FUNCTIONS for s in FORMS)
have = sorted(n for n in names if hasattr(nat, n))
assert have == sorted(n + s for n in DONE for s in FORMS), have
for n in have:
    a, b = getattr(api, n), getattr(nat, n)
    assert b.__name__ == n, b.__name__
    assert inspect.signature(a) == inspect.signature(b), (n, inspect.signature(b))
    for p in inspect.signature(b).parameters.values():
        assert p.kind is p.POSITIONAL_OR_KEYWORD and p.default is p.empty, (n, p)
for n in ["CubicEosError", "InvalidInputError", "NoValueError", "NoConvergenceError"]:
    assert [c.__name__ for c in getattr(api, n).__mro__] == [
        c.__name__ for c in getattr(nat, n).__mro__
    ], n
print(len(have))
"#,
    );
    assert_eq!(out.trim(), "30");
}

#[test]
fn f64_and_f32_results_match_the_ctypes_layer() {
    let out = python(
        r#"
comp = Component(190.564, 4599200.0, 0.0115)
cases = {
    "omega_a": [(f,) for f in range(4)],
    "omega_b": [(f,) for f in range(4)],
    "m_factor": [(f, 0.2) for f in range(4)],
    "alpha": [(f, 0.2, 0.8) for f in range(4)],
    "pure_a": [(f, comp, 150.0) for f in range(4)],
    "pure_da_dt": [(f, comp, 150.0) for f in range(4)],
    "pure_b": [(f, comp) for f in range(4)],
    "wilson_k": [(comp, 150.0, 1.0e6), (comp, 300, 101325)],
    "wilson_ln_k": [(comp, 150.0, 1.0e6)],
    "wilson_pressure": [(comp, 150.0)],
    "translated_volume": [([0.4, 0.6], [1.0e-6, -2.0e-6], 1.0e-4)],
    "ln_phi_shift": [(1.0e-6, 300.0, 1.0e5)],
    "z_roots": [(f, a, b) for f in range(4) for a, b in [(0.05, 0.01), (0.3, 0.05), (2.0, 0.1)]],
    "z_phase": [(f, 0.05, 0.01, ph) for f in range(4) for ph in range(3)],
    "rachford_rice": [([0.5, 0.5], [2.0, 0.5]), ([0.2, 0.3, 0.5], [3.0, 1.1, 0.2])],
}
assert sorted(cases) == sorted(DONE)
count = 0
for n, rows in cases.items():
    for s in FORMS:
        for args in rows:
            a = same(n + s, *args)
            assert a[0] == "ok", (n + s, args, a)
            count += 1
kw = nat.alpha(family=1, omega=0.2, tr=0.8)
assert bits(kw) == bits(api.alpha(1, 0.2, 0.8))
assert bits(nat.alpha_f32(1, 0.2, 0.8)) != bits(nat.alpha(1, 0.2, 0.8))
print(count > 0)
"#,
    );
    assert_eq!(out.trim(), "True");
}

#[test]
fn slice_inputs_use_the_buffer_protocol() {
    let out = python(
        r#"
z, k = [0.3, 0.7, 0.0, 0.0], [3.0, 0.4, 1.0, 1.0]
count = 0
for s, code in (("", "d"), ("_f32", "f")):
    za, ka = array.array(code, z[:2]), array.array(code, k[:2])
    ok = same("rachford_rice" + s, za, ka)
    assert ok[0] == "ok", ok
    bz = memoryview(za.tobytes()).cast(code)
    bk = memoryview(bytearray(ka.tobytes())).cast(code)
    assert same("rachford_rice" + s, bz, bk) == ok
    assert same("translated_volume" + s, za, array.array(code, [1.0e-6, 2.0e-6]), 1.0e-4)[0] == "ok"
    strided = (memoryview(array.array(code, z))[::2], memoryview(array.array(code, k))[::2])
    same("rachford_rice" + s, *strided)
    other = "f" if code == "d" else "d"
    same("rachford_rice" + s, array.array(other, z[:2]), array.array(other, k[:2]))
    same("rachford_rice" + s, array.array("i", [1, 0]), array.array("i", [3, 1]))
    same("rachford_rice" + s, b"\x01\x00", b"\x03\x01")
    bad = same("rachford_rice" + s, "ab", "cd")
    assert bad[:2] == ("err", "TypeError"), bad
    bad = same("rachford_rice" + s, 1.0, 2.0)
    assert bad[:2] == ("err", "TypeError"), bad
    count += 1
print(count)
"#,
    );
    assert_eq!(out.trim(), "2");
}

#[test]
fn errors_match_per_function() {
    let out = python(
        r#"
comp = Component(190.564, 4599200.0, 0.0115)
nan = float("nan")
rows = [
    ("omega_a", (9,)),
    ("omega_b", (-1,)),
    ("m_factor", (9, 0.2)),
    ("m_factor", (1, nan)),
    ("alpha", (1, 0.2, -1.0)),
    ("pure_a", (1, Component(-1.0, 1.0e6, 0.1), 300.0)),
    ("pure_da_dt", (1, Component(190.0, nan, 0.1), 300.0)),
    ("pure_b", (7, comp)),
    ("pure_b", (1, Component(190.0, 0.0, 0.1))),
    ("wilson_k", (comp, -1.0, 1.0e5)),
    ("wilson_ln_k", (comp, 300.0, 0.0)),
    ("wilson_pressure", (Component(1.0, nan, 0.1), 300.0)),
    ("translated_volume", ([0.5, 0.5], [1.0e-6], 1.0e-4)),
    ("translated_volume", ([], [], 1.0e-4)),
    ("ln_phi_shift", (float("inf"), 300.0, 1.0e5)),
    ("z_roots", (1, -1.0, 0.1)),
    ("z_phase", (1, 0.05, 0.01, 7)),
    ("z_phase", (5, 0.05, 0.01, 0)),
    ("rachford_rice", ([0.5, 0.5], [1.0, 1.0])),
    ("rachford_rice", ([], [])),
    ("rachford_rice", ([0.5, 0.5], [2.0])),
]
count = 0
for n, args in rows:
    for s in FORMS:
        a = same(n + s, *args)
        assert a[0] == "err", (n + s, args, a)
        count += 1
try:
    nat.omega_a(9)
except nat.InvalidInputError as e:
    assert isinstance(e, ValueError) and e.position == 0 and e.name == "family", vars(e)
print(count)
"#,
    );
    assert_eq!(out.trim(), "42");
}

#[test]
fn no_unsafe_and_no_numpy() {
    let mut count = 0;
    for entry in fs::read_dir(package().join("src")).expect("src folder") {
        let path = entry.expect("src entry").path();
        let text = fs::read_to_string(&path).expect("source file");
        assert!(!text.contains("unsafe"), "{} has unsafe", path.display());
        count += 1;
    }
    assert!(count >= 2);
    let manifest = fs::read_to_string(package().join("Cargo.toml")).expect("Cargo.toml");
    assert!(!manifest.contains("numpy"));
    let lock = fs::read_to_string(package().join("Cargo.lock")).expect("Cargo.lock");
    assert!(!lock.contains("name = \"numpy\""));
}

#[test]
fn stubs_match_the_module() {
    let out = python(
        r#"
here = pathlib.Path(api.__file__).parent
tree = ast.parse((here / "_native_pyo3.pyi").read_text())
defs = {d.name: d for d in tree.body if isinstance(d, ast.FunctionDef)}
classes = {d.name for d in tree.body if isinstance(d, ast.ClassDef) and not d.name.startswith("_")}
public = {n for n in dir(nat) if not n.startswith("__")}
funcs = {n for n in public if callable(getattr(nat, n)) and not isinstance(getattr(nat, n), type)}
types = {n for n in public if isinstance(getattr(nat, n), type)}
assert set(defs) == funcs, (set(defs) ^ funcs)
assert classes == types, (classes ^ types)
for n, d in defs.items():
    args = [a.arg for a in d.args.args]
    assert args == list(inspect.signature(getattr(nat, n)).parameters), (n, args)
    assert not d.args.defaults and not d.args.kwonlyargs, n
init = ast.parse((here / "__init__.pyi").read_text())
init_defs = {d.name: d for d in init.body if isinstance(d, ast.FunctionDef)}
for n in DONE:
    for s in FORMS:
        a = [x.arg for x in init_defs[n + s].args.args]
        assert a == [x.arg for x in defs[n + s].args.args], (n + s, a)
print(len(defs))
"#,
    );
    assert_eq!(out.trim(), "32");
}
