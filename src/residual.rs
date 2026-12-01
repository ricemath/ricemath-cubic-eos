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
/// `x` has one finite, nonnegative amount per component and a finite positive sum;
/// amounts are normalized. `t` (K), `p` (Pa), and `z` must be finite and positive,
/// with `z > B`. `work` needs at least [`MIX_WORK`] `* mix.count()` entries.
/// Uses the stable logarithms and operation order in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// Errors from [`mixture_params`] pass through; `z <= B` is then rejected as `z`.
/// [`Error::NoValue`] reports a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::residual::residual_enthalpy;
/// let c = [Component { tc: 300.0_f64, pc: 5e6, omega: 0.1 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let v = residual_enthalpy(&mix, &[1.0], 300.0, 1.0, 1.0, &mut [0.0; 3]).unwrap();
/// assert!(v.abs() < 1e-3); // Low-pressure departure below 1e-3 J/mol.
/// ```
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
/// `x` has one finite, nonnegative amount per component and a finite positive sum;
/// amounts are normalized. `t` (K), `p` (Pa), and `z` must be finite and positive,
/// with `z > B`. `work` needs at least [`MIX_WORK`] `* mix.count()` entries.
/// Uses the stable logarithms and operation order in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// Errors from [`mixture_params`] pass through; `z <= B` is then rejected as `z`.
/// [`Error::NoValue`] reports a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::residual::residual_entropy;
/// let c = [Component { tc: 300.0_f64, pc: 5e6, omega: 0.1 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let v = residual_entropy(&mix, &[1.0], 300.0, 1.0, 1.0, &mut [0.0; 3]).unwrap();
/// assert!(v.abs() < 1e-3); // Low-pressure departure below 1e-3 J/(mol K).
/// ```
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
/// `x` has one finite, nonnegative amount per component and a finite positive sum;
/// amounts are normalized. `t` (K), `p` (Pa), and `z` must be finite and positive,
/// with `z > B`. `work` needs at least [`MIX_WORK`] `* mix.count()` entries.
/// Uses the stable logarithms and operation order in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// Errors from [`mixture_params`] pass through; `z <= B` is then rejected as `z`.
/// [`Error::NoValue`] reports a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::residual::residual_gibbs;
/// let c = [Component { tc: 300.0_f64, pc: 5e6, omega: 0.1 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let v = residual_gibbs(&mix, &[1.0], 300.0, 1.0, 1.0, &mut [0.0; 3]).unwrap();
/// assert!(v.abs() < 1e-3); // Low-pressure departure below 1e-3 J/mol.
/// ```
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
