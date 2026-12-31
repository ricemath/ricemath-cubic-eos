//! The Rachford-Rice equation: the vapor fraction of a feed with given K values, and the
//! phase compositions.
//!
//! Status: implemented. Row `RACHFORD-RICE` writes this module and its test file
//! `tests/rachford_rice.rs`, and sets `status: implemented` in the spec file named below.
//! The functions below follow the method and input rules of this module doc.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `z` the feed (used as `z_i / sum(z)`), `k` the
//! K values `y_i / x_i`, `v` the vapor fraction. `x` and `y` are output slices of at least
//! `n` entries.
//!
//! ```text
//! pub fn rachford_rice<T: Float>(z: &[T], k: &[T]) -> Result<T, Error>
//! pub fn phase_compositions<T: Float>(z: &[T], k: &[T], v: T, x: &mut [T], y: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/rachford_rice.yaml` | `rachford_rice`, `phase_compositions` | `rachford_rice (case)` with the case fields `x` (the feed) and `k`; `phase_compositions (case, v, code)`: `x[code]` for `code < n`, else `y[code - n]` |
//!
//! Input rules (checked first, in the order of the signature): `z` not empty and by
//! `check_fractions("z", z, z.len())`; `k` with `z.len()` entries, each finite and `> 0`
//! (else `InvalidInput` `k`). `rachford_rice`: among the components with `z_i > 0` at least
//! one K `> 1` and one K `< 1` (else `InvalidInput` `k`). `phase_compositions`: `v` finite
//! (name `v`); `x` and `y` long enough (names `x`, `y`); `1 + v (K_i - 1) > 0` for each
//! `z_i > 0` (else `InvalidInput` `v`).
//!
//! The root is the unconstrained one (negative flash): it may be below 0 or above 1. It lies
//! in `(V_min, V_max) = (1 / (1 - K_max), 1 / (1 - K_min))` (over `z_i > 0`), where
//! `g(V) = sum z_i (K_i - 1) / (1 + V (K_i - 1))` falls from `+inf` to `-inf`.
//!
//! Method (keep it: the tolerance factors of the fixture rows were measured for it with a
//! float mirror, `tools/oracle/mirror.py`). Sums run over `z_i > 0` in index order;
//! `zs_i = z_i / sum(z)`; `den_i = (K_i - 1).mul_add(v, 1)` (one rounding, `Float::mul_add`):
//!
//! ```text
//! rachford_rice:  lo = 1 / (1 - K_max);  hi = 1 / (1 - K_min);  v = 1/2
//!   at most 200 times:
//!     g = sum zs_i (K_i - 1) / den_i;  gp = -sum (term_i (K_i - 1)) / den_i  (term_i the g term)
//!     g is 0 (neither < 0 nor > 0): return v
//!     g > 0: lo = v, else hi = v
//!     vn = v - g / gp;  when vn is not strictly inside (lo, hi): vn = (lo + hi) / 2
//!     |vn - v| <= 4 eps |vn|: return vn
//!     hi - lo <= 4 eps max(|lo|, |hi|): return vn
//!     v = vn
//!   then Error::NoConvergence
//! phase_compositions:  x_i = zs_i / den_i (0 when z_i = 0);  y_i = K_i x_i
//! ```

use crate::error::{Error, check_finite, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;

fn check_k<T: Float>(k: &[T], n: usize) -> Result<(), Error> {
    if k.len() != n {
        return Err(Error::InvalidInput {
            name: "k",
            reason: "needs one K value per component",
        });
    }
    for &ki in k {
        check_positive("k", ki)?;
    }
    Ok(())
}

/// Solves `sum (z_i / sum(z)) (K_i - 1) / (1 + V (K_i - 1)) = 0`.
///
/// Uses Newton steps guarded by bisection between the poles, with the stopping rules
/// in the module doc.
///
/// # Usage
///
/// Use this to find the dimensionless vapor fraction for given dimensionless `K_i = y_i / x_i`.
/// `z` is a nonempty feed of finite nonnegative mole fractions or amounts with a finite positive sum;
/// `k` needs one finite positive entry per component, straddling one over positive feed entries.
/// The root may be outside `[0, 1]`; do not clamp it before computing phase compositions.
/// Use [`phase_compositions`] when the fraction is already known, or [`crate::pt_flash`]
/// when K values must be found from temperature and pressure.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty, nonfinite, negative or nonfinite/zero-total feed (`z`),
/// or K values of the wrong length, nonfinite or nonpositive (`k`). Among positive feed
/// entries, K must include values both above and below one (`k`). [`Error::NoValue`]
/// for a nonfinite result; [`Error::NoConvergence`] after 200 iterations.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::rachford_rice;
/// let v = rachford_rice(&[0.5_f64, 0.5], &[2.0, 0.5]).unwrap();
/// assert!((v - 0.5).abs() <= 16.0 * f64::EPSILON * 0.5);
/// ```
///
/// # See also
///
/// [`phase_compositions`] writes the liquid and vapor compositions;
/// [`crate::pt_flash`] determines equilibrium K values from a mixture state.
///
/// Further reading: [Flash evaporation](https://en.wikipedia.org/wiki/Flash_evaporation).
///
/// # References
///
/// Method: `docs/methods/rachford_rice.md#rachford_rice`.
/// - Rachford, H. H. (1952), Procedure for Use of Electronic Digital Computers in Calculating Flash Vaporization Hydrocarbon Equilibrium; see-also; locator: missing; not read; the citation is as recalled.
/// - This crate derives the method; see the method page.
pub fn rachford_rice<T: Float>(z: &[T], k: &[T]) -> Result<T, Error> {
    let sum = check_fractions("z", z, z.len())?;
    check_k(k, z.len())?;
    let mut k_min = T::ONE;
    let mut k_max = T::ONE;
    for (&zi, &ki) in z.iter().zip(k) {
        if zi > T::ZERO {
            if ki < k_min {
                k_min = ki;
            }
            if ki > k_max {
                k_max = ki;
            }
        }
    }
    if !(k_min < T::ONE && k_max > T::ONE) {
        return Err(Error::InvalidInput {
            name: "k",
            reason: "positive feed entries need K values both above and below 1",
        });
    }
    let mut lo = T::ONE / (T::ONE - k_max);
    let mut hi = T::ONE / (T::ONE - k_min);
    let mut v = T::HALF;
    let tol = T::from_f64(4.0) * T::EPSILON;
    for _ in 0..200 {
        let mut g = T::ZERO;
        let mut gp = T::ZERO;
        for (&zi, &ki) in z.iter().zip(k) {
            if zi > T::ZERO {
                let delta = ki - T::ONE;
                let den = delta.mul_add(v, T::ONE);
                let term = (zi / sum) * delta / den;
                g = g + term;
                gp = gp - (term * delta) / den;
            }
        }
        if g > T::ZERO {
            lo = v;
        } else if g < T::ZERO {
            hi = v;
        } else {
            return value(v);
        }
        let mut vn = v - g / gp;
        if !(vn > lo && vn < hi) {
            vn = (lo + hi) / T::TWO;
        }
        if (vn - v).abs() <= tol * vn.abs() {
            return value(vn);
        }
        let scale = if lo.abs() > hi.abs() {
            lo.abs()
        } else {
            hi.abs()
        };
        if hi - lo <= tol * scale {
            return value(vn);
        }
        v = vn;
    }
    Err(Error::NoConvergence {
        reason: "Rachford-Rice exceeded 200 iterations",
    })
}

/// Writes `x_i = (z_i / sum(z)) / (1 + V (K_i - 1))` and `y_i = K_i x_i`.
///
/// # Usage
///
/// Use this after [`rachford_rice`], or at a known dimensionless vapor fraction `v`.
/// Supply nonempty finite nonnegative feed amounts `z` with a finite positive sum,
/// and one finite positive dimensionless `K_i = y_i / x_i` per component in `k`.
/// `v` must be finite and `1 + v (K_i - 1) > 0` for every positive feed entry.
/// Both output slices need at least `z.len()` entries; only those entries are written.
/// Zero feed gives zero in both phases. Fractions outside `[0, 1]` are accepted;
/// phase compositions need not sum to one unless `v` solves the Rachford-Rice equation.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an empty, nonfinite, negative or nonfinite/zero-total feed (`z`),
/// K values of the wrong length, nonfinite or nonpositive (`k`), a nonfinite fraction
/// (`v`), short outputs (`x`, then `y`), or a nonpositive denominator on a positive feed
/// entry (`v`), in that order. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{phase_compositions, rachford_rice};
/// let (z, k) = ([0.5_f64, 0.5], [2.0, 0.5]);
/// let v = rachford_rice(&z, &k).unwrap();
/// let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
/// phase_compositions(&z, &k, v, &mut x, &mut y).unwrap();
/// assert!((x.iter().sum::<f64>() - 1.0).abs() <= 16.0 * f64::EPSILON);
/// assert!((y.iter().sum::<f64>() - 1.0).abs() <= 16.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`rachford_rice`] solves for the fraction; [`crate::pt_flash`] also determines equilibrium K values.
///
/// Further reading: [Flash evaporation](https://en.wikipedia.org/wiki/Flash_evaporation).
///
/// # References
///
/// Method: `docs/methods/rachford_rice.md#phase_compositions`.
/// - Rachford, H. H. (1952), Procedure for Use of Electronic Digital Computers in Calculating Flash Vaporization Hydrocarbon Equilibrium; see-also; locator: missing; not read; the citation is as recalled.
/// - This crate derives the method; see the method page.
pub fn phase_compositions<T: Float>(
    z: &[T],
    k: &[T],
    v: T,
    x: &mut [T],
    y: &mut [T],
) -> Result<(), Error> {
    let sum = check_fractions("z", z, z.len())?;
    check_k(k, z.len())?;
    check_finite("v", v)?;
    check_min_len("x", x.len(), z.len())?;
    check_min_len("y", y.len(), z.len())?;
    for (&zi, &ki) in z.iter().zip(k) {
        if zi > T::ZERO && (ki - T::ONE).mul_add(v, T::ONE) <= T::ZERO {
            return Err(Error::InvalidInput {
                name: "v",
                reason: "1 + V (K - 1) must be positive for positive feed entries",
            });
        }
    }
    for ((&zi, &ki), (xi, yi)) in z.iter().zip(k).zip(x.iter_mut().zip(y.iter_mut())) {
        *xi = value(if zi > T::ZERO {
            (zi / sum) / (ki - T::ONE).mul_add(v, T::ONE)
        } else {
            T::ZERO
        })?;
        *yi = value(ki * *xi)?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/rachford_rice.rs"]
mod forms;
pub use forms::*;
