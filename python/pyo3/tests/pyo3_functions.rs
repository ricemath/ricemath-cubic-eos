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
const PRELUDE: &str = r"
import sys
sys.path.insert(0, sys.argv[1])
import pyrmcubiceos
pyrmcubiceos.__path__.append(sys.argv[2])
import pyrmcubiceos._native_pyo3 as nat
from pyrmcubiceos import _errors as ref
import array, ast, inspect, pathlib, struct
import pyrmcubiceos as api
from pyrmcubiceos._functions import FUNCTIONS, Component, Roots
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

