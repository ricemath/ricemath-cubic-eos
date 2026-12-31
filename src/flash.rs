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

use crate::eos::{Phase, Reduced};
use crate::error::{Error, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::fugacity::ln_phi;
use crate::mixing::{MIX_WORK, Mixture, mixture_params};
use crate::rachford_rice::{phase_compositions, rachford_rice};
use crate::roots::z_phase;
use crate::wilson::wilson_ln_k;

/// The work entries per component: `work.len() >= FLASH_WORK * n`.
///
/// # Errors
/// Short work gives [`Error::InvalidInput`] from [`pt_flash`].
/// # Examples
/// ```
/// assert_eq!(ricemath_cubic_eos::flash::FLASH_WORK, 6);
/// ```
pub const FLASH_WORK: usize = 6;

/// Phase classification from K signs, V, or the trivial fixed point (module doc).
///
/// # Errors
/// Classification requires a successful [`pt_flash`]; no stability test is performed.
/// # Examples
/// ```
/// use ricemath_cubic_eos::flash::FlashPhase;
/// assert_ne!(FlashPhase::Liquid, FlashPhase::Vapor);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FlashPhase {
    /// Liquid only, `V = 0`.
    Liquid,
    /// Vapor only, `V = 1`.
    Vapor,
    /// Liquid and vapor, `0 < V < 1`.
    TwoPhase,
    /// Trivial solution, `V = NaN`.
    Single,
}

/// Flash result for normalized feed: `z_i = (1 - V) x_i + V y_i`.
///
/// # Errors
/// Produced only on success of [`pt_flash`], under its input rules.
/// # Examples
/// ```
/// use ricemath_cubic_eos::flash::{Flash, FlashPhase};
/// let f = Flash { phase: FlashPhase::Vapor, v: 1.0_f64,
///                 z_liquid: 1.0, z_vapor: 1.0, iterations: 1 };
/// assert_eq!(f.v, 1.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash<T> {
    /// Phase classification.
    pub phase: FlashPhase,
    /// Vapor fraction; NaN for the trivial solution.
    pub v: T,
    /// Liquid root, or the stable feed root for a single phase.
    pub z_liquid: T,
    /// Vapor root, or the stable feed root for a single phase.
    pub z_vapor: T,
    /// Successive substitution steps, from 1 to 500.
    pub iterations: u32,
}

fn state<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    p: T,
    work: &mut [T],
    k: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<(T, T, T), Error> {
    for ki in k.iter_mut() {
        *ki = value(ki.exp())?;
    }
    let v = rachford_rice(z, k)?;
    phase_compositions(z, k, v, x, y)?;
    let rl = mixture_params(mix, x, t, work)?.reduced(t, p);
    let zl = z_phase(mix.family(), rl.a, rl.b, Phase::Liquid)?;
    let rv = mixture_params(mix, y, t, work)?.reduced(t, p);
    let zv = z_phase(mix.family(), rv.a, rv.b, Phase::Vapor)?;
    Ok((v, zl, zv))
}

fn single<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    feed: Reduced<T>,
    phase: FlashPhase,
    v: T,
    iterations: u32,
    x: &mut [T],
    y: &mut [T],
) -> Result<Flash<T>, Error> {
    let root = z_phase(mix.family(), feed.a, feed.b, Phase::Stable)?;
    let sum = z.iter().fold(T::ZERO, |s, &zi| s + zi);
    for ((&zi, xi), yi) in z.iter().zip(x).zip(y) {
        *xi = zi / sum;
        *yi = *xi;
    }
    Ok(Flash {
        phase,
        v,
        z_liquid: root,
        z_vapor: root,
        iterations,
    })
}

/// Solves `ln K_i = ln phi_i(L) - ln phi_i(V)` by successive substitution.
///
/// # Usage
///
/// Use this to find phase compositions and vapor fraction at fixed temperature and pressure.
/// Use [`rachford_rice`] if K values are already known, or [`ln_phi`] for a given phase.
/// Feed `z` has exactly `n` finite nonnegative amounts with a finite positive sum;
/// `t` (K) and `p` (Pa) are finite and positive. Work needs `FLASH_WORK * n` entries;
/// `x` and `y` need `n` each; only their first `n` entries are written.
/// Each component's alpha root factor must be positive. Use kelvin, not Celsius.
/// No stability test is performed; [`FlashPhase::Single`] has a NaN vapor fraction.
/// The stop rule is `4096 eps`: about `5e-4` for `f32`, `9e-13` for `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `z` breaking the rules above, nonfinite or nonpositive
/// `t` or `p`, or short `work`, `x`, or `y`, checked in that order; also for a
/// nonpositive component alpha root factor (`t`). Errors from [`rachford_rice`],
/// [`phase_compositions`], [`z_phase`] and [`ln_phi`] pass through if an intermediate
/// K value, composition, reduced parameter or root violates their input rules.
/// [`Error::NoValue`] for nonfinite computed results or no admissible cubic root.
/// [`Error::NoConvergence`] if Rachford-Rice exceeds 200 steps or the flash exceeds
/// 500 steps; slow convergence can occur near a critical point.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture, FLASH_WORK, FlashPhase, pt_flash};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let (mut work, mut x, mut y) = ([0.0; FLASH_WORK], [0.0], [0.0]);
/// let f = pt_flash(&mix, &[2.0], 450.0, 1e5, &mut work, &mut x, &mut y).unwrap();
/// assert_eq!(f.phase, FlashPhase::Vapor);
/// assert_eq!(f.v, 1.0);
/// assert_eq!(x, [1.0]);
/// ```
///
/// # See also
///
/// [`rachford_rice`] solves for vapor fraction with supplied K values;
/// [`phase_compositions`] computes compositions for supplied K values and vapor fraction;
/// [`ln_phi`] evaluates a phase's fugacity coefficients;
/// [`wilson_ln_k`] supplies initial log K estimates.
///
/// Further reading: [Flash evaporation](https://en.wikipedia.org/wiki/Flash_evaporation).
///
/// # References
///
/// Method: `docs/methods/flash.md#pt_flash`.
/// - This crate derives the method; see the method page.
pub fn pt_flash<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    p: T,
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<Flash<T>, Error> {
    let n = mix.count();
    check_fractions("z", z, n)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_min_len("work", work.len(), FLASH_WORK * n)?;
    check_min_len("x", x.len(), n)?;
    check_min_len("y", y.len(), n)?;
    let (x, _) = x.split_at_mut(n);
    let (y, _) = y.split_at_mut(n);
    let (mw, rest) = work.split_at_mut(MIX_WORK * n);
    let (lk, rest) = rest.split_at_mut(n);
    let (lpl, rest) = rest.split_at_mut(n);
    let (lpv, _) = rest.split_at_mut(n);
    let feed = mixture_params(mix, z, t, mw)?.reduced(t, p);
    for (dest, comp) in lk.iter_mut().zip(mix.components()) {
        *dest = wilson_ln_k(comp, t, p)?;
    }
    for iterations in 1..=500 {
        let active = || z.iter().zip(lk.iter()).filter(|(zi, _)| **zi > T::ZERO);
        let phase = if active().all(|(_, &ki)| ki >= T::ZERO) {
            Some((FlashPhase::Vapor, T::ONE))
        } else if active().all(|(_, &ki)| ki <= T::ZERO) {
            Some((FlashPhase::Liquid, T::ZERO))
        } else {
            None
        };
        if let Some((phase, v)) = phase {
            return single(mix, z, feed, phase, v, iterations, x, y);
        }
        lpl.copy_from_slice(lk);
        let (_, zl, zv) = state(mix, z, t, p, mw, lpl, x, y)?;
        ln_phi(mix, x, t, p, zl, mw, lpl)?;
        ln_phi(mix, y, t, p, zv, mw, lpv)?;
        let mut delta = T::ZERO;
        let mut magnitude = T::ZERO;
        for ((ki, &pl), &pv) in lk.iter_mut().zip(lpl.iter()).zip(lpv.iter()) {
            let new = value(pl - pv)?;
            let change = (new - *ki).abs();
            if change > delta {
                delta = change;
            }
            if new.abs() > magnitude {
                magnitude = new.abs();
            }
            *ki = new;
        }
        if delta <= T::from_f64(4096.0) * T::EPSILON {
            lpl.copy_from_slice(lk);
            let (v, zl, zv) = state(mix, z, t, p, mw, lpl, x, y)?;
            if v <= T::ZERO {
                return single(mix, z, feed, FlashPhase::Liquid, T::ZERO, iterations, x, y);
            }
            if v >= T::ONE {
                return single(mix, z, feed, FlashPhase::Vapor, T::ONE, iterations, x, y);
            }
            return Ok(Flash {
                phase: FlashPhase::TwoPhase,
                v,
                z_liquid: zl,
                z_vapor: zv,
                iterations,
            });
        }
        if magnitude < T::from_f64(1e-4) {
            return single(
                mix,
                z,
                feed,
                FlashPhase::Single,
                T::from_f64(f64::NAN),
                iterations,
                x,
                y,
            );
        }
    }
    Err(Error::NoConvergence {
        reason: "PT flash exceeded 500 steps",
    })
}

#[rustfmt::skip]
#[path = "generated/flash.rs"]
mod forms;
pub use forms::*;
