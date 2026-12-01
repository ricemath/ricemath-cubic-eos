//! The fugacity coefficients of the components of a mixture at a given root `Z`.
//!
//! Status: planned. Row `FUGACITY-COEFFICIENTS` writes this module and its test file
//! `tests/fugacity.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
