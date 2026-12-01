//! The residual (departure) enthalpy, entropy and Gibbs energy of a phase at `(T, P)`.
//!
//! Status: planned. Row `RESIDUAL-ENTHALPY-ENTROPY-GIBBS` writes this module and its test
//! file `tests/residual.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
