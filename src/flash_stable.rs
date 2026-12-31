//! Stability-screened PT flash with safeguarded acceleration.
//!
//! Derivation (no source text read): write `u = ln K` and
//! `r(u) = ln phi(L) - ln phi(V) - u`. Fugacity equality gives `r = 0`;
//! Rachford-Rice and its compositions enforce material balance at each evaluation.
//! For a dominant linear error mode, successive residuals obey `r = lambda r_old`.
//! Least squares gives `lambda = dot(r,r_old)/dot(r_old,r_old)` and summing the
//! geometric tail gives the accelerated correction `r/(1-lambda)`.
//! Near the root, linearizing gives `J du = -r`. Forward differences use
//! `h = sqrt(eps) (1+|u_j|)`, balancing rounding `eps/h` and truncation `h`.
//! Newton starts below `eps^(1/4)`, the geometric mean of unit and difference
//! scales. Partial pivoting solves the dense system. Both accelerated and Newton
//! proposals are accepted only when residual norm decreases and `0 < V < 1`.
//! Otherwise successive substitution is tried with repeated halving down to eps.
//! The residual budget is `2^12 eps`, matching the existing flash rounding budget;
//! 500 iterations matches its work cap. These are numerical controls, not fits.
//!
//! A nonnegative result of the existing two-trial stability test returns `Single`
//! with NaN vapor fraction and the stable feed root. This is a screening result,
//! not a proof of global stability against every possible trial composition.
//! At a converged stability trial, modified distance is `1-sum(W)`. Thus the
//! normalized trial times `1-distance` recovers its unnormalized amounts for an
//! alternate K start. The smaller stable root identifies the liquid-like trial.
//! Scratch length is `n*n + 12*n`: dense Jacobian, six solver vectors, and six
//! evaluation vectors. No allocation; only the required prefix is modified.

use crate::eos::Phase;
use crate::error::{Error, check_fractions, check_min_len, check_positive, value};
use crate::flash::{Flash, FlashPhase};
use crate::float::Float;
use crate::fugacity::{ln_phi, stability_test};
use crate::mixing::{Mixture, mixture_params};
use crate::rachford_rice::{phase_compositions, rachford_rice};
use crate::roots::z_phase;
use crate::wilson::wilson_ln_k;

fn norm<T: Float>(r: &[T]) -> T {
    r.iter()
        .fold(T::ZERO, |a, b| if b.abs() > a { b.abs() } else { a })
}

fn evaluate<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    tp: (T, T),
    u: &[T],
    r: &mut [T],
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<Flash<T>, Error> {
    let (t, p) = tp;
    let n = mix.count();
    let (mw, rest) = work.split_at_mut(3 * n);
    let (k, rest) = rest.split_at_mut(n);
    let (pl, pv) = rest.split_at_mut(n);
    for (ki, &ui) in k.iter_mut().zip(u) {
        *ki = value(ui.exp())?;
    }
    let v = rachford_rice(z, k)?;
    phase_compositions(z, k, v, x, y)?;
    let l = mixture_params(mix, x, t, mw)?.reduced(t, p);
    let zl = z_phase(mix.family(), l.a, l.b, Phase::Liquid)?;
    let vpar = mixture_params(mix, y, t, mw)?.reduced(t, p);
    let zv = z_phase(mix.family(), vpar.a, vpar.b, Phase::Vapor)?;
    ln_phi(mix, x, t, p, zl, mw, pl)?;
    ln_phi(mix, y, t, p, zv, mw, pv)?;
    for (((ri, &li), &vi), &ui) in r.iter_mut().zip(pl.iter()).zip(pv.iter()).zip(u) {
        *ri = value(li - vi - ui)?;
    }
    Ok(Flash {
        phase: FlashPhase::TwoPhase,
        v,
        z_liquid: zl,
        z_vapor: zv,
        iterations: 0,
    })
}

// Partial-pivot elimination, with a separate saved pivot row to avoid aliasing.
fn solve<T: Float>(a: &mut [T], b: &mut [T], pivot: &mut [T]) -> Option<()> {
    let n = b.len();
    for i in 0..n {
        let row = a
            .chunks_exact(n)
            .enumerate()
            .skip(i)
            .max_by(|(_, x), (_, y)| {
                x.get(i)
                    .map(|v| v.abs())
                    .partial_cmp(&y.get(i).map(|v| v.abs()))
                    .unwrap_or(core::cmp::Ordering::Equal)
            })?
            .0;
        for j in 0..n {
            a.swap(i * n + j, row * n + j);
        }
        b.swap(i, row);
        pivot.copy_from_slice(a.chunks_exact(n).nth(i)?);
        let diagonal = *pivot.get(i)?;
        if diagonal == T::ZERO || !diagonal.is_finite() {
            return None;
        }
        let rhs = *b.get(i)?;
        for (r, bi) in a.chunks_exact_mut(n).zip(b.iter_mut()).skip(i + 1) {
            let ratio = *r.get(i)? / diagonal;
            for (entry, &pi) in r.iter_mut().zip(pivot.iter()).skip(i) {
                *entry = *entry - ratio * pi;
            }
            *bi = *bi - ratio * rhs;
        }
    }
    for i in (0..n).rev() {
        let row = a.chunks_exact(n).nth(i)?;
        let tail = row
            .iter()
            .zip(b.iter())
            .skip(i + 1)
            .fold(T::ZERO, |s, (&a, &x)| s + a * x);
        let v = (*b.get(i)? - tail) / *row.get(i)?;
        if !v.is_finite() {
            return None;
        }
        *b.get_mut(i)? = v;
    }
    Some(())
}

fn newton<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    tp: (T, T),
    ur: (&[T], &[T]),
    system: (&mut [T], &mut [T], &mut [T]),
    scratch: (&mut [T], &mut [T], &mut [T]),
    phases: (&mut [T], &mut [T]),
) {
    let (t, p) = tp;
    let (u, r) = ur;
    let (a, step, prev) = system;
    let (candidate, trial_r, eval) = scratch;
    let (x, y) = phases;
    let n = u.len();
    let mut valid = true;
    for j in 0..n {
        candidate.copy_from_slice(u);
        let h = T::EPSILON.sqrt() * (T::ONE + u.get(j).copied().unwrap_or(T::ZERO).abs());
        if let Some(c) = candidate.get_mut(j) {
            *c = *c + h;
        }
        if evaluate(mix, z, (t, p), candidate, trial_r, eval, x, y).is_err() {
            valid = false;
            break;
        }
        for ((row, &ri), &ti) in a.chunks_exact_mut(n).zip(r.iter()).zip(trial_r.iter()) {
            if let Some(entry) = row.get_mut(j) {
                *entry = (ti - ri) / h;
            }
        }
    }
    if valid {
        for (s, &ri) in step.iter_mut().zip(r.iter()) {
            *s = -ri;
        }
        if solve(a, step, prev).is_none() {
            step.copy_from_slice(r);
        }
    }
}

/// Computes a stability-screened isothermal flash with accelerated substitution and Newton steps.
///
/// # Usage
/// Call with temperature `t` in K and pressure `p` in Pa, finite and positive.
/// Feed `z` has exactly `n` finite nonnegative amounts with finite positive sum.
/// Scratch needs `n*n + 12*n` entries; `x` and `y` need at least `n` entries each.
/// The outputs are dimensionless normalized compositions and compressibility roots.
/// Negative stability distance starts the split; otherwise `Single` has NaN `v`.
/// Stability screening uses the existing two Wilson trials and inherits their limits.
/// The convergence budget is `4096 eps` in log fugacity (both `f32` and `f64`).
///
/// # Errors
/// `InvalidInput` names invalid `z`, `t`, `p`, short `work`, `x`, or `y`, in order.
/// Component alpha validity errors pass through. `NoValue` reports nonfinite
/// arithmetic or missing roots. `NoConvergence` reports stability failure, failed
/// line search, or the split exceeding 500 iterations. Outputs are unspecified on error.
///
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::flash_stable::pt_flash_stable;
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let f = pt_flash_stable(&mix, &[1.0], 300.0, 1e5,
///     &mut [0.0; 13], &mut [0.0], &mut [0.0]).unwrap();
/// assert!(f.v.is_nan());
/// ```
///
/// # See also
/// [`stability_test`] supplies the stability screen; [`crate::pt_flash`] keeps the
/// original substitution method; [`ln_phi`] evaluates a specified phase.
///
/// Further reading: [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy).
///
/// # References
///
/// Method: `docs/methods/flash_stable.md#pt_flash_stable`.
/// - This crate derives the method; see the method page.
pub fn pt_flash_stable<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    p: T,
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<Flash<T>, Error> {
    let n = mix.count();
    let sum = check_fractions("z", z, n)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    let required = n
        .checked_add(12)
        .and_then(|stride| n.checked_mul(stride))
        .ok_or(Error::InvalidInput {
            name: "work",
            reason: "workspace size overflows usize",
        })?;
    check_min_len("work", work.len(), required)?;
    check_min_len("x", x.len(), n)?;
    check_min_len("y", y.len(), n)?;
    let (x, _) = x.split_at_mut(n);
    let (y, _) = y.split_at_mut(n);
    let (work, _) = work.split_at_mut(required);
    let (screen, _) = work.split_at_mut(6 * n);
    let distance = stability_test(mix, z, t, p, screen, x)?;
    if distance >= T::ZERO {
        let feed = mixture_params(mix, z, t, screen)?.reduced(t, p);
        let root = z_phase(mix.family(), feed.a, feed.b, Phase::Stable)?;
        for ((xi, yi), &zi) in x.iter_mut().zip(y.iter_mut()).zip(z) {
            *xi = zi / sum;
            *yi = *xi;
        }
        return Ok(Flash {
            phase: FlashPhase::Single,
            v: T::from_f64(f64::NAN),
            z_liquid: root,
            z_vapor: root,
            iterations: 0,
        });
    }
    split(mix, z, (t, p, distance), work, x, y)
}

fn initial<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    tp: (T, T, T),
    u: &mut [T],
    seed: &mut [T],
    work: &mut [T],
    trial: &[T],
) -> Result<(), Error> {
    let (t, p, distance) = tp;
    let feed = mixture_params(mix, z, t, work)?.reduced(t, p);
    let trial_params = mixture_params(mix, trial, t, work)?.reduced(t, p);
    let feed_root = z_phase(mix.family(), feed.a, feed.b, Phase::Stable)?;
    let trial_root = z_phase(mix.family(), trial_params.a, trial_params.b, Phase::Stable)?;
    let sign = if trial_root < feed_root {
        -T::ONE
    } else {
        T::ONE
    };
    let sum = z.iter().fold(T::ZERO, |s, &v| s + v);
    for (ui, c) in u.iter_mut().zip(mix.components()) {
        *ui = wilson_ln_k(c, t, p)?;
    }
    for ((si, &xi), &zi) in seed.iter_mut().zip(trial).zip(z) {
        *si = if zi > T::ZERO {
            sign * (xi * (T::ONE - distance) / (zi / sum)).ln()
        } else {
            T::ZERO
        };
    }
    Ok(())
}

fn split<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    tp: (T, T, T),
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<Flash<T>, Error> {
    let (t, p, distance) = tp;
    let n = mix.count();
    let (a, rest) = work.split_at_mut(n * n);
    let (u, rest) = rest.split_at_mut(n);
    let (r, rest) = rest.split_at_mut(n);
    let (prev, rest) = rest.split_at_mut(n);
    let (candidate, rest) = rest.split_at_mut(n);
    let (trial_r, rest) = rest.split_at_mut(n);
    let (step, eval) = rest.split_at_mut(n);
    initial(mix, z, (t, p, distance), u, step, eval, x)?;
    if !matches!(evaluate(mix, z, (t, p), u, r, eval, x, y),
        Ok(f) if f.v > T::ZERO && f.v < T::ONE)
    {
        u.copy_from_slice(step);
    }
    prev.fill(T::ZERO);
    let tol = T::from_f64(4096.0) * T::EPSILON;
    for iterations in 1..=500 {
        let mut state = evaluate(mix, z, (t, p), u, r, eval, x, y)?;
        let size = norm(r);
        if size <= tol && state.v > T::ZERO && state.v < T::ONE {
            state.iterations = iterations;
            return Ok(state);
        }
        let denominator = prev.iter().fold(T::ZERO, |s, &v| s + v * v);
        let lambda = if denominator > T::ZERO {
            r.iter()
                .zip(prev.iter())
                .fold(T::ZERO, |s, (&r, &p)| s + r * p)
                / denominator
        } else {
            T::ZERO
        };
        let scale = if lambda > T::ZERO && lambda < T::ONE {
            T::ONE / (T::ONE - lambda)
        } else {
            T::ONE
        };
        for (s, &ri) in step.iter_mut().zip(r.iter()) {
            *s = ri * scale;
        }
        if size < T::EPSILON.sqrt().sqrt() {
            newton(
                mix,
                z,
                (t, p),
                (u, r),
                (a, step, prev),
                (candidate, trial_r, eval),
                (x, y),
            );
        }
        prev.copy_from_slice(r);
        search(
            mix,
            z,
            (t, p),
            (u, r, step),
            (candidate, trial_r, eval),
            (x, y),
        )?;
    }
    Err(Error::NoConvergence {
        reason: "stable PT flash exceeded 500 steps",
    })
}

fn search<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    tp: (T, T),
    state: (&mut [T], &[T], &[T]),
    scratch: (&mut [T], &mut [T], &mut [T]),
    phases: (&mut [T], &mut [T]),
) -> Result<(), Error> {
    let (t, p) = tp;
    let (u, r, step) = state;
    let (candidate, trial_r, eval) = scratch;
    let (x, y) = phases;
    let size = norm(r);
    let mut accepted = false;
    for accelerated in [true, false] {
        let mut damping = T::ONE;
        while damping >= T::EPSILON {
            for (((ci, &ui), &si), &ri) in candidate
                .iter_mut()
                .zip(u.iter())
                .zip(step.iter())
                .zip(r.iter())
            {
                *ci = ui + damping * if accelerated { si } else { ri };
            }
            if let Ok(trial) = evaluate(mix, z, (t, p), candidate, trial_r, eval, x, y) {
                if norm(trial_r) < size && trial.v > T::ZERO && trial.v < T::ONE {
                    u.copy_from_slice(candidate);
                    accepted = true;
                    break;
                }
            }
            damping = damping / T::from_f64(2.0);
        }
        if accepted {
            break;
        }
    }
    if !accepted {
        return Err(Error::NoConvergence {
            reason: "stable flash line search failed",
        });
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/flash_stable.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn pivoted_newton_system() {
        // Given a zero leading diagonal, when pivoted, then the Newton correction is exact.
        let (mut a, mut rhs, mut pivot) = ([0.0_f64, 1.0, 2.0, 3.0], [2.0, 8.0], [0.0; 2]);
        assert_eq!(solve(&mut a, &mut rhs, &mut pivot), Some(()));
        assert_eq!(rhs, [1.0, 2.0]);
    }

    #[test]
    fn stability_seed_forms_a_split() {
        // Given an unstable feed, recovering W from the distance gives an interior seed.
        use crate::{Component, Family, Mixture};
        let comps = [
            Component {
                tc: 190.564_f64,
                pc: 4.5992e6,
                omega: 0.011_42,
            },
            Component {
                tc: 425.125,
                pc: 3.796e6,
                omega: 0.201,
            },
        ];
        let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
        let z = [0.4, 0.6];
        let (mut work, mut trial) = ([0.0; 12], [0.0; 2]);
        let d = super::stability_test(&mix, &z, 300.0, 1e6, &mut work, &mut trial).unwrap();
        assert!(d < 0.0);
        let (mut u, mut seed) = ([0.0; 2], [0.0; 2]);
        super::initial(
            &mix,
            &z,
            (300.0, 1e6, d),
            &mut u,
            &mut seed,
            &mut work,
            &trial,
        )
        .unwrap();
        let (mut r, mut x, mut y) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        let f = super::evaluate(
            &mix,
            &z,
            (300.0, 1e6),
            &seed,
            &mut r,
            &mut work,
            &mut x,
            &mut y,
        )
        .unwrap();
        assert!(f.v > 0.0 && f.v < 1.0);
    }

    #[test]
    fn singular_newton_system() {
        // Given dependent equations, when solved, then substitution fallback is requested.
        let (mut a, mut rhs, mut pivot) = ([1.0_f64; 4], [1.0, 1.0], [0.0; 2]);
        assert_eq!(solve(&mut a, &mut rhs, &mut pivot), None);
    }
}
