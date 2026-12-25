//! The pyo3 module `pyrmathcubiceos._native_pyo3`.
//!
//! The module defines the exception classes of `pyrmathcubiceos/_errors.py` with the same names,
//! bases, fields and status numbers, and maps a core [`Error`] to the class that the ctypes
//! layer raises for the same C status. The C status and the detail come from the C library
//! crate (`fault_of`), so both layers see the same numbers.

use core::ffi::c_char;

use pyo3::exceptions::{PyArithmeticError, PyException, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_cubic_eos::Error;
use ricemath_cubic_eos_capi::{RmCubiceosErrorDetail, fault_of};

mod functions;
mod keep;

/// The full name of the module.
pub const MODULE: &str = "pyrmathcubiceos._native_pyo3";

/// The name of the base class of all errors.
const BASE: &str = "CubicEosError";

/// The second base of an error class.
#[derive(Clone, Copy, Debug)]
enum Builtin {
    /// `ValueError`.
    Value,
    /// `ArithmeticError`.
    Arithmetic,
    /// `RuntimeError`.
    Runtime,
}

/// The error classes: status kind, name, second base and doc, as in `_errors.py`.
const CLASSES: [(i32, &str, Builtin, &str); 6] = [
    (
        1,
        "InvalidInputError",
        Builtin::Value,
        "An argument is not valid (kind 1).",
    ),
    (
        2,
        "NoValueError",
        Builtin::Arithmetic,
        "The inputs have no result (kind 2).",
    ),
    (
        3,
        "NoConvergenceError",
        Builtin::Arithmetic,
        "An iteration did not converge (kind 3).",
    ),
    (
        4,
        "NullPointerError",
        Builtin::Value,
        "A pointer argument was null (kind 4).",
    ),
    (
        5,
        "PanicError",
        Builtin::Runtime,
        "The library had an internal error (kind 5).",
    ),
    (
        6,
        "UnknownError",
        Builtin::Runtime,
        "The library reported an unknown error (kind 6).",
    ),
];

/// The kind names of the status kinds 1 to 9.
const KIND_NAMES: [(i32, &str); 9] = [
    (1, "invalid_input"),
    (2, "no_value"),
    (3, "no_convergence"),
    (4, "null_pointer"),
    (5, "panic"),
    (6, "unknown_error"),
    (7, "bad_std_dev"),
    (8, "bad_correlation"),
    (9, "unavailable"),
];

/// The kinds that share the class of another kind, as in `_errors.py`.
const ALIASES: [(i32, i32); 3] = [(7, 1), (8, 1), (9, 2)];

/// The bits of `set` in the error detail and the field that each bit makes valid.
const MASK: [(u32, &str); 5] = [
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
];

/// The text of a null-terminated C character array, with invalid UTF-8 replaced.
fn text(chars: &[c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Makes one class with `type(name, bases, body)`; only the base class has `kind = 0`.
fn make<'py>(
    py: Python<'py>,
    name: &str,
    bases: Bound<'py, PyTuple>,
    doc: &str,
    base: bool,
) -> PyResult<Bound<'py, PyAny>> {
    let body = PyDict::new(py);
    body.set_item("__module__", MODULE)?;
    body.set_item("__doc__", doc)?;
    if base {
        body.set_item("kind", 0)?;
    }
    py.get_type::<PyType>().call1((name, bases, body))
}

/// Makes the error classes and stores them in `m`, with the dict `_CLASSES` (kind to class).
fn add_classes(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = make(
        py,
        BASE,
        PyTuple::new(py, [py.get_type::<PyException>()])?,
        "A C call returned a status other than 0.",
        true,
    )?;
    m.add(BASE, &base)?;
    let classes = PyDict::new(py);
    for (kind, name, builtin, doc) in CLASSES {
        let second = match builtin {
            Builtin::Value => py.get_type::<PyValueError>(),
            Builtin::Arithmetic => py.get_type::<PyArithmeticError>(),
            Builtin::Runtime => py.get_type::<PyRuntimeError>(),
        };
        let class = make(
            py,
            name,
            PyTuple::new(py, [base.clone(), second.into_any()])?,
            doc,
            false,
        )?;
        m.add(name, &class)?;
        classes.set_item(kind, class)?;
    }
    for (kind, target) in ALIASES {
        classes.set_item(kind, classes.get_item(target)?)?;
    }
    m.add("_CLASSES", classes)?;
    let names = PyDict::new(py);
    for (kind, name) in KIND_NAMES {
        names.set_item(kind, name)?;
    }
    m.add("KIND_NAMES", names)
}

/// The exception instance that the ctypes layer makes for `status` and `detail`.
///
/// The class is the class of the status kind (`status & 255`), or `CubicEosError` for an
/// unknown kind. The fields and the message are those of `CubicEosError.__init__`.
///
/// # Errors
///
/// A Python error when the module cannot be imported or an attribute cannot be set.
pub fn error_for_status<'py>(
    py: Python<'py>,
    status: i32,
    detail: &RmCubiceosErrorDetail,
) -> PyResult<Bound<'py, PyAny>> {
    let m = py.import(MODULE)?;
    let kind = status & 255;
    let class = match m.getattr("_CLASSES")?.get_item(kind) {
        Ok(class) => class,
        Err(_) => m.getattr(BASE)?,
    };
    let kind_name = KIND_NAMES
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("unknown", |(_, n)| n);
    let name = text(&detail.field);
    let reason = text(&detail.reason);
    let error = class.call1((format!("{kind_name}: {name}: {reason}"),))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    let position = (status >= 256).then_some((status >> 8) - 1);
    error.setattr("position", position)?;
    for (bit, field) in MASK {
        let set = detail.set & bit != 0;
        match field {
            "expected" => error.setattr(field, set.then_some(detail.expected))?,
            "found" => error.setattr(field, set.then_some(detail.found))?,
            "index" => error.setattr(field, set.then_some(detail.index))?,
            "expected_value" => error.setattr(field, set.then_some(detail.expected_value))?,
            _ => error.setattr(field, set.then_some(detail.found_value))?,
        }
    }
    Ok(error)
}

/// Maps a core error to the Python error that the ctypes layer raises for the same C status.
///
/// `inputs` are the C parameter names of the call; they give the argument position of the
/// status, as in the C library.
#[must_use]
pub fn map_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let detail = fault_of(e, inputs).detail();
    match error_for_status(py, detail.code, &detail) {
        Ok(error) => PyErr::from_value(error),
        Err(failure) => failure,
    }
}

/// The error instance of a C status with the field and reason texts (a test hook).
#[pyfunction]
#[pyo3(name = "_error_for_status")]
fn error_for_status_py<'py>(
    py: Python<'py>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let mut detail = fault_of(&Error::NoValue { reason: "" }, &[]).detail();
    detail.code = status;
    detail.field = [0; 32];
    detail.reason = [0; 128];
    for (d, b) in detail.field.iter_mut().zip(field.bytes().take(31)) {
        *d = c_char::from_ne_bytes([b]);
    }
    for (d, b) in detail.reason.iter_mut().zip(reason.bytes().take(127)) {
        *d = c_char::from_ne_bytes([b]);
    }
    error_for_status(py, status, &detail)
}

/// The core errors of the test hook `_raise_core`, by name.
const CORE_ERRORS: [(&str, Error); 4] = [
    (
        "invalid_input",
        Error::InvalidInput {
            name: "tc",
            reason: "must be finite and greater than 0",
        },
    ),
    (
        "invalid_input_kij",
        Error::InvalidInput {
            name: "kij",
            reason: "must be finite",
        },
    ),
    (
        "no_value",
        Error::NoValue {
            reason: "the result is not a finite value of the type",
        },
    ),
    (
        "no_convergence",
        Error::NoConvergence {
            reason: "the iteration did not converge",
        },
    ),
];

/// Raises the mapped error of a named core error with C parameter names `inputs` (a test hook).
#[pyfunction]
#[pyo3(name = "_raise_core")]
fn raise_core(py: Python<'_>, which: &str, inputs: &Bound<'_, PyAny>) -> PyResult<()> {
    let inputs: Vec<String> = inputs.extract()?;
    let names: Vec<&str> = inputs.iter().map(String::as_str).collect();
    match CORE_ERRORS.iter().find(|(n, _)| *n == which) {
        Some((_, e)) => Err(map_error(py, e, &names)),
        None => Err(PyValueError::new_err(format!("no core error {which}"))),
    }
}

/// The module `pyrmathcubiceos._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_classes(m)?;
    m.add_function(wrap_pyfunction!(error_for_status_py, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core, m)?)?;
    functions::add(m)
}
