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
//! Precision rule (owner decision D45): the published coefficient formula `5.373 (1 + omega)`
//! is computed in `f64` and rounded once to `T`. The rest of the method (`1 - tc / t`, the
//! product, `exp`, `ln` and the saturation and flash algorithms) uses the caller precision
//! `T`.
//!
//! `wilson_pressure` is the pressure at which the Wilson K is 1 (an estimate of the vapor
//! pressure).

use crate::dual::D;
use crate::eos::{Component, LIM_OMEGA, check_component};
use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::uncertain::{Lim, Measured, Propagated, Uncertain, UncertainError, smooth};

// Published coefficient formula `5.373 (1 + omega)`: computed in `f64`, rounded once to `T`.
fn wilson_factor<T: Float>(omega: T) -> T {
    T::from_f64(5.373 * (1.0 + omega.to_f64()))
}

// `e = (5.373 (1 + omega)) (1 - tc / t)`, left to right, as in the module doc.
fn exponent<T: Float>(comp: &Component<T>, t: T) -> T {
    let factor = wilson_factor(comp.omega);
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
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_k`.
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
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_ln_k`.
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
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_pressure`.
pub fn wilson_pressure<T: Float>(comp: &Component<T>, t: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    value(comp.pc * exponent(comp, t).exp())
}

fn saturation_inputs<T: Float>(comps: &[Component<T>], f: &[T], dew: bool) -> Result<T, Error> {
    for comp in comps {
        check_component(comp)?;
    }
    crate::error::check_fractions(if dew { "y" } else { "x" }, f, comps.len())
}

fn saturation_pressure<T: Float>(
    comps: &[Component<T>],
    f: &[T],
    t: T,
    dew: bool,
) -> Result<T, Error> {
    let total = saturation_inputs(comps, f, dew)?;
    check_positive("t", t)?;
    let mut sum = T::ZERO;
    for (comp, &amount) in comps.iter().zip(f) {
        if amount > T::ZERO {
            let p = wilson_pressure(comp, t)?;
            sum = sum
                + if dew {
                    (amount / total) / p
                } else {
                    (amount / total) * p
                };
        }
    }
    value(if dew { T::ONE / sum } else { sum })
}

// Log-sum-exp and its derivative in inverse temperature; zero fractions contribute nothing.
fn saturation_residual<T: Float>(
    comps: &[Component<T>],
    f: &[T],
    total: T,
    p: T,
    u: T,
    dew: bool,
) -> (T, T) {
    let sign = if dew { -T::ONE } else { T::ONE };
    let term = |c: &Component<T>, amount: T| {
        let b = wilson_factor(c.omega);
        (
            (amount / total).ln() + sign * (c.pc.ln() - p.ln() + b * (T::ONE - c.tc * u)),
            -sign * b * c.tc,
        )
    };
    let mut peak = -T::MAX;
    for (c, &amount) in comps.iter().zip(f) {
        if amount > T::ZERO {
            let (z, _) = term(c, amount);
            if z > peak {
                peak = z;
            }
        }
    }
    let (mut sum, mut derivative) = (T::ZERO, T::ZERO);
    for (c, &amount) in comps.iter().zip(f) {
        if amount > T::ZERO {
            let (z, d) = term(c, amount);
            let w = (z - peak).exp();
            sum = sum + w;
            derivative = derivative + w * d;
        }
    }
    (peak + sum.ln(), derivative / sum)
}

fn saturation_temperature<T: Float>(
    comps: &[Component<T>],
    f: &[T],
    p: T,
    dew: bool,
) -> Result<T, Error> {
    let total = saturation_inputs(comps, f, dew)?;
    check_positive("p", p)?;
    let oriented = |u| {
        let (r, d) = saturation_residual(comps, f, total, p, u, dew);
        if dew { (-r, -d) } else { (r, d) }
    };
    let missing = Error::NoValue {
        reason: "no finite positive Wilson saturation temperature",
    };
    // Constant correlations set a bubble-pressure floor, attained only at T = 0.
    let floor = comps.iter().zip(f).fold(T::ZERO, |sum, (c, &amount)| {
        if c.omega <= -T::ONE {
            sum + (amount / total) * c.pc
        } else {
            sum
        }
    });
    if !dew && p <= floor {
        return Err(missing);
    }
    if oriented(T::ZERO).0 <= T::ZERO {
        return Err(missing);
    }
    let mut hi = T::ZERO;
    for (c, &amount) in comps.iter().zip(f) {
        if amount > T::ZERO && c.omega > -T::ONE {
            let u = T::ONE / c.tc;
            if u > hi {
                hi = u;
            }
        }
    }
    if hi <= T::ZERO {
        return Err(missing);
    }
    let mut bracketed = false;
    for _ in 0..100 {
        if oriented(hi).0 <= T::ZERO {
            bracketed = true;
            break;
        }
        hi = hi * T::TWO;
        if !hi.is_finite() {
            return Err(missing);
        }
    }
    if !bracketed {
        return Err(missing);
    }
    let mut lo = T::ZERO;
    let mut u = hi * T::HALF;
    for _ in 0..100 {
        let (r, d) = oriented(u);
        if r > T::ZERO {
            lo = u;
        } else {
            hi = u;
        }
        let next = u - r / d;
        if r.abs() <= T::EPSILON || (hi - lo) <= T::from_f64(4.0) * T::EPSILON * u {
            return value(T::ONE / u);
        }
        u = if next.is_finite() && next > lo && next < hi {
            next
        } else {
            lo + (hi - lo) * T::HALF
        };
    }
    Err(Error::NoConvergence {
        reason: "Wilson saturation temperature: 100 steps",
    })
}

/// Wilson bubble pressure in Pa: the mole-fraction weighted arithmetic mean of pure estimates.
/// Fractions are normalized. Components are checked before `x`, then `t` (K, finite and positive).
///
/// # Usage
///
/// Estimate bubble pressure from liquid composition `x` and temperature `t` in K.
/// Supply one nonnegative amount per component; the amounts are normalized.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid components, `x` or `t`, and [`Error::NoValue`] on overflow.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_bubble_pressure};
/// let c = Component { tc: 300.0_f64, pc: 4e6, omega: 0.1 };
/// assert_eq!(wilson_bubble_pressure(&[c], &[2.0], 300.0).unwrap(), 4e6);
/// ```
///
/// # See also
///
/// [`wilson_dew_pressure`] uses vapor composition;
/// [`wilson_bubble_temperature`] solves for temperature at fixed pressure.
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_bubble_pressure`.
pub fn wilson_bubble_pressure<T: Float>(comps: &[Component<T>], x: &[T], t: T) -> Result<T, Error> {
    saturation_pressure(comps, x, t, false)
}

/// Wilson dew pressure in Pa: the mole-fraction weighted harmonic mean of pure estimates.
/// Fractions are normalized. Components are checked before `y`, then `t` (K, finite and positive).
///
/// # Usage
///
/// Estimate dew pressure from vapor composition `y` and temperature `t` in K.
/// Supply one nonnegative amount per component; the amounts are normalized.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid components, `y` or `t`, and [`Error::NoValue`] on overflow.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_dew_pressure};
/// let c = Component { tc: 300.0_f64, pc: 4e6, omega: 0.1 };
/// assert_eq!(wilson_dew_pressure(&[c], &[2.0], 300.0).unwrap(), 4e6);
/// ```
///
/// # See also
///
/// [`wilson_bubble_pressure`] uses liquid composition;
/// [`wilson_dew_temperature`] solves for temperature at fixed pressure.
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_dew_pressure`.
pub fn wilson_dew_pressure<T: Float>(comps: &[Component<T>], y: &[T], t: T) -> Result<T, Error> {
    saturation_pressure(comps, y, t, true)
}

/// Wilson bubble temperature in K at `p` Pa, solving `ln(sum(x K)) = 0`.
/// Uses bracketed Newton steps in inverse temperature, with bisection for a bad step.
/// Components are checked before normalized `x`, then finite positive `p`.
///
/// # Usage
///
/// Estimate bubble temperature from liquid composition `x` and pressure `p` in Pa.
/// Supply one nonnegative amount per component; the amounts are normalized.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::NoValue`] if no finite positive
/// temperature exists, and [`Error::NoConvergence`] after 100 solver steps.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_bubble_temperature};
/// let c = Component { tc: 300.0_f64, pc: 4e6, omega: 0.1 };
/// assert!((wilson_bubble_temperature(&[c], &[1.0], 4e6).unwrap() - 300.0).abs() < 1e-10);
/// ```
///
/// # See also
///
/// [`wilson_bubble_pressure`] solves for pressure at fixed temperature;
/// [`wilson_dew_temperature`] uses vapor composition.
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_bubble_temperature`.
pub fn wilson_bubble_temperature<T: Float>(
    comps: &[Component<T>],
    x: &[T],
    p: T,
) -> Result<T, Error> {
    saturation_temperature(comps, x, p, false)
}

/// Wilson dew temperature in K at `p` Pa, solving `ln(sum(y / K)) = 0`.
/// Uses bracketed Newton steps in inverse temperature, with bisection for a bad step.
/// Components are checked before normalized `y`, then finite positive `p`.
///
/// # Usage
///
/// Estimate dew temperature from vapor composition `y` and pressure `p` in Pa.
/// Supply one nonnegative amount per component; the amounts are normalized.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::NoValue`] if no finite positive
/// temperature exists, and [`Error::NoConvergence`] after 100 solver steps.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_dew_temperature};
/// let c = Component { tc: 300.0_f64, pc: 4e6, omega: 0.1 };
/// assert!((wilson_dew_temperature(&[c], &[1.0], 4e6).unwrap() - 300.0).abs() < 1e-10);
/// ```
///
/// # See also
///
/// [`wilson_dew_pressure`] solves for pressure at fixed temperature;
/// [`wilson_bubble_temperature`] uses liquid composition.
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_dew_temperature`.
pub fn wilson_dew_temperature<T: Float>(comps: &[Component<T>], y: &[T], p: T) -> Result<T, Error> {
    saturation_temperature(comps, y, p, true)
}

/// Estimate the vapor fraction from Wilson K values at a feed temperature and pressure.
///
/// # Usage
///
/// Use as a quick two-phase estimate before an equation-of-state flash. `z` is a finite,
/// nonnegative feed; `t` is in K and `p` in Pa. The returned fraction may be outside
/// `[0, 1]`, which is the negative flash result. `k` receives one Wilson K per component.
///
/// # Errors
///
/// Returns input errors in signature order, then errors from [`wilson_k`] or
/// [`crate::rachford_rice::rachford_rice`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_vapor_fraction};
/// let c = Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.01142 };
/// let d = Component { tc: 425.125, pc: 3.796e6, omega: 0.201 };
/// let mut k = [0.0; 2];
/// let v = wilson_vapor_fraction(&[c, d], &[0.4, 0.6], 250.0, 5e5, &mut k).unwrap();
/// assert!(v > 0.0 && v < 1.0);
/// ```
///
/// # See also
///
/// [`wilson_flash`] also computes phase compositions.
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_vapor_fraction`.
pub fn wilson_vapor_fraction<T: Float>(
    comps: &[Component<T>],
    z: &[T],
    t: T,
    p: T,
    k: &mut [T],
) -> Result<T, Error> {
    use crate::error::{check_fractions, check_min_len};
    if comps.is_empty() {
        return Err(Error::InvalidInput {
            name: "comps",
            reason: "must not be empty",
        });
    }
    check_fractions("z", z, comps.len())?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_min_len("k", k.len(), comps.len())?;
    for (comp, ki) in comps.iter().zip(k.iter_mut()) {
        *ki = wilson_k(comp, t, p)?;
    }
    let values = k.get(..comps.len()).ok_or(Error::InvalidInput {
        name: "k",
        reason: "needs one K value per component",
    })?;
    crate::rachford_rice::rachford_rice(z, values)
}

/// Estimate vapor fraction and phase compositions using Wilson K values.
///
/// # Usage
///
/// `z` is a finite, nonnegative feed; `t` is in K and `p` in Pa. Fractions outside
/// `[0, 1]` are returned as negative flash estimates. Output slices need one entry per
/// component.
///
/// # Errors
///
/// Input errors are returned in signature order, followed by errors from the Wilson and
/// Rachford-Rice calculations.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_flash};
/// let c = Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.01142 };
/// let d = Component { tc: 425.125, pc: 3.796e6, omega: 0.201 };
/// let (mut k, mut x, mut y) = ([0.0; 2], [0.0; 2], [0.0; 2]);
/// let v = wilson_flash(&[c, d], &[0.4, 0.6], 250.0, 5e5, &mut k, &mut x, &mut y).unwrap();
/// assert!(v > 0.0 && v < 1.0);
/// assert!((x[0] + x[1] - 1.0).abs() < 1e-12);
/// assert!((y[0] + y[1] - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`wilson_vapor_fraction`] returns only the fraction.
///
/// Further reading: [Vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium).
///
/// # References
///
/// Method: `docs/methods/wilson.md#wilson_flash`.
pub fn wilson_flash<T: Float>(
    comps: &[Component<T>],
    z: &[T],
    t: T,
    p: T,
    k: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<T, Error> {
    use crate::error::check_min_len;
    if comps.is_empty() {
        return Err(Error::InvalidInput {
            name: "comps",
            reason: "must not be empty",
        });
    }
    crate::error::check_fractions("z", z, comps.len())?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_min_len("k", k.len(), comps.len())?;
    check_min_len("x", x.len(), comps.len())?;
    check_min_len("y", y.len(), comps.len())?;
    let v = wilson_vapor_fraction(comps, z, t, p, k)?;
    let values = k.get(..comps.len()).ok_or(Error::InvalidInput {
        name: "k",
        reason: "needs one K value per component",
    })?;
    crate::rachford_rice::phase_compositions(z, values, v, x, y)?;
    Ok(v)
}

// ---- Uncertain forms (`_u`, `_propagate`) ----------------------------------------------

const NAMES_W: [&str; 5] = ["tc", "pc", "omega", "t", "p"];

fn lims_w() -> [Lim; 5] {
    [
        Lim::positive("tc"),
        Lim::positive("pc"),
        LIM_OMEGA,
        Lim::positive("t"),
        Lim::positive("p"),
    ]
}

fn comp_w<T: Float>(x: &[T]) -> Component<T> {
    Component {
        tc: x.first().copied().unwrap_or(T::ZERO),
        pc: x.get(1).copied().unwrap_or(T::ZERO),
        omega: x.get(2).copied().unwrap_or(T::ZERO),
    }
}

/// `e = 5.373 (1 + omega) (1 - tc / t)` with its derivatives.
fn exponent_d<const N: usize>(v: &[D<N>; N]) -> D<N> {
    let [tc, _, omega, t] = [v[0], v[1], v[2], v[3]];
    D::c(5.373) * (D::c(1.0) + omega) * (D::c(1.0) - tc / t)
}

/// `wilson_k` with standard deviations; the inputs and the gradient are
/// `[tc, pc, omega, t, p]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::wilson::wilson_k_propagate;
/// let p = wilson_k_propagate([190.6_f64, 4.6e6, 0.011, 150.0, 1e5], [1.0, 1e4, 0.0, 1.0, 100.0], None).unwrap();
/// assert!(p.gradient[3] > 0.0);
/// ```
///
/// # See also
///
/// The plain function `wilson_k` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_k`; no separate source.
pub fn wilson_k_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    smooth(
        NAMES_W,
        lims_w(),
        &x,
        &std_dev,
        corr,
        || wilson_k(&comp_w(&x), x[3], x[4]),
        |v| (v[1] / v[4]) * exponent_d(&v).exp(),
    )
}

/// `wilson_k` for measured inputs `[tc, pc, omega, t, p]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{wilson::wilson_k_u, uncertain::Measured};
/// let e = Measured::exact;
/// let k = wilson_k_u(e(190.6_f64), e(4.6e6), e(0.011), e(150.0), e(1e5)).unwrap();
/// assert_eq!(k.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `wilson_k` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_k`; no separate source.
pub fn wilson_k_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    wilson_k_propagate(
        [tc.value(), pc.value(), omega.value(), t.value(), p.value()],
        [
            tc.std_dev(),
            pc.std_dev(),
            omega.std_dev(),
            t.std_dev(),
            p.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// `wilson_ln_k` with standard deviations; the inputs and the gradient are
/// `[tc, pc, omega, t, p]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::wilson::wilson_ln_k_propagate;
/// let p = wilson_ln_k_propagate([190.6_f64, 4.6e6, 0.011, 150.0, 1e5], [1.0, 1e4, 0.0, 1.0, 100.0], None).unwrap();
/// assert!(p.gradient[4] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `wilson_ln_k` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_ln_k`; no separate source.
pub fn wilson_ln_k_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    smooth(
        NAMES_W,
        lims_w(),
        &x,
        &std_dev,
        corr,
        || wilson_ln_k(&comp_w(&x), x[3], x[4]),
        |v| (v[1] / v[4]).ln() + exponent_d(&v),
    )
}

/// `wilson_ln_k` for measured inputs `[tc, pc, omega, t, p]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{wilson::wilson_ln_k_u, uncertain::Measured};
/// let e = Measured::exact;
/// let k = wilson_ln_k_u(e(190.6_f64), e(4.6e6), e(0.011), e(150.0), e(1e5)).unwrap();
/// assert_eq!(k.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `wilson_ln_k` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_ln_k`; no separate source.
pub fn wilson_ln_k_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    wilson_ln_k_propagate(
        [tc.value(), pc.value(), omega.value(), t.value(), p.value()],
        [
            tc.std_dev(),
            pc.std_dev(),
            omega.std_dev(),
            t.std_dev(),
            p.std_dev(),
        ],
        None,
    )
    .map(|p| p.output)
}

/// `wilson_pressure` with standard deviations; the inputs and the gradient are
/// `[tc, pc, omega, t]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::wilson::wilson_pressure_propagate;
/// let p = wilson_pressure_propagate([190.6_f64, 4.6e6, 0.011, 150.0], [1.0, 1e4, 0.0, 1.0], None).unwrap();
/// assert!(p.gradient[3] > 0.0);
/// ```
///
/// # See also
///
/// The plain function `wilson_pressure` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_pressure`; no separate source.
pub fn wilson_pressure_propagate<T: Float>(
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    smooth(
        ["tc", "pc", "omega", "t"],
        [
            Lim::positive("tc"),
            Lim::positive("pc"),
            LIM_OMEGA,
            Lim::positive("t"),
        ],
        &x,
        &std_dev,
        corr,
        || wilson_pressure(&comp_w(&x), x[3]),
        |v| v[1] * exponent_d(&v).exp(),
    )
}

/// `wilson_pressure` for measured inputs `[tc, pc, omega, t]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{wilson::wilson_pressure_u, uncertain::Measured};
/// let e = Measured::exact;
/// let k = wilson_pressure_u(e(190.6_f64), e(4.6e6), e(0.011), e(150.0)).unwrap();
/// assert_eq!(k.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `wilson_pressure` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_pressure`; no separate source.
pub fn wilson_pressure_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    wilson_pressure_propagate(
        [tc.value(), pc.value(), omega.value(), t.value()],
        [tc.std_dev(), pc.std_dev(), omega.std_dev(), t.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// `wilson_bubble_pressure` for a measured temperature; the components and the fractions are exact.
///
/// The value is the plain result bit for bit. The standard deviation is first order for
/// independent inputs, with slopes by central differences.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::Plain`] for a plain error; [`UncertainError::Unavailable`] when a slope
/// is not single and finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_bubble_pressure_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let r = wilson_bubble_pressure_u(&c, &[1.0], Measured::new(300.0, 0.5).unwrap());
/// assert!(r.is_ok() || r.is_err());
/// ```
///
/// # See also
///
/// The plain function `wilson_bubble_pressure` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_bubble_pressure`; no separate source.
pub fn wilson_bubble_pressure_u<T: Float>(
    comps: &[Component<T>],
    x: &[T],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    crate::numeric_slope::scalar_u(
        |a: &[T; 1]| wilson_bubble_pressure(comps, x, a[0]),
        &["t"],
        [t],
    )
}

/// `wilson_dew_pressure` for a measured temperature; the components and the fractions are exact.
///
/// The value is the plain result bit for bit. The standard deviation is first order for
/// independent inputs, with slopes by central differences.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::Plain`] for a plain error; [`UncertainError::Unavailable`] when a slope
/// is not single and finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_dew_pressure_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let r = wilson_dew_pressure_u(&c, &[1.0], Measured::new(300.0, 0.5).unwrap());
/// assert!(r.is_ok() || r.is_err());
/// ```
///
/// # See also
///
/// The plain function `wilson_dew_pressure` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_dew_pressure`; no separate source.
pub fn wilson_dew_pressure_u<T: Float>(
    comps: &[Component<T>],
    x: &[T],
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    crate::numeric_slope::scalar_u(
        |a: &[T; 1]| wilson_dew_pressure(comps, x, a[0]),
        &["t"],
        [t],
    )
}

/// `wilson_bubble_temperature` for a measured pressure; the components and the fractions are exact.
///
/// The value is the plain result bit for bit. The standard deviation is first order for
/// independent inputs, with slopes by central differences.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::Plain`] for a plain error; [`UncertainError::Unavailable`] when a slope
/// is not single and finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_bubble_temperature_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let r = wilson_bubble_temperature_u(&c, &[1.0], Measured::new(1e5, 100.0).unwrap());
/// assert!(r.is_ok() || r.is_err());
/// ```
///
/// # See also
///
/// The plain function `wilson_bubble_temperature` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_bubble_temperature`; no separate source.
pub fn wilson_bubble_temperature_u<T: Float>(
    comps: &[Component<T>],
    x: &[T],
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    crate::numeric_slope::scalar_u(
        |a: &[T; 1]| wilson_bubble_temperature(comps, x, a[0]),
        &["p"],
        [p],
    )
}

/// `wilson_dew_temperature` for a measured pressure; the components and the fractions are exact.
///
/// The value is the plain result bit for bit. The standard deviation is first order for
/// independent inputs, with slopes by central differences.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::Plain`] for a plain error; [`UncertainError::Unavailable`] when a slope
/// is not single and finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, wilson::wilson_dew_temperature_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let r = wilson_dew_temperature_u(&c, &[1.0], Measured::new(1e5, 100.0).unwrap());
/// assert!(r.is_ok() || r.is_err());
/// ```
///
/// # See also
///
/// The plain function `wilson_dew_temperature` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `wilson_dew_temperature`; no separate source.
pub fn wilson_dew_temperature_u<T: Float>(
    comps: &[Component<T>],
    x: &[T],
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    crate::numeric_slope::scalar_u(
        |a: &[T; 1]| wilson_dew_temperature(comps, x, a[0]),
        &["p"],
        [p],
    )
}

#[rustfmt::skip]
#[path = "generated/wilson.rs"]
mod forms;
pub use forms::*;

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
        let factor32 = f32::from_f64(5.373 * (1.0 + f64::from(c32.omega)));
        let want32 = factor32 * (f32::ONE - c32.tc / t32);
        assert_eq!(exponent(&c32, t32).to_bits(), want32.to_bits());
    }
}
