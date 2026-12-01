//! The Rachford-Rice equation: the vapor fraction of a feed with given K values, and the
//! phase compositions.
//!
//! Status: planned. Row `RACHFORD-RICE` writes this module and its test file
//! `tests/rachford_rice.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
