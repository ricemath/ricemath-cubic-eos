//! The isothermal flash at `(T, P)` by successive substitution of the K values.
//!
//! Status: implemented. Row `PT-FLASH-SUCCESSIVE-SUBSTITUTION` writes this module and its test
//! file `tests/flash.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet. It needs the functions of the modules `roots`,
//! `fugacity`, `rachford_rice` and `wilson`.
//!
//! Function and types to write (keep each signature exactly; the spec file holds the
//! formula, the input rules, the citations and the routes). `z` the feed (used as
//! `z_i / sum(z)`), `t` in K, `p` in Pa; `work` at least `FLASH_WORK * n` entries; `x` and
//! `y` (at least `n` entries) receive the liquid and vapor compositions.
//!
//! ```text
//! /// The work entries per component that pt_flash needs.
//! pub const FLASH_WORK: usize = 6;
//! #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] #[non_exhaustive]
//! pub enum FlashPhase { Liquid, Vapor, TwoPhase, Single }
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Flash<T> { pub phase: FlashPhase, pub v: T, pub z_liquid: T, pub z_vapor: T, pub iterations: u32 }
//! pub fn pt_flash<T: Float>(mix: &Mixture<'_, T>, z: &[T], t: T, p: T, work: &mut [T], x: &mut [T], y: &mut [T]) -> Result<Flash<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/flash.yaml` | `pt_flash` | `pt_flash (family, case, t, p, code)`: 0 `v`, 1 the phase (0 `Liquid`, 1 `Vapor`, 2 `TwoPhase`, 3 `Single`), 2 `z_liquid`, 3 `z_vapor`, `4 + i` `x[i]`, `4 + n + i` `y[i]` |
//!
//! Input rules (checked first, in the order of the signature): `z` by
//! `check_fractions("z", z, n)`; `t`, `p` finite and `> 0`; `work`, `x`, `y` long enough
//! (names `work`, `x`, `y`); then `mixture_params` of the feed (its errors pass on, for
//! example `t` far above a critical temperature).
//!
//! Method (keep it: the tolerance factors of the fixture rows were measured for it with a
//! float mirror, `tools/oracle/mirror.py`). Work layout: `work[0..3n]` the mixture work,
//! `work[3n..4n]` `ln K`, `work[4n..5n]` `K` and then `ln phi` of the liquid, `work[5n..6n]`
//! `ln phi` of the vapor. "Over `z_i > 0`" names the components with a feed above 0.
//!
//! ```text
//! 1. mixture_params of the feed (the check above);  ln K_i = wilson_ln_k(comp_i, t, p)
//! 2. for it = 1 to 500:
//!    a. every ln K_i >= 0 over z_i > 0: return single(Vapor, 1)
//!       every ln K_i <= 0 over z_i > 0: return single(Liquid, 0)
//!    b. state: K_i = exp(ln K_i); v = rachford_rice(z, K); phase_compositions(z, K, v, x, y)
//!       zl = z_phase(family, A_x, B_x, Liquid) with (A_x, B_x) = mixture_params(x).reduced(t, p)
//!       zv = z_phase(family, A_y, B_y, Vapor)  with (A_y, B_y) = mixture_params(y).reduced(t, p)
//!    c. ln_phi(mix, x, t, p, zl) -> lpl;  ln_phi(mix, y, t, p, zv) -> lpv
//!    d. for each i (all n): new = lpl_i - lpv_i; delta = max(delta, |new - ln K_i|); ln K_i = new
//!    e. delta <= 4096 eps: state of step b from the new ln K; v <= 0: single(Liquid, 0);
//!       v >= 1: single(Vapor, 1); else return TwoPhase with v, zl, zv, iterations = it
//!    f. max_i |ln K_i| < 1e-4: return single(Single, NaN)   (the trivial solution)
//! 3. Error::NoConvergence
//! single(phase, v): x = y = z / sum(z); z_liquid = z_vapor = z_phase(family, A_z, B_z, Stable)
//!    of the feed; iterations = it (0 is not used)
//! ```
//!
//! No stability test in release 0.1: the phase of a single-phase result comes from the
//! signs of the K values (step a), from the vapor fraction (step e), or is `Single` (step f).
