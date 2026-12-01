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

use crate::eos::gas;
use crate::error::{Error, check_finite, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::mixing::{MIX_WORK, Mixture, mixture_params};

/// The pressure `P` in Pa at temperature `t` (K) and molar volume `v` (m^3/mol).
///
/// ```text
/// P = (R t) / (v - b) - a / ((v + d1 b) (v + d2 b))
/// ```
///
/// `a` and `b` are the mixture parameters at `(x, t)`; `(d1, d2)` is
/// [`crate::Family::deltas`]. The operations stay in that order: near `v = b` the result is a
/// small difference of two large terms. `x` holds mole fractions or amounts (the parameters
/// use `x_i / sum(x)`). `work` needs [`MIX_WORK`] `* n` entries.
///
/// Checks, in signature order: `x` by `check_fractions`, then `t` and `v` finite and `> 0`,
/// then `work` long enough, then the mixture parameters, then `v > b`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x` when it does not have `n` finite entries `>= 0` with a sum
/// `> 0`; `t` or `v` when it is not finite or not `> 0`; `work` when it is shorter than
/// [`MIX_WORK`] `* n`; `t` when `1 + m (1 - sqrt(t / tc)) <= 0` for a component; `v` when
/// `v <= b`. [`Error::NoValue`] when `P` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::volume::pressure;
/// use ricemath_cubic_eos::{Component, Family, GAS_CONSTANT, MIX_WORK, Mixture};
/// let c = [Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
/// let mix = Mixture::new(Family::VanDerWaals, &c, &[]).unwrap();
/// let mut work = [0.0; MIX_WORK];
/// let (t, v) = (300.0, 1.0e3);
/// let p = pressure(&mix, &[1.0], t, v, &mut work).unwrap();
/// let ideal = GAS_CONSTANT * t / v;
/// assert!((p - ideal).abs() <= 1.0e-6 * ideal);
/// ```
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

/// The translated molar volume `v_t = v - sum_i (x_i / sum(x)) c_i`, in m^3/mol.
///
/// `c_i` are the Peneloux volume shifts in m^3/mol, one per component, given by the caller.
/// The sum of `x` and the sum of `(x_i / sum(x)) c_i` each run in index order from 0.
///
/// Checks, in signature order: `x` by `check_fractions` (the slice is not empty), then `c`
/// has `x.len()` finite entries, then `v` is finite.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x` when it is empty or not finite entries `>= 0` with a sum
/// `> 0`; `c` when its length is not the length of `x` or an entry is not finite; `v` when
/// it is not finite. [`Error::NoValue`] when `v_t` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::volume::translated_volume;
/// let v = translated_volume(&[0.2_f64, 0.8], &[0.0, 0.0], 1.5e-4).unwrap();
/// assert_eq!(v.to_bits(), 1.5e-4_f64.to_bits());
/// ```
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
/// Add it to `ln phi_i` of the untranslated equation. `c` is the volume shift of component
/// `i` in m^3/mol, `t` is the temperature in K and `p` is the pressure in Pa.
///
/// Checks, in signature order: `c` finite, then `t` and `p` finite and `> 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `c` when it is not finite; `t` or `p` when it is not finite or
/// not `> 0`. [`Error::NoValue`] when the shift is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::volume::ln_phi_shift;
/// use ricemath_cubic_eos::GAS_CONSTANT;
/// let shift = ln_phi_shift(-GAS_CONSTANT, 1.0, 1.0).unwrap();
/// assert_eq!(shift.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn ln_phi_shift<T: Float>(c: T, t: T, p: T) -> Result<T, Error> {
    check_finite("c", c)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    value(-(c * p) / (gas::<T>() * t))
}
