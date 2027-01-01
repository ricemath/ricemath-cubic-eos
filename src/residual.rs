//! The residual (departure) enthalpy, entropy and Gibbs energy of a phase at `(T, P)`.
//!
//! Status: implemented. Row `RESIDUAL-ENTHALPY-ENTROPY-GIBBS` writes this module and its test
//! file `tests/residual.rs`, and sets `status: implemented` in the spec file named below.
//! The functions below implement the documented method.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Arguments as in `crate::fugacity::ln_phi`.
//! Results: `h_res` in J/mol, `s_res` in J/(mol K) (at constant `T` and `P`), `g_res` in
//! J/mol.
//!
//! ```text
//! pub fn residual_enthalpy<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T, z: T, work: &mut [T]) -> Result<T, Error>
//! pub fn residual_entropy<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T, z: T, work: &mut [T]) -> Result<T, Error>
//! pub fn residual_gibbs<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T, z: T, work: &mut [T]) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/residual.yaml` | `residual_enthalpy`, `residual_entropy`, `residual_gibbs` | `(family, case, t, p, z)` |
//!
//! Input rules (checked first, in the order of the signature): `x` by
//! `crate::error::check_fractions("x", x, n)`; `t`, `p`, `z` finite and `> 0`; `work` long
//! enough (`check_min_len`, name `work`). Then `crate::mixing::mixture_params` (its errors
//! pass on); then `z > B` (else `InvalidInput` `z`). A result that is not finite is
//! `Error::NoValue` (`crate::error::value`).
//!
//! Method (keep it and its order of operations: the tolerance factors of the fixture rows were
//! measured for it with a float mirror, `tools/oracle/mirror.py`). `a = params.a`,
//! `b = params.b`, `da = params.da_dt`, `R = crate::GAS_CONSTANT` as `T`:
//!
//! ```text
//! params = mixture_params(mix, x, t, work);  r = params.reduced(t, p)
//! L = r.log_term(family, z);  lzb = r.ln_z_minus_b(z);  rt = R t
//! h_res = rt (z - 1) + ((t da - a) L) / b
//! s_res = R lzb + (da L) / b
//! g_res = (rt (z - 1) - (a L) / b) - rt lzb
//! ```
//!
//! `L / b` is `ln((v + d1 b)/(v + d2 b)) / (b (d1 - d2))`, the integral of the attraction
//! term. `g_res / (R T)` is `sum x_i ln phi_i` on a root.

use crate::eos::gas;
use crate::error::{Error, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::mixing::{MIX_WORK, MixParams, Mixture, mixture_params};
use crate::uncertain::{Measured, Uncertain, UncertainError};

struct Terms<T> {
    params: MixParams<T>,
    log: T,
    ln_z_minus_b: T,
    rt: T,
}

fn terms<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
) -> Result<Terms<T>, Error> {
    check_fractions("x", x, mix.count())?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_positive("z", z)?;
    check_min_len("work", work.len(), MIX_WORK * mix.count())?;
    let params = mixture_params(mix, x, t, work)?;
    let r = params.reduced(t, p);
    if z <= r.b {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be greater than B",
        });
    }
    Ok(Terms {
        params,
        log: r.log_term(mix.family(), z),
        ln_z_minus_b: r.ln_z_minus_b(z),
        rt: gas::<T>() * t,
    })
}

/// Residual molar enthalpy in J/mol: `R T (Z - 1) + ((T da/dT - a) L) / b`.
///
/// # Usage
///
/// Use this for the enthalpy departure from an ideal gas at the same temperature and pressure.
/// For other departures use the related residual functions below; ideal-gas contributions are separate.
/// `x` needs one finite nonnegative mole fraction or amount per component with a finite positive sum.
/// Supply finite positive `t` (K), `p` (Pa), dimensionless `z > B`, and at least `3 * n` work entries.
/// The component alpha factors must remain positive, as required by [`mixture_params`].
/// Use a phase root from [`crate::z_phase`]; do not confuse `z` with molar volume.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `x` entries, length or sum; nonfinite or nonpositive
/// `t`, `p` or `z`; or short `work`, checked in signature order. Then [`mixture_params`]
/// can reject `t` for a nonpositive alpha root factor, and `z <= B` is rejected as `z`.
/// [`Error::NoValue`] reports nonfinite mixture parameters or a nonfinite departure.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{residual_enthalpy, residual_gibbs, residual_entropy};
/// use ricemath_cubic_eos::{mixture_params, z_phase};
/// use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let mut work = [0.0; 3];
/// let r = mixture_params(&mix, &[1.0], 300.0, &mut work).unwrap().reduced(300.0, 1e5);
/// let z = z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
/// let departure = residual_enthalpy(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let g = residual_gibbs(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let s = residual_entropy(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let expected = g + 300.0 * s; // h_res = g_res + T s_res
/// assert!((departure - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
/// ```
///
/// # See also
///
/// [`crate::residual_entropy`] gives the entropy departure; [`crate::residual_gibbs`] gives
/// the Gibbs departure; [`crate::z_phase`] selects the phase compressibility.
///
/// Further reading: [Departure function](https://en.wikipedia.org/wiki/Departure_function).
///
/// # References
///
/// Method: `docs/methods/residual.md#residual_enthalpy`.
/// - This crate derives the method; see the method page.
pub fn residual_enthalpy<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
) -> Result<T, Error> {
    let s = terms(mix, x, t, p, z, work)?;
    value(s.rt * (z - T::ONE) + ((t * s.params.da_dt - s.params.a) * s.log) / s.params.b)
}

/// Residual molar entropy in J/(mol K): `R ln(Z - B) + ((da/dT) L) / b`.
///
/// # Usage
///
/// Use this for the entropy departure from an ideal gas at the same temperature and pressure.
/// For other departures use the related residual functions below; ideal-gas contributions are separate.
/// `x` needs one finite nonnegative mole fraction or amount per component with a finite positive sum.
/// Supply finite positive `t` (K), `p` (Pa), dimensionless `z > B`, and at least `3 * n` work entries.
/// The component alpha factors must remain positive, as required by [`mixture_params`].
/// Use a phase root from [`crate::z_phase`]; do not confuse `z` with molar volume.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `x` entries, length or sum; nonfinite or nonpositive
/// `t`, `p` or `z`; or short `work`, checked in signature order. Then [`mixture_params`]
/// can reject `t` for a nonpositive alpha root factor, and `z <= B` is rejected as `z`.
/// [`Error::NoValue`] reports nonfinite mixture parameters or a nonfinite departure.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{residual_entropy, residual_enthalpy, residual_gibbs};
/// use ricemath_cubic_eos::{mixture_params, z_phase};
/// use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let mut work = [0.0; 3];
/// let r = mixture_params(&mix, &[1.0], 300.0, &mut work).unwrap().reduced(300.0, 1e5);
/// let z = z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
/// let departure = residual_entropy(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let h = residual_enthalpy(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let g = residual_gibbs(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let expected = (h - g) / 300.0; // h_res = g_res + T s_res
/// assert!((departure - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
/// ```
///
/// # See also
///
/// [`crate::residual_enthalpy`] gives the enthalpy departure; [`crate::residual_gibbs`] gives
/// `h_res - t * s_res`; [`crate::z_phase`] selects the phase compressibility.
///
/// Further reading: [Departure function](https://en.wikipedia.org/wiki/Departure_function).
///
/// # References
///
/// Method: `docs/methods/residual.md#residual_entropy`.
/// - This crate derives the method; see the method page.
pub fn residual_entropy<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
) -> Result<T, Error> {
    let s = terms(mix, x, t, p, z, work)?;
    value(gas::<T>() * s.ln_z_minus_b + (s.params.da_dt * s.log) / s.params.b)
}

/// Residual molar Gibbs energy in J/mol: `(R T (Z - 1) - (a L) / b) - R T ln(Z - B)`.
///
/// # Usage
///
/// Use this for the Gibbs departure from an ideal gas at the same temperature and pressure.
/// For other departures use the related residual functions below; ideal-gas contributions are separate.
/// `x` needs one finite nonnegative mole fraction or amount per component with a finite positive sum.
/// Supply finite positive `t` (K), `p` (Pa), dimensionless `z > B`, and at least `3 * n` work entries.
/// The component alpha factors must remain positive, as required by [`mixture_params`].
/// Use a phase root from [`crate::z_phase`]; do not confuse `z` with molar volume.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `x` entries, length or sum; nonfinite or nonpositive
/// `t`, `p` or `z`; or short `work`, checked in signature order. Then [`mixture_params`]
/// can reject `t` for a nonpositive alpha root factor, and `z <= B` is rejected as `z`.
/// [`Error::NoValue`] reports nonfinite mixture parameters or a nonfinite departure.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{residual_gibbs, residual_enthalpy, residual_entropy};
/// use ricemath_cubic_eos::{mixture_params, z_phase};
/// use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let mut work = [0.0; 3];
/// let r = mixture_params(&mix, &[1.0], 300.0, &mut work).unwrap().reduced(300.0, 1e5);
/// let z = z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
/// let departure = residual_gibbs(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let h = residual_enthalpy(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let s = residual_entropy(&mix, &[1.0], 300.0, 1e5, z, &mut work).unwrap();
/// let expected = h - 300.0 * s; // h_res = g_res + T s_res
/// assert!((departure - expected).abs() <= 65536.0 * f64::EPSILON * expected.abs());
/// ```
///
/// # See also
///
/// [`crate::residual_enthalpy`] and [`crate::residual_entropy`] give `h_res` and `s_res`;
/// [`crate::ln_phi`] gives component fugacity coefficients; [`crate::z_phase`] selects a root.
///
/// Further reading: [Departure function](https://en.wikipedia.org/wiki/Departure_function).
///
/// # References
///
/// Method: `docs/methods/residual.md#residual_gibbs`.
/// - This crate derives the method; see the method page.
pub fn residual_gibbs<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
) -> Result<T, Error> {
    let s = terms(mix, x, t, p, z, work)?;
    value((s.rt * (z - T::ONE) - (s.params.a * s.log) / s.params.b) - s.rt * s.ln_z_minus_b)
}

/// `residual_enthalpy` for a measured temperature, pressure and compressibility; the mixture and `x` are exact.
///
/// The inputs are `t` in K, `p` in Pa and the dimensionless `z`; the result is in the units of the plain function.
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
/// use ricemath_cubic_eos::{Component, Family, Mixture, residual::residual_enthalpy_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let e = Measured::exact;
/// let r = residual_enthalpy_u(&mix, &[1.0], e(300.0), e(1e5), Measured::new(0.99, 0.001).unwrap(), &mut [0.0; 128]).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// The plain function `residual_enthalpy` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `residual_enthalpy`; no separate source.
pub fn residual_enthalpy_u<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: Measured<T>,
    p: Measured<T>,
    z: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let work = core::cell::RefCell::new(work);
    crate::numeric_slope::scalar_u(
        |a: &[T; 3]| residual_enthalpy(mix, x, a[0], a[1], a[2], &mut work.borrow_mut()),
        &["t", "p", "z"],
        [t, p, z],
    )
}

/// `residual_entropy` for a measured temperature, pressure and compressibility; the mixture and `x` are exact.
///
/// The inputs are `t` in K, `p` in Pa and the dimensionless `z`; the result is in the units of the plain function.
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
/// use ricemath_cubic_eos::{Component, Family, Mixture, residual::residual_entropy_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let e = Measured::exact;
/// let r = residual_entropy_u(&mix, &[1.0], e(300.0), e(1e5), Measured::new(0.99, 0.001).unwrap(), &mut [0.0; 128]).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// The plain function `residual_entropy` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `residual_entropy`; no separate source.
pub fn residual_entropy_u<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: Measured<T>,
    p: Measured<T>,
    z: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let work = core::cell::RefCell::new(work);
    crate::numeric_slope::scalar_u(
        |a: &[T; 3]| residual_entropy(mix, x, a[0], a[1], a[2], &mut work.borrow_mut()),
        &["t", "p", "z"],
        [t, p, z],
    )
}

/// `residual_gibbs` for a measured temperature, pressure and compressibility; the mixture and `x` are exact.
///
/// The inputs are `t` in K, `p` in Pa and the dimensionless `z`; the result is in the units of the plain function.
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
/// use ricemath_cubic_eos::{Component, Family, Mixture, residual::residual_gibbs_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let e = Measured::exact;
/// let r = residual_gibbs_u(&mix, &[1.0], e(300.0), e(1e5), Measured::new(0.99, 0.001).unwrap(), &mut [0.0; 128]).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// The plain function `residual_gibbs` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `residual_gibbs`; no separate source.
pub fn residual_gibbs_u<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: Measured<T>,
    p: Measured<T>,
    z: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let work = core::cell::RefCell::new(work);
    crate::numeric_slope::scalar_u(
        |a: &[T; 3]| residual_gibbs(mix, x, a[0], a[1], a[2], &mut work.borrow_mut()),
        &["t", "p", "z"],
        [t, p, z],
    )
}
