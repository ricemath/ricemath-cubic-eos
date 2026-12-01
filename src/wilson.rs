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
/// `t` is the temperature in K and `p` is the pressure in Pa. The factor
/// `5.373 (1 + omega)` is multiplied by `(1 - tc / t)`, then `K` is `(pc / p)` times
/// `exp(e)`.
///
/// The component is checked first (`tc` and `pc` finite and greater than 0, `omega` finite
/// and in `[-1, 3]`), then `t` and `p`, each finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`tc`, `pc`, `omega`, then `t`, then `p`) when a field of the
/// component or an argument is not valid; [`Error::NoValue`] when `K` is not finite.
///
/// # Examples
///
/// At `t = tc` the exponent is 0, so `K = pc / p` exactly.
///
/// ```
/// use ricemath_cubic_eos::Component;
/// use ricemath_cubic_eos::wilson::wilson_k;
/// let c = Component { tc: 300.0_f64, pc: 4.0e6, omega: 0.1 };
/// let k = wilson_k(&c, c.tc, 1.0e6).unwrap();
/// assert_eq!(k.to_bits(), (c.pc / 1.0e6).to_bits());
/// ```
pub fn wilson_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    let e = exponent(comp, t);
    value((comp.pc / p) * e.exp())
}

/// The natural logarithm of the Wilson K value, `ln(pc / p) + e`.
///
/// `e` is the same exponent as in [`wilson_k`]. `t` is the temperature in K and `p` is the
/// pressure in Pa. The logarithm is `ln(pc / p)`, then `e` is added.
///
/// The input rules are the same as for [`wilson_k`].
///
/// # Errors
///
/// [`Error::InvalidInput`] (`tc`, `pc`, `omega`, then `t`, then `p`) when a field of the
/// component or an argument is not valid; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// At `t = tc` the exponent is 0, so the result is `ln(pc / p)` within 16 eps.
///
/// ```
/// use ricemath_cubic_eos::Component;
/// use ricemath_cubic_eos::wilson::wilson_ln_k;
/// let c = Component { tc: 300.0_f64, pc: 4.0e6, omega: 0.1 };
/// let ln_k = wilson_ln_k(&c, c.tc, 1.0e6).unwrap();
/// let plain = (c.pc / 1.0e6).ln();
/// assert!((ln_k - plain).abs() <= 16.0 * f64::EPSILON * plain.abs());
/// ```
pub fn wilson_ln_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    let e = exponent(comp, t);
    value((comp.pc / p).ln() + e)
}

/// The pressure in Pa at which the Wilson K value is 1, `pc exp(e)`.
///
/// `e` is the same exponent as in [`wilson_k`]. `t` is the temperature in K. This is an
/// estimate of the vapor pressure: [`wilson_k`] at this pressure is 1.
///
/// The component is checked first, then `t` (finite and greater than 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] (`tc`, `pc`, `omega`, then `t`) when a field of the component or
/// the temperature is not valid; [`Error::NoValue`] when the pressure is not finite.
///
/// # Examples
///
/// At `t = tc` the exponent is 0, so the pressure is `pc` exactly.
///
/// ```
/// use ricemath_cubic_eos::Component;
/// use ricemath_cubic_eos::wilson::wilson_pressure;
/// let c = Component { tc: 300.0_f64, pc: 4.0e6, omega: 0.1 };
/// assert_eq!(wilson_pressure(&c, c.tc).unwrap().to_bits(), c.pc.to_bits());
/// ```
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
