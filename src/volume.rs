//! The pressure from the molar volume, and the volume translation (Peneloux form).
//!
//! Status: implemented. Row `PRESSURE-AND-VOLUME-TRANSLATION` writes this module and its test
//! file `tests/volume.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `v` molar volume in m^3/mol, `c` volume shifts
//! in m^3/mol (one per component, given by the caller: the crate has no table of them).
//!
//! ```text
//! pub fn pressure<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, v: T, work: &mut [T]) -> Result<T, Error>
//! pub fn translated_volume<T: Float>(x: &[T], c: &[T], v: T) -> Result<T, Error>
//! pub fn ln_phi_shift<T: Float>(c: T, t: T, p: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/volume.yaml` | `pressure`, `translated_volume`, `ln_phi_shift` | `pressure (family, case, t, v)`; `translated_volume (case, v)` with the case fields `x` and `c`; `ln_phi_shift (c, t, p)` |
//!
//! Input rules (checked first, in the order of the signature). `pressure`: `x` by
//! `check_fractions("x", x, n)`; `t`, `v` finite and `> 0`; `work` long enough (name
//! `work`); then `mixture_params`; then `v > b` (else `InvalidInput` `v`).
//! `translated_volume`: `x` by `check_fractions("x", x, x.len())` and not empty (name `x`);
//! `c` with `x.len()` finite entries (else `InvalidInput` `c`); `v` finite (`check_finite`,
//! name `v`). `ln_phi_shift`: `c` finite (name `c`); `t`, `p` finite and `> 0`. A result that
//! is not finite is `Error::NoValue`.
//!
//! Method (keep it and its order of operations: the tolerance factors of the fixture rows were
//! measured for it with a float mirror, `tools/oracle/mirror.py`). `R = crate::GAS_CONSTANT`
//! as `T`, `(d1, d2) = family.deltas()`:
//!
//! ```text
//! pressure:           params = mixture_params(mix, x, t, work);  a = params.a;  b = params.b
//!                     P = (R t) / (v - b) - a / ((v + d1 b) (v + d2 b))
//! translated_volume:  s = sum x (index order);  acc = sum_i (x_i / s) c_i (index order, from 0)
//!                     result = v - acc
//! ln_phi_shift:       -(c p) / (R t)      (add it to ln phi_i of the untranslated EOS)
//! ```
//!
//! The translated volume `v_t = v - sum x_i c_i` changes the volume and the fugacity
//! coefficients (`ln phi_i - c_i P / (R T)`), not the phase equilibrium.

use crate::dual::D;
use crate::eos::gas;
use crate::error::{Error, check_finite, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::mixing::{MIX_WORK, Mixture, mixture_params};
use crate::uncertain::{Lim, Measured, Propagated, Uncertain, UncertainError, smooth};

/// The pressure `P` in Pa at temperature `t` (K) and molar volume `v` (m^3/mol).
///
/// ```text
/// P = (R t) / (v - b) - a / ((v + d1 b) (v + d2 b))
/// ```
///
/// `a` and `b` are the mixture parameters at `(x, t)`; `(d1, d2)` is
/// [`crate::Family::deltas`]. The operations stay in that order.
///
/// # Usage
///
/// Use this to evaluate pressure at a known untranslated molar volume; use [`crate::z_phase`]
/// to find a phase volume from temperature and pressure via `v = Z R T / P`.
/// `x` needs `n` finite nonnegative mole fractions or amounts with a finite positive sum.
/// Supply finite `t > 0` in K, finite `v > b` in m^3/mol, and at least `3 * n` work entries;
/// component alpha factors must be positive, as required by [`mixture_params`].
/// Cancellation can reduce accuracy, including in `f32`; prefer `f64` for sensitive pressures.
/// Do not use a translated volume here or confuse total volume with molar volume.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x` when it does not have `n` finite entries `>= 0` with a finite sum
/// `> 0`; `t` or `v` when nonfinite or nonpositive; `work` when shorter than `3 * n`;
/// `t` when `1 + m (1 - sqrt(t / tc)) <= 0` for a component; `v` when `v <= b`.
/// [`Error::NoValue`] when mixture parameters or `P` are not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{pressure, mixture_params, z_phase, GAS_CONSTANT};
/// use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let mut work = [0.0; 3];
/// let r = mixture_params(&mix, &[1.0], 300.0, &mut work).unwrap().reduced(300.0, 1e5);
/// let z = z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
/// let v = z * GAS_CONSTANT * 300.0 / 1e5;
/// let p = pressure(&mix, &[1.0], 300.0, v, &mut work).unwrap();
/// assert!((p - 1e5).abs() <= 1048576.0 * f64::EPSILON * 1e5);
/// ```
///
/// # See also
///
/// [`crate::z_phase`] selects compressibility at a known pressure;
/// [`translated_volume`] applies volume shifts; [`mixture_params`] computes `a` and `b`.
///
/// Further reading: [Molar volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # References
///
/// Method: `docs/methods/volume.md#pressure`.
/// - This crate derives the method; see the method page.
pub fn pressure<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    v: T,
    work: &mut [T],
) -> Result<T, Error> {
    let n = mix.count();
    check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_positive("v", v)?;
    check_min_len("work", work.len(), MIX_WORK * n)?;
    let params = mixture_params(mix, x, t, work)?;
    let a = params.a;
    let b = params.b;
    if v <= b {
        return Err(Error::InvalidInput {
            name: "v",
            reason: "must be greater than b",
        });
    }
    let (d1, d2) = mix.family().deltas::<T>();
    value((gas::<T>() * t) / (v - b) - a / ((v + d1 * b) * (v + d2 * b)))
}

/// `pressure` for a measured temperature and molar volume; the mixture and `x` are exact.
///
/// The value is the plain result bit for bit. The standard deviation is first order for
/// independent inputs, with slopes by central differences (`t` and `v` only).
///
/// # Usage
///
/// Use this when `t` or `v` has a standard deviation; the plain call is unchanged.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::Plain`] for a plain error; [`UncertainError::Unavailable`] when a slope
/// is not single and finite (for example `v` at `b`).
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture, volume::pressure_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let t = Measured::new(300.0, 0.5).unwrap();
/// let v = Measured::exact(0.025);
/// let p = pressure_u(&mix, &[1.0], t, v, &mut [0.0; 128]).unwrap();
/// assert!(p.std_dev > 0.0);
/// ```
///
/// # See also
///
/// The plain function `pressure` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `pressure`; no separate source.
pub fn pressure_u<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: Measured<T>,
    v: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let work = core::cell::RefCell::new(work);
    crate::numeric_slope::scalar_u(
        |a: &[T; 2]| pressure(mix, x, a[0], a[1], &mut work.borrow_mut()),
        &["t", "v"],
        [t, v],
    )
}

/// The translated molar volume `v_t = v - sum_i (x_i / sum(x)) c_i`, in m^3/mol.
///
/// The sum of `x` and the sum of `(x_i / sum(x)) c_i` each run in index order from 0.
///
/// # Usage
///
/// Use this to apply caller-supplied constant Peneloux shifts to an untranslated molar volume.
/// `x` is nonempty, with finite nonnegative mole fractions or amounts and a finite positive sum.
/// `c` needs one finite shift in m^3/mol per component; `v` is finite and in m^3/mol.
/// Both signs of `c` and `v` are accepted; the result is not checked for positivity.
/// Positive shifts reduce volume. Do not apply the correction twice or feed it to [`pressure`].
/// Use [`ln_phi_shift`] for the corresponding component fugacity correction.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x` when empty or not finite entries `>= 0` with a finite sum
/// `> 0`; `c` when its length differs from `x` or an entry is nonfinite; `v` when nonfinite.
/// [`Error::NoValue`] when the translated volume is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::translated_volume;
/// let v = translated_volume(&[0.2_f64, 0.8], &[0.0, 0.0], 1.5e-4).unwrap();
/// assert_eq!(v.to_bits(), 1.5e-4_f64.to_bits());
/// ```
///
/// # See also
///
/// [`ln_phi_shift`] corrects a component's log fugacity coefficient;
/// [`pressure`] evaluates the untranslated EOS.
///
/// Further reading: [Molar volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # References
///
/// Method: `docs/methods/volume.md#translated_volume`.
/// - This crate defines the method; see the method page.
pub fn translated_volume<T: Float>(x: &[T], c: &[T], v: T) -> Result<T, Error> {
    let s = check_fractions("x", x, x.len())?;
    if c.len() != x.len() {
        return Err(Error::InvalidInput {
            name: "c",
            reason: "needs one finite volume shift for each component",
        });
    }
    for &shift in c {
        check_finite("c", shift)?;
    }
    check_finite("v", v)?;
    let mut acc = T::ZERO;
    for (&xi, &shift) in x.iter().zip(c) {
        acc = acc + (xi / s) * shift;
    }
    value(v - acc)
}

/// The Peneloux shift of `ln phi_i`: `-(c p) / (R t)`.
///
/// # Usage
///
/// Add this dimensionless correction to a component's untranslated `ln phi_i`.
/// Supply finite `c` in m^3/mol (either sign), finite `t > 0` in K, and finite `p > 0` in Pa.
/// Use [`translated_volume`] for the volume correction, or [`crate::ln_phi`] for the base coefficients.
/// Pass the component's shift, not the composition-weighted mixture shift;
/// a positive `c` gives a negative correction.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `c` when nonfinite; `t` or `p` when nonfinite or nonpositive.
/// [`Error::NoValue`] when the correction is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{ln_phi_shift, GAS_CONSTANT};
/// let shift = ln_phi_shift(3e-5_f64, 300.0, 1e5).unwrap();
/// let expected = -3e-5 * 1e5 / (GAS_CONSTANT * 300.0);
/// assert!((shift - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
/// ```
///
/// # See also
///
/// [`translated_volume`] applies the molar volume correction;
/// [`crate::ln_phi`] computes untranslated log fugacity coefficients.
///
/// Further reading: [Molar volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # References
///
/// Method: `docs/methods/volume.md#ln_phi_shift`.
/// - This crate derives the method; see the method page.
pub fn ln_phi_shift<T: Float>(c: T, t: T, p: T) -> Result<T, Error> {
    check_finite("c", c)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    value(-(c * p) / (gas::<T>() * t))
}
// ---- Uncertain forms (`_u`, `_propagate`) ----------------------------------------------

/// `ln_phi_shift` with standard deviations; the inputs and the gradient are
/// `[c, t, p]`.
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
/// use ricemath_cubic_eos::volume::ln_phi_shift_propagate;
/// let p = ln_phi_shift_propagate([1e-5_f64, 300.0, 1e5], [1e-7, 1.0, 100.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `ln_phi_shift` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `ln_phi_shift`; no separate source.
pub fn ln_phi_shift_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    smooth(
        ["c", "t", "p"],
        [Lim::free("c"), Lim::positive("t"), Lim::positive("p")],
        &x,
        &std_dev,
        corr,
        || ln_phi_shift(x[0], x[1], x[2]),
        |v| -(v[0] * v[2]) / (D::c(gas::<f64>()) * v[1]),
    )
}

/// `ln_phi_shift` for measured inputs `[c, t, p]`.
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
/// use ricemath_cubic_eos::{volume::ln_phi_shift_u, uncertain::Measured};
/// let e = Measured::exact;
/// let k = ln_phi_shift_u(e(1e-5_f64), e(300.0), e(1e5)).unwrap();
/// assert_eq!(k.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `ln_phi_shift` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `ln_phi_shift`; no separate source.
pub fn ln_phi_shift_u<T: Float>(
    c: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    ln_phi_shift_propagate(
        [c.value(), t.value(), p.value()],
        [c.std_dev(), t.std_dev(), p.std_dev()],
        None,
    )
    .map(|p| p.output)
}

#[rustfmt::skip]
#[path = "generated/volume.rs"]
mod forms;
pub use forms::*;
