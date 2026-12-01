//! The pressure from the molar volume, and the volume translation (Peneloux form).
//!
//! Status: planned. Row `PRESSURE-AND-VOLUME-TRANSLATION` writes this module and its test
//! file `tests/volume.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
