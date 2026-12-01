//! The fugacity coefficients of the components of a mixture at a given root `Z`.
//!
//! Status: implemented. Row `FUGACITY-COEFFICIENTS` writes this module and its test file
//! `tests/fugacity.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). `x` mole fractions (used as `x_i / sum(x)`), `t` in
//! K, `p` in Pa, `z` the compressibility factor of the phase (a root from
//! `crate::roots::z_phase`, or any `z > B`). `work` needs `crate::MIX_WORK * n` entries, `out`
//! at least `n`; `out[i] = ln phi_i`.
//!
//! ```text
//! pub fn ln_phi<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T, z: T, work: &mut [T], out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/fugacity.yaml` | `ln_phi` | `ln_phi (family, case, t, p, z, i)`: `out[i]` |
//!
//! Input rules (checked first, in the order of the signature): `x` by
//! `crate::error::check_fractions("x", x, n)`; `t`, `p`, `z` finite and `> 0`
//! (`check_positive`); `work` and `out` long enough (`check_min_len`, names `work`, `out`).
//! Then `crate::mixing::mixture_params` (its errors pass on); then `z > B` (else
//! `InvalidInput` `z`).
//!
//! Method (the derivative form of `d(n A_res / RT)/dn_i - ln Z`, valid for any `Z > B`; keep
//! it and its order of operations: the tolerance factors of the fixture rows were measured for
//! it with a float mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! params = mixture_params(mix, x, t, work);  r = params.reduced(t, p)   (A = r.a, B = r.b)
//! (d1, d2) = family.deltas();  L = r.log_term(family, z);  lzb = r.ln_z_minus_b(z)
//! q = B / (z - B) - (A z) / ((z + d1 B) (z + d2 B))
//! ab = A / B
//! for each i:  bi = pure_b(family, comp_i) / params.b
//!              out[i] = (bi q - lzb) - ab ((2 work[2n + i]) / params.a - bi) L
//! ```
//!
//! On a root of the cubic `q = Z - 1`, and the form is the classic closed form. The terms
//! `r.ln_z_minus_b` and `r.log_term` keep the relative accuracy near the ideal gas (small
//! `B`); the plain `ln(Z - B)` and `ln((Z + d1 B)/(Z + d2 B))` fail the fixture rows at
//! low pressure.

use crate::eos::pure_b;
use crate::error::{Error, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::mixing::{MIX_WORK, Mixture, mixture_params};

/// Writes the logarithms of the mixture fugacity coefficients at any `z > B`.
///
/// Uses normalized amounts `x_i / sum(x)` and the derivative form
/// `ln phi_i = (b_i/b) q - ln(Z - B) - (A/B)(2 sum_j x_j a_ij/a - b_i/b) L`,
/// with `q` and the stable logarithms defined in the module doc. Temperature `t` is in K,
/// pressure `p` in Pa. `work` needs at least `MIX_WORK * n` entries and `out` at least
/// `n`; only the first `n` output entries are written.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `x` unless it has `n` finite, nonnegative entries with a
/// finite positive sum; for `t`, `p`, `z` unless finite and positive; for short `work` or
/// `out` (checked in that order). Errors from [`mixture_params`] pass through, including
/// an invalid alpha root factor (`t`). Then `z <= B` gives an invalid `z`.
/// [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, MIX_WORK, Mixture};
/// use ricemath_cubic_eos::fugacity::ln_phi;
/// let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
/// let mut work = [0.0; MIX_WORK];
/// let mut out = [0.0_f64];
/// ln_phi(&mix, &[1.0], 300.0, 1.0, 1.0, &mut work, &mut out).unwrap();
/// assert!(out[0].abs() < 1e-4); // Ideal-gas limit at low pressure.
/// ```
pub fn ln_phi<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
    out: &mut [T],
) -> Result<(), Error> {
    let n = mix.count();
    check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_positive("z", z)?;
    check_min_len("work", work.len(), MIX_WORK * n)?;
    check_min_len("out", out.len(), n)?;
    let params = mixture_params(mix, x, t, work)?;
    let r = params.reduced(t, p);
    if z <= r.b {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be greater than B",
        });
    }
    let family = mix.family();
    let (d1, d2) = family.deltas::<T>();
    let l = r.log_term(family, z);
    let lzb = r.ln_z_minus_b(z);
    let q = r.b / (z - r.b) - (r.a * z) / ((z + d1 * r.b) * (z + d2 * r.b));
    let ab = r.a / r.b;
    let (_, sxa) = work.split_at_mut(2 * n);
    for ((comp, &sxa_i), dest) in mix.components().iter().zip(sxa.iter()).zip(out.iter_mut()) {
        let bi = pure_b(family, comp)? / params.b;
        *dest = value((bi * q - lzb) - ab * ((T::TWO * sxa_i) / params.a - bi) * l)?;
    }
    Ok(())
}
