//! The public functions of the ctypes package, grouped by source module of the core crate.
//!
//! Each function has the name and the parameter names of the ctypes function, in the f64 form
//! (no suffix) and the f32 form (`_f32`). An error is the class and message that the ctypes
//! layer raises for the C status of the same call: the C parameter names below give the
//! argument position of the status, as in the C library.

use pyo3::buffer::Element;
use pyo3::buffer::PyBuffer;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt, PyTuple};
use ricemath_cubic_eos::{
    Component, Error, Family, Phase, eos, rachford_rice as rr, roots, volume, wilson,
};
use ricemath_cubic_eos_capi::{family, phase};

use crate::map_error;

/// The C parameter names of the exports, by public name (the last one is the output).
const INPUTS: [(&str, &[&str]); 15] = [
    ("omega_a", &["family", "out"]),
    ("omega_b", &["family", "out"]),
    ("m_factor", &["family", "omega", "out"]),
    ("alpha", &["family", "omega", "tr", "out"]),
    ("pure_a", &["family", "comp", "t", "out"]),
    ("pure_da_dt", &["family", "comp", "t", "out"]),
    ("pure_b", &["family", "comp", "out"]),
    ("wilson_k", &["comp", "t", "p", "out"]),
    ("wilson_ln_k", &["comp", "t", "p", "out"]),
    ("wilson_pressure", &["comp", "t", "out"]),
    (
        "translated_volume",
        &["x", "x_len", "c", "c_len", "v", "out"],
    ),
    ("ln_phi_shift", &["c", "t", "p", "out"]),
    ("z_roots", &["family", "a", "b", "out"]),
    ("z_phase", &["family", "a", "b", "phase", "out"]),
    ("rachford_rice", &["z", "z_len", "k", "k_len", "out"]),
];

/// The C parameter names of the export `name`.
fn inputs(name: &str) -> &'static [&'static str] {
    INPUTS
        .iter()
        .find(|(n, _)| *n == name)
        .map_or(&[], |(_, i)| i)
}

/// The Python error of a core error of the function `name`.
fn fail(py: Python<'_>, name: &str, e: &Error) -> PyErr {
    map_error(py, e, inputs(name))
}

/// The error of an argument that the C adapter rejects before the core call.
fn invalid(py: Python<'_>, name: &str, field: &'static str, reason: &'static str) -> PyErr {
    fail(
        py,
        name,
        &Error::InvalidInput {
            name: field,
            reason,
        },
    )
}

/// The C code of an argument, as `int(value)` of the ctypes layer.
fn code(value: &Bound<'_, PyAny>) -> PyResult<i32> {
    value.py().get_type::<PyInt>().call1((value,))?.extract()
}

/// The core family of the argument `family` of the function `name`.
fn fam(py: Python<'_>, name: &str, value: &Bound<'_, PyAny>) -> PyResult<Family> {
    family(code(value)?).ok_or_else(|| invalid(py, name, "family", "the code is not 0, 1, 2 or 3"))
}

/// A real argument in the precision `T`.
fn real<'py, T: FromPyObjectOwned<'py>>(value: &Bound<'py, PyAny>) -> PyResult<T> {
    value.extract::<T>().map_err(Into::into)
}

/// A component argument: the attributes `tc`, `pc` and `omega`.
fn comp<'py, T: FromPyObjectOwned<'py>>(value: &Bound<'py, PyAny>) -> PyResult<Component<T>> {
    Ok(Component {
        tc: real(&value.getattr("tc")?)?,
        pc: real(&value.getattr("pc")?)?,
        omega: real(&value.getattr("omega")?)?,
    })
}

/// A slice argument: a buffer of the item type `T` through the buffer protocol, else each item
/// of a sequence (as the ctypes layer reads it).
fn slice<'py, T: Element + Copy + FromPyObjectOwned<'py>>(
    value: &Bound<'py, PyAny>,
) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(value) {
        return buffer.to_vec(value.py());
    }
    let count = value.len()?;
    let mut out = Vec::with_capacity(count);
    for item in value.try_iter()? {
        out.push(real(&item?)?);
    }
    Ok(out)
}

/// A Python float of a result.
fn float<T: Into<f64>>(py: Python<'_>, value: T) -> Bound<'_, PyAny> {
    PyFloat::new(py, value.into()).into_any()
}

/// A real result, or the Python error of the core error.
fn result<'py, T: Into<f64>>(
    py: Python<'py>,
    name: &str,
    value: Result<T, Error>,
) -> PyResult<Bound<'py, PyAny>> {
    value.map(|v| float(py, v)).map_err(|e| fail(py, name, &e))
}

/// Defines the f64 and the f32 form of each function; `R` is the real type in the body.
macro_rules! pair {
    ($($doc:literal $n64:ident $n32:ident $py:ident ($($a:ident),*) $body:block)*) => {
        $(
            pair!(@one $doc $n64 f64 $py ($($a),*) $body);
            pair!(@one $doc $n32 f32 $py ($($a),*) $body);
        )*
        /// Adds the functions to the module `m`.
        pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($n64, m)?)?;
                m.add_function(wrap_pyfunction!($n32, m)?)?;
            )*
            Ok(())
        }
    };
    (@one $doc:literal $n:ident $t:ident $py:ident ($($a:ident),*) $body:block) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($a),*))]
        fn $n<'py>($py: Python<'py>, $($a: &Bound<'py, PyAny>),*) -> PyResult<Bound<'py, PyAny>> {
            type R = $t;
            $body
        }
    };
}

pair! {
    // Source module `eos`: pure-component parameters.
    "`omega_a` of a family." omega_a omega_a_f32 py (family) {
        let f = fam(py, "omega_a", family)?;
        Ok(float(py, py.detach(|| eos::omega_a::<R>(f))))
    }
    "`omega_b` of a family." omega_b omega_b_f32 py (family) {
        let f = fam(py, "omega_b", family)?;
        Ok(float(py, py.detach(|| eos::omega_b::<R>(f))))
    }
    "The `m` factor of a family." m_factor m_factor_f32 py (family, omega) {
        let (f, w) = (fam(py, "m_factor", family)?, real::<R>(omega)?);
        result(py, "m_factor", py.detach(|| eos::m_factor(f, w)))
    }
    "`alpha` of a family." alpha alpha_f32 py (family, omega, tr) {
        let (f, w, r) = (fam(py, "alpha", family)?, real::<R>(omega)?, real::<R>(tr)?);
        result(py, "alpha", py.detach(|| eos::alpha(f, w, r)))
    }
    "The energy parameter `a(T)` of a component." pure_a pure_a_f32 py (family, comp, t) {
        let f = fam(py, "pure_a", family)?;
        let (c, t) = (self::comp::<R>(comp)?, real::<R>(t)?);
        result(py, "pure_a", py.detach(|| eos::pure_a(f, &c, t)))
    }
    "`da/dT` of a component." pure_da_dt pure_da_dt_f32 py (family, comp, t) {
        let f = fam(py, "pure_da_dt", family)?;
        let (c, t) = (self::comp::<R>(comp)?, real::<R>(t)?);
        result(py, "pure_da_dt", py.detach(|| eos::pure_da_dt(f, &c, t)))
    }
    "The co-volume `b` of a component." pure_b pure_b_f32 py (family, comp) {
        let f = fam(py, "pure_b", family)?;
        let c = self::comp::<R>(comp)?;
        result(py, "pure_b", py.detach(|| eos::pure_b(f, &c)))
    }
    // Source module `wilson`: Wilson K values of one component.
    "The Wilson K value." wilson_k wilson_k_f32 py (comp, t, p) {
        let (c, t, p) = (self::comp::<R>(comp)?, real::<R>(t)?, real::<R>(p)?);
        result(py, "wilson_k", py.detach(|| wilson::wilson_k(&c, t, p)))
    }
    "The logarithm of the Wilson K value." wilson_ln_k wilson_ln_k_f32 py (comp, t, p) {
        let (c, t, p) = (self::comp::<R>(comp)?, real::<R>(t)?, real::<R>(p)?);
        result(py, "wilson_ln_k", py.detach(|| wilson::wilson_ln_k(&c, t, p)))
    }
    "The pressure at which the Wilson K value is 1." wilson_pressure wilson_pressure_f32 py (comp, t) {
        let (c, t) = (self::comp::<R>(comp)?, real::<R>(t)?);
        result(py, "wilson_pressure", py.detach(|| wilson::wilson_pressure(&c, t)))
    }
    // Source module `volume`: volume shift.
    "The translated volume." translated_volume translated_volume_f32 py (x, c, v) {
        let (x, c, v) = (slice::<R>(x)?, slice::<R>(c)?, real::<R>(v)?);
        result(py, "translated_volume", py.detach(|| volume::translated_volume(&x, &c, v)))
    }
    "The shift of the logarithm of the fugacity coefficient." ln_phi_shift ln_phi_shift_f32 py (c, t, p) {
        let (c, t, p) = (real::<R>(c)?, real::<R>(t)?, real::<R>(p)?);
        result(py, "ln_phi_shift", py.detach(|| volume::ln_phi_shift(c, t, p)))
    }
    // Source module `roots`: roots of the cubic.
    "The real roots greater than B, as `Roots`." z_roots z_roots_f32 py (family, a, b) {
        let f = fam(py, "z_roots", family)?;
        let (a, b) = (real::<R>(a)?, real::<R>(b)?);
        let r = py.detach(|| roots::z_roots(f, a, b)).map_err(|e| fail(py, "z_roots", &e))?;
        let z = PyTuple::new(py, r.z.iter().take(r.count).map(|v| float(py, *v)))?;
        py.import("pyrmathcubiceos._functions")?.getattr("Roots")?.call1((r.count, z))
    }
    "The root of the selected phase." z_phase z_phase_f32 py (family, a, b, phase) {
        let f = fam(py, "z_phase", family)?;
        let (a, b) = (real::<R>(a)?, real::<R>(b)?);
        let s: Phase = self::phase(code(phase)?)
            .ok_or_else(|| invalid(py, "z_phase", "phase", "the code is not 0, 1 or 2"))?;
        result(py, "z_phase", py.detach(|| roots::z_phase(f, a, b, s)))
    }
    // Source module `rachford_rice`: the vapor fraction.
    "The unconstrained Rachford-Rice vapor fraction." rachford_rice rachford_rice_f32 py (z, k) {
        let (z, k) = (slice::<R>(z)?, slice::<R>(k)?);
        result(py, "rachford_rice", py.detach(|| rr::rachford_rice(&z, &k)))
    }
}
