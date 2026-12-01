//! The Wilson estimate of K values, the start of the flash.
//!
//! Status: implemented. Row `WILSON-K-VALUES` writes this module and its test file
//! `tests/wilson.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `t` in K, `p` in Pa.
//!
//! ```text
//! pub fn wilson_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error>
//! pub fn wilson_ln_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error>
//! pub fn wilson_pressure<T: Float>(comp: &Component<T>, t: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/wilson.yaml` | `wilson_k`, `wilson_ln_k`, `wilson_pressure` | `wilson_k (tc, pc, omega, t, p)`, `wilson_ln_k (tc, pc, omega, t, p)`, `wilson_pressure (tc, pc, omega, t)` |
//!
//! Input rules (checked first, in the order of the signature): the component by
//! `crate::eos::check_component` (names `tc`, `pc`, `omega`); `t`, `p` finite and `> 0`.
//! A result that is not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (keep it and its order of operations: the tolerance factors of the fixture rows were
//! measured for it with a float mirror, `tools/oracle/mirror.py`). Constants are
//! `T::from_f64` of the decimal literals:
//!
//! ```text
//! e = (5.373 (1 + omega)) (1 - tc / t)
//! wilson_k = (pc / p) exp(e);  wilson_ln_k = ln(pc / p) + e;  wilson_pressure = pc exp(e)
//! ```
//!
//! `wilson_pressure` is the pressure at which the Wilson K is 1 (an estimate of the vapor
//! pressure).

use crate::eos::{Component, check_component};
use crate::error::{Error, check_positive, value};
use crate::float::Float;

// `e = (5.373 (1 + omega)) (1 - tc / t)`, left to right, as in the module doc.
fn exponent<T: Float>(comp: &Component<T>, t: T) -> T {
    let factor = T::from_f64(5.373) * (T::ONE + comp.omega);
    let reduced = T::ONE - comp.tc / t;
    factor * reduced
}

/// The Wilson K value, `(pc / p) exp(e)` with `e = 5.373 (1 + omega) (1 - tc / t)`.
///
/// # Usage
///
/// Use this dimensionless estimate to initialize vapor/liquid equilibrium K values.
/// Use [`wilson_ln_k`] for logarithmic calculations, or [`wilson_pressure`] for the
/// pressure at which K is 1. Supply finite `t` and `comp.tc` in K and `p` and `comp.pc`
/// in Pa, all greater than 0; `comp.omega` is dimensionless, finite and in `[-1, 3]`.
/// Do not supply Celsius or bar. Model validity ranges are not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `tc`, `pc`, `t` or `p` is nonfinite or not greater than 0,
/// or if `omega` is nonfinite or outside `[-1, 3]`. Checks run in the order `tc`, `pc`,
/// `omega`, `t`, `p`. [`Error::NoValue`] if the computed K is not finite, including
/// overflow in the pressure ratio or exponential.
///
/// # Examples
///
/// At `t = tc` the exponent is 0, so `K = pc / p` exactly.
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson_k};
/// let c = Component { tc: 300.0_f64, pc: 4.0e6, omega: 0.1 };
/// let k = wilson_k(&c, c.tc, 1.0e6).unwrap();
/// assert_eq!(k.to_bits(), (c.pc / 1.0e6).to_bits());
/// ```
///
/// # See also
///
/// - [`wilson_ln_k`] returns the natural logarithm without exponentiating.
/// - [`wilson_pressure`] estimates the pressure at which K is 1.
pub fn wilson_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    let e = exponent(comp, t);
    value((comp.pc / p) * e.exp())
}

/// The natural logarithm of the Wilson K value, `ln(pc / p) + e`.
///
/// # Usage
///
/// Use this dimensionless log estimate for calculations in ln K, without exponentiating
/// the Wilson exponent. Use [`wilson_k`] when the K value itself is needed.
/// Supply finite `t` and `comp.tc` in K and `p` and `comp.pc` in Pa, all greater than 0;
/// `comp.omega` is dimensionless, finite and in `[-1, 3]`.
/// Do not supply Celsius or bar. The ratio `pc / p` can still overflow or underflow.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `tc`, `pc`, `t` or `p` is nonfinite or not greater than 0,
/// or if `omega` is nonfinite or outside `[-1, 3]`. Checks run in the order `tc`, `pc`,
/// `omega`, `t`, `p`. [`Error::NoValue`] if the result is not finite, including when
/// `pc / p` overflows or underflows to 0, or the exponent is not finite.
///
/// # Examples
///
/// At the critical temperature and pressure, K is 1 and its logarithm is exactly 0.
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson_ln_k};
/// let c = Component { tc: 300.0_f64, pc: 4.0e6, omega: 0.1 };
/// assert_eq!(wilson_ln_k(&c, c.tc, c.pc).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// - [`wilson_k`] returns K rather than its natural logarithm.
/// - [`wilson_pressure`] estimates the pressure at which ln K is 0.
pub fn wilson_ln_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    let e = exponent(comp, t);
    value((comp.pc / p).ln() + e)
}

/// The pressure in Pa at which the Wilson K value is 1, `pc exp(e)`.
///
/// # Usage
///
/// Use this vapor-pressure estimate to find the pressure at which Wilson K is 1.
/// Use [`wilson_k`] or [`wilson_ln_k`] for an estimate at a supplied pressure.
/// Supply finite `t` and `comp.tc` in K and `comp.pc` in Pa, all greater than 0;
/// `comp.omega` is dimensionless, finite and in `[-1, 3]`.
/// Do not supply Celsius or interpret the output as bar. Model validity ranges are
/// not checked; exponential underflow can return 0 Pa without an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `tc`, `pc` or `t` is nonfinite or not greater than 0,
/// or if `omega` is nonfinite or outside `[-1, 3]`. Checks run in the order `tc`, `pc`,
/// `omega`, `t`. [`Error::NoValue`] if the pressure is not finite, including overflow
/// in the exponential or its product with `pc`.
///
/// # Examples
///
/// At `t = tc` the exponent is 0, so the pressure is `pc` exactly.
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson_pressure};
/// let c = Component { tc: 300.0_f64, pc: 4.0e6, omega: 0.1 };
/// assert_eq!(wilson_pressure(&c, c.tc).unwrap().to_bits(), c.pc.to_bits());
/// ```
///
/// # See also
///
/// - [`wilson_k`] estimates K at a supplied pressure.
/// - [`wilson_ln_k`] estimates ln K at a supplied pressure.
pub fn wilson_pressure<T: Float>(comp: &Component<T>, t: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    value(comp.pc * exponent(comp, t).exp())
}

#[cfg(test)]
mod tests {
    use super::exponent;
    use crate::eos::Component;
    use crate::float::Float;

    #[test]
    fn exponent_is_zero_at_the_critical_temperature() {
        let c = Component {
            tc: 200.0_f64,
            pc: 3.0e6,
            omega: 0.25,
        };
        assert_eq!(exponent(&c, c.tc).to_bits(), 0);
        let c32 = Component {
            tc: 200.0_f32,
            pc: 3.0e6,
            omega: 0.25,
        };
        assert_eq!(exponent(&c32, c32.tc).to_bits(), 0);
    }

    #[test]
    fn exponent_uses_the_stated_product() {
        let c = Component {
            tc: 200.0_f64,
            pc: 3.0e6,
            omega: 0.25,
        };
        let t = 250.0_f64;
        let want = f64::from_f64(5.373) * (f64::ONE + c.omega) * (f64::ONE - c.tc / t);
        assert_eq!(exponent(&c, t).to_bits(), want.to_bits());
        let c32 = Component {
            tc: 200.0_f32,
            pc: 3.0e6,
            omega: 0.25,
        };
        let t32 = 250.0_f32;
        let want32 = f32::from_f64(5.373) * (f32::ONE + c32.omega) * (f32::ONE - c32.tc / t32);
        assert_eq!(exponent(&c32, t32).to_bits(), want32.to_bits());
    }
}
