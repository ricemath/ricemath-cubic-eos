//! Regular bubble/dew branches by local parameter continuation, without allocation.
//!
//! Derivation (no source text read): put `u_i = ln(y_i/x_i)`. On a bubble
//! branch `x = z/sum(z)`, `y_i = x_i exp(u_i)`; on a dew branch `y = z/sum(z)`,
//! `x_i = y_i exp(-u_i)`. Equal fugacities give
//! `F_i = u_i + ln phi_i(V) - ln phi_i(L) = 0`. The remaining equation is
//! `ln(sum(incipient amounts)) = 0`. Fugacity evaluation normalizes the
//! incipient amounts; at a solution their sum is one. Zero feed entries stay zero.
//! Existing saturation seeds are used first; if their substitution cap is hit,
//! existing Wilson estimates seed the same Newton equations instead.
//! Unknowns are `(u, ln T, ln P)`: n+1 equations define a one-dimensional curve.
//! Adding a fixed coordinate gives a square Newton system. Its tangent solves
//! `DF v = 0`, `v_k = 1`; orient it along the preceding tangent and select the
//! coordinate with largest absolute derivative. A predictor advances that
//! coordinate by `step`, and Newton corrects with that coordinate held fixed.
//! Thus temperature and pressure turning points need no special parameter switch.
//!
//! Forward differences use `sqrt(eps)*(1+|q_j|)`, balancing truncation and
//! rounding. Partial pivoting solves the dense system. Backtracking halves a
//! Newton correction until the max residual decreases. Failed predictors halve
//! the continuation step (at most the significand bit count). The residual
//! budget `4096 eps` matches the existing flash; 100 Newton steps bound work.
//! These are numerical controls, not fitted physical constants. Default maximum
//! log-coordinate displacement is 1/32. Scratch uses `(n+2)^2+8(n+2)+7n` entries.
//!
//! This API traces a requested finite segment of one regular branch. It does
//! not locate or cross a critical point, join branches, certify stability, or
//! compute global extrema. Summary indices mark maxima of the returned samples
//! only. A collapsed equal-phase solution is an error, never a critical marker.

use core::fmt;

use crate::error::{check_fractions, check_min_len, check_positive, value};
use crate::fugacity::{bubble_pressure, dew_pressure, ln_phi};
use crate::{Error, Float, MIX_WORK, Mixture, Phase, mixture_params, z_phase};

/// Which phase has the fixed feed composition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeBranch {
    /// Fixed liquid; the incipient phase is vapor.
    Bubble,
    /// Fixed vapor; the incipient phase is liquid.
    Dew,
}

/// Numerical controls for a finite regular branch segment.
#[derive(Clone, Copy, Debug)]
pub struct EnvelopeOptions<T> {
    /// Branch to trace.
    pub branch: EnvelopeBranch,
    /// Signed maximum log-coordinate predictor displacement; finite, nonzero, |step| <= 1.
    /// Positive initially increases temperature; subsequent tangents preserve orientation.
    pub step: T,
    /// Requested number of samples, including the seed; must be positive.
    pub points: usize,
}

impl<T: Float> Default for EnvelopeOptions<T> {
    fn default() -> Self {
        Self {
            branch: EnvelopeBranch::Bubble,
            step: T::ONE / T::from_f64(32.0),
            points: 64,
        }
    }
}

/// One converged point; incipient compositions are in the separate caller buffer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnvelopePoint<T> {
    /// Temperature in K.
    pub t: T,
    /// Pressure in Pa.
    pub p: T,
    /// Dimensionless liquid compressibility factor.
    pub z_liquid: T,
    /// Dimensionless vapor compressibility factor.
    pub z_vapor: T,
}

impl<T: Float> Default for EnvelopePoint<T> {
    fn default() -> Self {
        Self {
            t: T::ZERO,
            p: T::ZERO,
            z_liquid: T::ZERO,
            z_vapor: T::ZERO,
        }
    }
}

/// Indices refer only to the successfully returned samples, with first-on-tie selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvelopeSummary {
    /// Number of points written.
    pub written: usize,
    /// Sample index of the highest temperature, not a global curve maximum.
    pub max_temperature: usize,
    /// Sample index of the highest pressure, not a global curve maximum.
    pub max_pressure: usize,
}

/// A core error plus the number of fully committed points and incipient compositions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvelopeError {
    /// Input, capacity, or numerical failure. Capacity errors name the exhausted buffer.
    pub error: Error,
    /// Valid prefix of `out`; the first `written*n` incipient entries are also valid.
    pub written: usize,
}

impl fmt::Display for EnvelopeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} after {} envelope points", self.error, self.written)
    }
}

impl core::error::Error for EnvelopeError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.error)
    }
}

impl From<Error> for EnvelopeError {
    fn from(error: Error) -> Self {
        Self { error, written: 0 }
    }
}

struct Curve<'a, 'b, T> {
    mix: &'a Mixture<'b, T>,
    feed: &'a [T],
    sum: T,
    branch: EnvelopeBranch,
}

fn norm<T: Float>(r: &[T]) -> T {
    r.iter()
        .fold(T::ZERO, |a, b| if b.abs() > a { b.abs() } else { a })
}

impl<T: Float> Curve<'_, '_, T> {
    fn evaluate(&self, q: &[T], r: &mut [T], work: &mut [T]) -> Result<EnvelopePoint<T>, Error> {
        let n = self.feed.len();
        let missing = Error::NoValue {
            reason: "missing continuation coordinate",
        };
        let t = value(q.get(n).ok_or(missing)?.exp())?;
        let p = value(q.get(n + 1).ok_or(missing)?.exp())?;
        check_positive("t", t)?;
        check_positive("p", p)?;
        let (mw, rest) = work.split_at_mut(3 * n);
        let (other, rest) = rest.split_at_mut(n);
        let (pl, rest) = rest.split_at_mut(n);
        let (pv, _) = rest.split_at_mut(n);
        let mut sum = T::ZERO;
        for ((o, &z), &u) in other.iter_mut().zip(self.feed).zip(q) {
            *o = value(
                z / self.sum
                    * if self.branch == EnvelopeBranch::Bubble {
                        u.exp()
                    } else {
                        (-u).exp()
                    },
            )?;
            sum = sum + *o;
        }
        check_positive("incipient sum", sum)?;
        for o in other.iter_mut() {
            *o = *o / sum;
        }
        let (x, y) = if self.branch == EnvelopeBranch::Bubble {
            (self.feed, &*other)
        } else {
            (&*other, self.feed)
        };
        let l = mixture_params(self.mix, x, t, mw)?.reduced(t, p);
        let v = mixture_params(self.mix, y, t, mw)?.reduced(t, p);
        let zl = z_phase(self.mix.family(), l.a, l.b, Phase::Liquid)?;
        let zv = z_phase(self.mix.family(), v.a, v.b, Phase::Vapor)?;
        ln_phi(self.mix, x, t, p, zl, mw, pl)?;
        ln_phi(self.mix, y, t, p, zv, mw, pv)?;
        for (((ri, &u), &lp), &vp) in r.iter_mut().zip(q).zip(pl.iter()).zip(pv.iter()) {
            *ri = value(u + vp - lp)?;
        }
        if let Some(ri) = r.get_mut(n) {
            *ri = value(sum.ln())?;
        }
        if let Some(ri) = r.last_mut() {
            *ri = T::ZERO;
        }
        Ok(EnvelopePoint {
            t,
            p,
            z_liquid: zl,
            z_vapor: zv,
        })
    }

    fn seed(&self, t: T, q: &mut [T], work: &mut [T]) -> Result<(), Error> {
        let n = self.feed.len();
        let (scratch, other) = work.split_at_mut(6 * n);
        let p = if self.branch == EnvelopeBranch::Bubble {
            bubble_pressure(self.mix, self.feed, t, scratch, other)
        } else {
            dew_pressure(self.mix, self.feed, t, scratch, other)
        };
        let p = match p {
            Ok(p) => p,
            Err(Error::NoConvergence { .. }) => return self.wilson_seed(t, q),
            Err(error) => return Err(error),
        };
        let (mw, rest) = scratch.split_at_mut(3 * n);
        let (pl, pv) = rest.split_at_mut(n);
        let (x, y) = if self.branch == EnvelopeBranch::Bubble {
            (self.feed, &*other)
        } else {
            (&*other, self.feed)
        };
        let l = mixture_params(self.mix, x, t, mw)?.reduced(t, p);
        let v = mixture_params(self.mix, y, t, mw)?.reduced(t, p);
        let zl = z_phase(self.mix.family(), l.a, l.b, Phase::Liquid)?;
        let zv = z_phase(self.mix.family(), v.a, v.b, Phase::Vapor)?;
        ln_phi(self.mix, x, t, p, zl, mw, pl)?;
        ln_phi(self.mix, y, t, p, zv, mw, pv)?;
        for ((u, &lp), &vp) in q.iter_mut().zip(pl.iter()).zip(pv.iter()) {
            *u = lp - vp;
        }
        if let Some(v) = q.get_mut(n) {
            *v = t.ln();
        }
        if let Some(v) = q.get_mut(n + 1) {
            *v = p.ln();
        }
        Ok(())
    }

    fn wilson_seed(&self, t: T, q: &mut [T]) -> Result<(), Error> {
        let comps = self.mix.components();
        let p = if self.branch == EnvelopeBranch::Bubble {
            crate::wilson::wilson_bubble_pressure(comps, self.feed, t)?
        } else {
            crate::wilson::wilson_dew_pressure(comps, self.feed, t)?
        };
        for (u, c) in q.iter_mut().zip(comps) {
            *u = crate::wilson::wilson_ln_k(c, t, p)?;
        }
        if let Some(v) = q.get_mut(self.feed.len()) {
            *v = t.ln();
        }
        if let Some(v) = q.last_mut() {
            *v = p.ln();
        }
        Ok(())
    }
}

// Partial-pivot elimination; the pivot scratch avoids aliasing rows.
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
        let diag = *pivot.get(i)?;
        if diag == T::ZERO || !diag.is_finite() {
            return None;
        }
        let rhs = *b.get(i)?;
        for (r, bi) in a.chunks_exact_mut(n).zip(b.iter_mut()).skip(i + 1) {
            let ratio = *r.get(i)? / diag;
            for (v, &pi) in r.iter_mut().zip(pivot.iter()).skip(i) {
                *v = *v - ratio * pi;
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

struct Newton<'a, T> {
    matrix: &'a mut [T],
    r: &'a mut [T],
    trial: &'a mut [T],
    trial_r: &'a mut [T],
    delta: &'a mut [T],
    pivot: &'a mut [T],
    eval: &'a mut [T],
}

fn failed() -> Error {
    Error::NoConvergence {
        reason: "regular envelope continuation failed or reached a singular boundary",
    }
}

impl<T: Float> Newton<'_, T> {
    fn jacobian(&mut self, curve: &Curve<'_, '_, T>, q: &[T], coord: usize) -> Result<(), Error> {
        let m = q.len();
        for (j, &qj) in q.iter().enumerate() {
            self.trial.copy_from_slice(q);
            let h = T::EPSILON.sqrt() * (T::ONE + qj.abs());
            if let Some(v) = self.trial.get_mut(j) {
                *v = *v + h;
            }
            curve.evaluate(self.trial, self.trial_r, self.eval)?;
            for ((row, &ri), &ti) in self
                .matrix
                .chunks_exact_mut(m)
                .zip(self.r.iter())
                .zip(self.trial_r.iter())
                .take(m - 1)
            {
                if let Some(v) = row.get_mut(j) {
                    *v = (ti - ri) / h;
                }
            }
        }
        if let Some(row) = self.matrix.chunks_exact_mut(m).last() {
            row.fill(T::ZERO);
            if let Some(v) = row.get_mut(coord) {
                *v = T::ONE;
            }
        }
        Ok(())
    }

    fn correct(
        &mut self,
        curve: &Curve<'_, '_, T>,
        q: &mut [T],
        coord: usize,
        target: T,
    ) -> Result<(), Error> {
        let tol = T::from_f64(4096.0) * T::EPSILON;
        for _ in 0..100 {
            let point = curve.evaluate(q, self.r, self.eval)?;
            let constraint = q.get(coord).copied().ok_or_else(failed)? - target;
            if let Some(v) = self.r.last_mut() {
                *v = constraint;
            }
            let error = norm(self.r);
            if error <= tol {
                let (u, _) = q.split_at(curve.feed.len());
                if norm(u) <= T::EPSILON.sqrt().sqrt()
                    && (point.z_vapor - point.z_liquid).abs() <= T::EPSILON.sqrt()
                {
                    return Err(failed());
                }
                return Ok(());
            }
            self.jacobian(curve, q, coord)?;
            for (d, &r) in self.delta.iter_mut().zip(self.r.iter()) {
                *d = -r;
            }
            solve(self.matrix, self.delta, self.pivot).ok_or_else(failed)?;
            let mut scale = T::ONE;
            let accepted = loop {
                for ((v, &qj), &d) in self.trial.iter_mut().zip(q.iter()).zip(self.delta.iter()) {
                    *v = qj + scale * d;
                }
                if curve.evaluate(self.trial, self.trial_r, self.eval).is_ok() {
                    if let Some(v) = self.trial_r.last_mut() {
                        *v = self.trial.get(coord).copied().ok_or_else(failed)? - target;
                    }
                    if norm(self.trial_r) < error {
                        break true;
                    }
                }
                scale = scale * T::HALF;
                if scale <= T::EPSILON {
                    break false;
                }
            };
            if !accepted {
                return Err(failed());
            }
            q.copy_from_slice(self.trial);
        }
        Err(failed())
    }

    fn tangent(
        &mut self,
        curve: &Curve<'_, '_, T>,
        q: &[T],
        previous: &[T],
        coord: usize,
        tangent: &mut [T],
    ) -> Result<usize, Error> {
        curve.evaluate(q, self.r, self.eval)?;
        self.jacobian(curve, q, coord)?;
        tangent.fill(T::ZERO);
        if let Some(v) = tangent.last_mut() {
            *v = T::ONE;
        }
        solve(self.matrix, tangent, self.pivot).ok_or_else(failed)?;
        let dot = tangent
            .iter()
            .zip(previous)
            .fold(T::ZERO, |s, (&a, &b)| s + a * b);
        let scale = norm(tangent) * if dot < T::ZERO { -T::ONE } else { T::ONE };
        for v in tangent.iter_mut() {
            *v = *v / scale;
        }
        tangent
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| {
                a.abs()
                    .partial_cmp(&b.abs())
                    .unwrap_or(core::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i)
            .ok_or_else(failed)
    }
}

/// Traces as many regular bubble samples as fit in `out`, starting at `t` (K).
/// # Usage
/// See [`phase_envelope_with_options`] for input bounds, scratch size and units.
/// Uses a positive step of 1/32 and requests `out.len()` samples. Incipient vapor
/// compositions are written consecutively, n entries per point.
/// # Errors
/// See [`phase_envelope_with_options`]; errors preserve a valid prefix and its count.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::envelope::{phase_envelope, EnvelopePoint};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let mut points = [EnvelopePoint::default(); 4];
/// let s = phase_envelope(&mix, &[1.0], 140.0, &mut [0.0; 40],
///     &mut points, &mut [0.0; 4]).unwrap();
/// assert_eq!(s.written, 4);
/// ```
/// # See also
/// [`phase_envelope_with_options`] selects branch, direction and point count.
///
/// Further reading: [Phase diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # References
///
/// Method: `docs/methods/envelope.md#phase_envelope`.
/// - This crate derives the method; see the method page.
pub fn phase_envelope<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    work: &mut [T],
    out: &mut [EnvelopePoint<T>],
    incipient: &mut [T],
) -> Result<EnvelopeSummary, EnvelopeError> {
    let options = EnvelopeOptions {
        points: out.len(),
        ..EnvelopeOptions::default()
    };
    phase_envelope_with_options(mix, z, t, options, work, out, incipient)
}

/// Traces a finite regular bubble or dew segment using Newton continuation.
/// # Usage
/// `z`: n finite nonnegative amounts, finite positive sum; normalized internally.
/// `t`: finite positive seed temperature in K, in the existing bubble/dew solver's
/// convergence domain (pure components require t < tc). Pressure outputs are Pa;
/// compressibility and incipient compositions are dimensionless.
/// `options.step`: finite, nonzero, absolute value <= 1; `options.points` > 0.
/// Scratch needs `(n+2)^2+8(n+2)+7n` entries. Each point needs one `out` entry
/// and n consecutive `incipient` entries. Unused buffer suffixes are untouched.
/// For mixtures the seed requires distinct, positive feed support; zero entries
/// are retained, but inherit the seed solver's convergence restrictions.
/// # Errors
/// Input errors name `z`, `t`, `step`, `points`, or `work`, in that order.
/// An exhausted `out` or `incipient` buffer returns `InvalidInput` with the
/// exact number of committed points. Other core errors propagate with that count.
/// Singular tangents, equal-phase collapse or failed correction return
/// `NoConvergence`. No critical-point or global-maximum claim is made.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::envelope::{phase_envelope_with_options,
///     EnvelopeBranch, EnvelopeOptions, EnvelopePoint};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let options = EnvelopeOptions { branch: EnvelopeBranch::Dew,
///     points: 4, step: -1.0 / 32.0 };
/// let s = phase_envelope_with_options(&mix, &[1.0], 140.0, options,
///     &mut [0.0; 40], &mut [EnvelopePoint::default(); 4], &mut [0.0; 4]).unwrap();
/// assert_eq!(s.written, 4);
/// ```
/// # See also
/// [`phase_envelope`], [`bubble_pressure`] and [`dew_pressure`].
///
/// Further reading: [Phase diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # References
///
/// Method: `docs/methods/envelope.md#phase_envelope_with_options`.
/// - This crate derives the method; see the method page.
pub fn phase_envelope_with_options<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    options: EnvelopeOptions<T>,
    work: &mut [T],
    out: &mut [EnvelopePoint<T>],
    incipient: &mut [T],
) -> Result<EnvelopeSummary, EnvelopeError> {
    let n = mix.count();
    let sum = check_fractions("z", z, n)?;
    check_positive("t", t)?;
    if !options.step.is_finite() || options.step == T::ZERO || options.step.abs() > T::ONE {
        return Err(Error::InvalidInput {
            name: "step",
            reason: "must be finite, nonzero, with absolute value <= 1",
        }
        .into());
    }
    check_min_len("points", options.points, 1)?;
    let (_, size) = workspace_size(n)?;
    check_min_len("work", work.len(), size)?;
    let mut scratch = split_scratch(work, n)?;
    let curve = Curve {
        mix,
        feed: z,
        sum,
        branch: options.branch,
    };
    trace(
        &curve,
        t,
        options,
        &mut scratch.newton,
        (&mut *scratch.q, &mut *scratch.tangent, &mut *scratch.saved),
        (out, incipient),
        None,
    )
    .map(|(summary, _)| summary)
}

struct Scratch<'a, T> {
    newton: Newton<'a, T>,
    q: &'a mut [T],
    tangent: &'a mut [T],
    saved: &'a mut [T],
}

fn split_scratch<T: Float>(work: &mut [T], n: usize) -> Result<Scratch<'_, T>, Error> {
    let (m, size) = workspace_size(n)?;
    check_min_len("work", work.len(), size)?;
    let (work, _) = work.split_at_mut(size);
    let (matrix, rest) = work.split_at_mut(m * m);
    let (q, rest) = rest.split_at_mut(m);
    let (r, rest) = rest.split_at_mut(m);
    let (trial, rest) = rest.split_at_mut(m);
    let (trial_r, rest) = rest.split_at_mut(m);
    let (delta, rest) = rest.split_at_mut(m);
    let (pivot, rest) = rest.split_at_mut(m);
    let (tangent, rest) = rest.split_at_mut(m);
    let (saved, eval) = rest.split_at_mut(m);
    Ok(Scratch {
        newton: Newton {
            matrix,
            r,
            trial,
            trial_r,
            delta,
            pivot,
            eval,
        },
        q,
        tangent,
        saved,
    })
}

fn workspace_size(n: usize) -> Result<(usize, usize), Error> {
    let m = n.checked_add(2).ok_or_else(failed)?;
    let size = m
        .checked_mul(m)
        .and_then(|v| m.checked_mul(8).and_then(|w| v.checked_add(w)))
        .and_then(|v| n.checked_mul(7).and_then(|w| v.checked_add(w)))
        .ok_or_else(failed)?;
    Ok((m, size))
}

fn trace<T: Float>(
    curve: &Curve<'_, '_, T>,
    t: T,
    options: EnvelopeOptions<T>,
    solver: &mut Newton<'_, T>,
    vectors: (&mut [T], &mut [T], &mut [T]),
    outputs: (&mut [EnvelopePoint<T>], &mut [T]),
    target: Option<(T, T, T)>,
) -> Result<(EnvelopeSummary, bool), EnvelopeError> {
    let (q, tangent, saved) = vectors;
    let (out, incipient) = outputs;
    let n = curve.feed.len();
    let mut reached = false;
    let mut last_distance = None;
    let mut summary = EnvelopeSummary {
        written: 0,
        max_temperature: 0,
        max_pressure: 0,
    };
    let mut maxima = (T::ZERO, T::ZERO);
    let mut coord = n;
    tangent.fill(T::ZERO);
    if let Some(v) = tangent.get_mut(n) {
        *v = if options.step > T::ZERO {
            T::ONE
        } else {
            -T::ONE
        };
    }
    let mut step = options.step.abs();
    for index in 0..options.points {
        let result = append(
            curve,
            (t, index),
            solver,
            (q, tangent, saved),
            (&mut coord, &mut step),
            (out, incipient),
        );
        let point = match result {
            Ok(point) => point,
            Err(_)
                if last_distance
                    .is_some_and(|d| target.is_some_and(|c| d <= c.2 * T::from_f64(8.0))) =>
            {
                reached = true;
                break;
            }
            Err(error) => {
                return Err(EnvelopeError {
                    error,
                    written: summary.written,
                });
            }
        };
        if point.t > maxima.0 {
            maxima.0 = point.t;
            summary.max_temperature = index;
        }
        if point.p > maxima.1 {
            maxima.1 = point.p;
            summary.max_pressure = index;
        }
        summary.written += 1;
        if let Some((lt, lp, radius)) = target {
            let d = (point.t.ln() - lt).abs() + (point.p.ln() - lp).abs();
            last_distance = Some(d);
            if index > 0 && crossed(curve, incipient, index, n) {
                // The corrector stepped through the critical point: the sample is on the
                // other side, so it belongs to the other branch and is dropped.
                summary.written -= 1;
                reached = true;
                break;
            }
            if d <= radius * T::HALF && close_to_feed(curve, incipient, index, n, radius) {
                reached = true;
                break;
            }
        }
    }
    Ok((summary, reached))
}

// True when every incipient mole fraction moved from one side of the feed to the other.
fn crossed<T: Float>(curve: &Curve<'_, '_, T>, incipient: &[T], index: usize, n: usize) -> bool {
    let mut chunks = incipient.chunks_exact(n).skip(index - 1);
    let (Some(prev), Some(now)) = (chunks.next(), chunks.next()) else {
        return false;
    };
    curve
        .feed
        .iter()
        .zip(prev.iter().zip(now))
        .all(|(&f, (&a, &b))| (a - f / curve.sum) * (b - f / curve.sum) < T::ZERO)
}

// True when the incipient phase is within `radius` (relative) of the feed in every component.
fn close_to_feed<T: Float>(
    curve: &Curve<'_, '_, T>,
    incipient: &[T],
    index: usize,
    n: usize,
    radius: T,
) -> bool {
    incipient.chunks_exact(n).nth(index).is_some_and(|now| {
        curve.feed.iter().zip(now).all(|(&f, &o)| {
            let feed = f / curve.sum;
            (o - feed).abs() <= radius * feed
        })
    })
}

fn append<T: Float>(
    curve: &Curve<'_, '_, T>,
    ti: (T, usize),
    solver: &mut Newton<'_, T>,
    vectors: (&mut [T], &mut [T], &mut [T]),
    parameter: (&mut usize, &mut T),
    outputs: (&mut [EnvelopePoint<T>], &mut [T]),
) -> Result<EnvelopePoint<T>, Error> {
    let (t, index) = ti;
    let (q, tangent, saved) = vectors;
    let (coord, step) = parameter;
    let (out, incipient) = outputs;
    check_min_len("out", out.len(), index + 1)?;
    let n = curve.feed.len();
    // Division bounds the product before any output offset is formed.
    check_min_len("incipient", incipient.len() / n, index + 1)?;
    if index == 0 {
        curve.seed(t, q, solver.eval)?;
        let target = q.get(*coord).copied().ok_or_else(failed)?;
        solver.correct(curve, q, *coord, target)?;
    } else {
        saved.copy_from_slice(tangent);
        *coord = solver.tangent(curve, q, saved, *coord, tangent)?;
        saved.copy_from_slice(q);
        let mut corrected = false;
        for _ in 0..T::MANTISSA_DIGITS {
            for ((v, &base), &d) in q.iter_mut().zip(saved.iter()).zip(tangent.iter()) {
                *v = base + *step * d;
            }
            let target = q.get(*coord).copied().ok_or_else(failed)?;
            if target == saved.get(*coord).copied().ok_or_else(failed)? {
                break;
            }
            if solver.correct(curve, q, *coord, target).is_ok() {
                corrected = true;
                break;
            }
            *step = *step * T::HALF;
        }
        if !corrected {
            return Err(failed());
        }
    }
    let point = curve.evaluate(q, solver.r, solver.eval)?;
    let (_, rest) = solver.eval.split_at(3 * n);
    let (other, _) = rest.split_at(n);
    let dest = incipient
        .chunks_exact_mut(n)
        .nth(index)
        .ok_or_else(failed)?;
    dest.copy_from_slice(other);
    *out.get_mut(index).ok_or_else(failed)? = point;
    Ok(point)
}

/// The critical point of a mixture of fixed overall composition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CriticalPoint<T> {
    /// Critical temperature in K.
    pub t: T,
    /// Critical pressure in Pa.
    pub p: T,
    /// Total volume of one mole of feed in m^3/mol.
    pub v: T,
}

/// Work entries that [`critical_point`] and [`critical_point_from`] need for `n` components.
/// # Usage
/// Pass the component count; the result counts floating-point entries, not bytes.
/// Overflow returns `usize::MAX`.
/// # Examples
/// ```
/// use ricemath_cubic_eos::envelope::critical_work_size;
/// assert!(critical_work_size(2) >= 28);
/// ```
/// # See also
/// [`critical_point`].
///
/// Further reading: [Phase diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # References
///
/// Method: `docs/methods/envelope.md#critical_work_size`.
/// - This crate defines the method; see the method page.
#[must_use]
pub fn critical_work_size(n: usize) -> usize {
    n.saturating_mul(MIX_WORK + 7)
        .saturating_add(n.saturating_mul(n).saturating_mul(2))
}

fn at<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}

fn bigger<T: Float>(a: T, b: T) -> T {
    if b > a { b } else { a }
}

fn put<T: Float>(a: &mut [T], i: usize, v: T) {
    if let Some(s) = a.get_mut(i) {
        *s = v;
    }
}

struct CritWork<'a, T> {
    mw: &'a mut [T],
    z: &'a mut [T],
    nv: &'a mut [T],
    xs: &'a mut [T],
    m0: &'a mut [T],
    mp: &'a mut [T],
    mm: &'a mut [T],
    u: &'a mut [T],
    s: &'a mut [T],
    vecs: &'a mut [T],
}

fn split_critical<T: Float>(work: &mut [T], n: usize) -> Result<CritWork<'_, T>, Error> {
    check_min_len("work", work.len(), critical_work_size(n))?;
    let (mw, rest) = work.split_at_mut(MIX_WORK * n);
    let (z, rest) = rest.split_at_mut(n);
    let (nv, rest) = rest.split_at_mut(n);
    let (xs, rest) = rest.split_at_mut(n);
    let (m0, rest) = rest.split_at_mut(n);
    let (mp, rest) = rest.split_at_mut(n);
    let (mm, rest) = rest.split_at_mut(n);
    let (u, rest) = rest.split_at_mut(n);
    let (s, rest) = rest.split_at_mut(n * n);
    let (vecs, _) = rest.split_at_mut(n * n);
    Ok(CritWork {
        mw,
        z,
        nv,
        xs,
        m0,
        mp,
        mm,
        u,
        s,
        vecs,
    })
}

// ln(phi_i x_i P) at fixed total volume for the amounts `nv`; `state` is (t, volume).
fn chem<T: Float>(
    mix: &Mixture<'_, T>,
    nv: &[T],
    state: (T, T),
    scratch: (&mut [T], &mut [T]),
    out: &mut [T],
) -> Result<(), Error> {
    let (t, vol) = state;
    let (xs, mw) = scratch;
    let tot = nv.iter().fold(T::ZERO, |a, &b| a + b);
    for (x, &v) in xs.iter_mut().zip(nv) {
        *x = v / tot;
    }
    let vm = vol / tot;
    // The derivative form of ln_phi is valid off a pressure root. Choose Z = 1
    // and P = RT/v: ln(P) - ln(Z) is still ln(RT/v), including trial states
    // with negative EOS pressure. This avoids a singular pressure logarithm.
    let p = T::from_f64(crate::GAS_CONSTANT) * t / vm;
    ln_phi(mix, xs, t, p, T::ONE, mw, out)?;
    let lp = p.ln();
    for (o, &x) in out.iter_mut().zip(xs.iter()) {
        *o = value(*o + x.ln() + lp)?;
    }
    Ok(())
}

// Symmetric Jacobi rotations; `a` ends diagonal and the columns of `v` are eigenvectors.
fn jacobi<T: Float>(a: &mut [T], v: &mut [T], n: usize) {
    v.fill(T::ZERO);
    for i in 0..n {
        put(v, i * n + i, T::ONE);
    }
    for _ in 0..64 {
        let mut off = T::ZERO;
        for p in 0..n {
            for q in (p + 1)..n {
                off = off + at(a, p * n + q).abs();
            }
        }
        if off <= T::EPSILON * T::EPSILON {
            return;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                let apq = at(a, p * n + q);
                if apq == T::ZERO {
                    continue;
                }
                let theta = (at(a, q * n + q) - at(a, p * n + p)) / (apq + apq);
                let sign = if theta < T::ZERO { -T::ONE } else { T::ONE };
                let t = sign / (theta.abs() + (theta * theta + T::ONE).sqrt());
                let c = T::ONE / (t * t + T::ONE).sqrt();
                let s = t * c;
                for m in [&mut *a, &mut *v] {
                    for k in 0..n {
                        let (kp, kq) = (at(m, k * n + p), at(m, k * n + q));
                        put(m, k * n + p, c * kp - s * kq);
                        put(m, k * n + q, s * kp + c * kq);
                    }
                }
                for k in 0..n {
                    let (pk, qk) = (at(a, p * n + k), at(a, q * n + k));
                    put(a, p * n + k, c * pk - s * qk);
                    put(a, q * n + k, s * pk + c * qk);
                }
            }
        }
    }
}

// (smallest eigenvalue of the scaled Hessian of the Helmholtz energy, cubic form along its
// eigenvector) at the state (t, volume), for the normalized feed `w.z`.
fn critical_residuals<T: Float>(
    mix: &Mixture<'_, T>,
    state: (T, T),
    w: &mut CritWork<'_, T>,
) -> Result<(T, T), Error> {
    let n = w.z.len();
    let h0 = T::EPSILON.cbrt();
    for j in 0..n {
        let zj = at(w.z, j);
        let h = h0 * zj;
        w.nv.copy_from_slice(w.z);
        put(w.nv, j, zj + h);
        chem(mix, w.nv, state, (&mut *w.xs, &mut *w.mw), w.mp)?;
        put(w.nv, j, zj - h);
        chem(mix, w.nv, state, (&mut *w.xs, &mut *w.mw), w.mm)?;
        for i in 0..n {
            put(w.s, i * n + j, (at(w.mp, i) - at(w.mm, i)) / (h + h));
        }
    }
    for i in 0..n {
        for j in i..n {
            let avg = (at(w.s, i * n + j) + at(w.s, j * n + i)) * T::HALF;
            let v = avg * (at(w.z, i) * at(w.z, j)).sqrt();
            put(w.s, i * n + j, v);
            put(w.s, j * n + i, v);
        }
    }
    jacobi(w.s, w.vecs, n);
    let k = (0..n)
        .min_by(|&a, &b| {
            at(w.s, a * n + a)
                .partial_cmp(&at(w.s, b * n + b))
                .unwrap_or(core::cmp::Ordering::Equal)
        })
        .ok_or_else(failed)?;
    let lambda = at(w.s, k * n + k);
    let mut big = (T::ZERO, T::ONE);
    for i in 0..n {
        let u = at(w.vecs, i * n + k) * at(w.z, i).sqrt();
        put(w.u, i, u);
        let rel = (u / at(w.z, i)).abs();
        if rel > big.0 {
            big = (rel, if u < T::ZERO { -T::ONE } else { T::ONE });
        }
    }
    let scale = big.1 / big.0;
    for u in w.u.iter_mut() {
        *u = *u * scale;
    }
    let eps = T::EPSILON.sqrt().sqrt();
    for (sign, plus) in [(T::ONE, true), (-T::ONE, false)] {
        for ((v, &zi), &ui) in w.nv.iter_mut().zip(w.z.iter()).zip(w.u.iter()) {
            *v = zi + sign * eps * ui;
        }
        let dest = if plus { &mut *w.mp } else { &mut *w.mm };
        chem(mix, w.nv, state, (&mut *w.xs, &mut *w.mw), dest)?;
    }
    chem(mix, w.z, state, (&mut *w.xs, &mut *w.mw), w.m0)?;
    let mut cubic = T::ZERO;
    for i in 0..n {
        let second = at(w.mp, i) - (at(w.m0, i) + at(w.m0, i)) + at(w.mm, i);
        cubic = cubic + at(w.u, i) * second / (eps * eps);
    }
    Ok((value(lambda)?, value(cubic)?))
}

fn newton_critical<T: Float>(
    mix: &Mixture<'_, T>,
    x: &mut [T; 2],
    w: &mut CritWork<'_, T>,
) -> Result<(), Error> {
    let state = |x: &[T; 2]| (x[0].exp(), x[1].exp());
    let (mut f1, mut f2) = critical_residuals(mix, state(x), w)?;
    let floor = T::EPSILON.sqrt();
    let (s1, s2) = (bigger(f1.abs(), floor), bigger(f2.abs(), floor));
    let merit = |a: T, b: T| a.abs() / s1 + b.abs() / s2;
    let h = T::EPSILON.sqrt().sqrt();
    let tol = T::EPSILON.cbrt();
    let limit = T::from_f64(0.1);
    for _ in 0..200 {
        let (a1, a2) = critical_residuals(mix, state(&[x[0] + h, x[1]]), w)?;
        let (b1, b2) = critical_residuals(mix, state(&[x[0], x[1] + h]), w)?;
        let (j11, j12, j21, j22) = ((a1 - f1) / h, (b1 - f1) / h, (a2 - f2) / h, (b2 - f2) / h);
        let det = j11 * j22 - j12 * j21;
        if det == T::ZERO || !det.is_finite() {
            return Err(failed());
        }
        let mut d = [-(j22 * f1 - j12 * f2) / det, -(j11 * f2 - j21 * f1) / det];
        let size = bigger(d[0].abs(), d[1].abs());
        if !size.is_finite() {
            return Err(failed());
        }
        if size <= tol {
            x[0] = x[0] + d[0];
            x[1] = x[1] + d[1];
            return Ok(());
        }
        if size > limit {
            d = [d[0] * limit / size, d[1] * limit / size];
        }
        let mut scale = T::ONE;
        let mut accepted = false;
        for _ in 0..12 {
            let trial = [x[0] + scale * d[0], x[1] + scale * d[1]];
            if let Ok((g1, g2)) = critical_residuals(mix, state(&trial), w) {
                if merit(g1, g2) < merit(f1, f2) {
                    *x = trial;
                    (f1, f2) = (g1, g2);
                    accepted = true;
                    break;
                }
            }
            scale = scale * T::HALF;
        }
        if !accepted {
            return Err(failed());
        }
    }
    Err(failed())
}

/// Solves for the critical point of the feed `z` from a default guess.
/// # Usage
/// The guess is the weighted critical temperature of the components and `3.9 b` of the feed
/// for the volume. See [`critical_point_from`] for the method, units and errors.
/// # Errors
/// See [`critical_point_from`].
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::envelope::{critical_point, critical_work_size};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let cp = critical_point(&mix, &[1.0], &mut [0.0; 12]).unwrap();
/// assert!((cp.t - 190.6).abs() < 1e-3);
/// ```
/// # See also
/// [`critical_point_from`], [`full_phase_envelope`].
///
/// Further reading: [Phase diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # References
///
/// Method: `docs/methods/envelope.md#critical_point`.
/// - This crate derives the method; see the method page.
pub fn critical_point<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    work: &mut [T],
) -> Result<CriticalPoint<T>, Error> {
    let n = mix.count();
    let sum = check_fractions("z", z, n)?;
    check_min_len("work", work.len(), critical_work_size(n))?;
    let t0 = mix
        .components()
        .iter()
        .zip(z)
        .fold(T::ZERO, |a, (c, &zi)| a + c.tc * zi / sum);
    let b = mixture_params(mix, z, t0, work)?.b;
    critical_point_from(mix, z, (t0, T::from_f64(3.9) * b), work)
}

/// Solves for the critical point of the feed `z`, starting from `guess = (t, v)`.
/// # Usage
/// `z`: n finite positive amounts, normalized internally. `guess`: positive temperature in K
/// and positive volume of one mole of feed in m^3/mol. `work`: [`critical_work_size`] entries.
/// Results are K, Pa and m^3/mol.
/// Method (derived here, no source text read): with `mu_i = ln(phi_i x_i P)` at fixed
/// temperature and total volume, `Q_ij = d mu_i / d n_j` by central differences. The critical
/// point solves `lambda_min(S) = 0` for `S_ij = sqrt(z_i z_j) Q_ij`, and the cubic condition
/// `sum_i u_i d2 mu_i / de2 = 0` (second difference along `n + e u`) for the null direction `u`.
/// A damped two-variable Newton method on `(ln T, ln V)` with forward differences solves both.
/// Differences limit the accuracy to about `eps^(1/2)` relative.
/// # Errors
/// Input errors name `z`, `guess` or `work`; a failed iteration is `NoConvergence`.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::envelope::critical_point_from;
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let cp = critical_point_from(&mix, &[1.0], (200.0, 1.2e-4), &mut [0.0; 12]).unwrap();
/// assert!((cp.p - 4.6e6).abs() < 4.6e6 * 1e-5);
/// ```
/// # See also
/// [`critical_point`].
///
/// Further reading: [Phase diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # References
///
/// Method: `docs/methods/envelope.md#critical_point_from`.
/// - This crate derives the method; see the method page.
pub fn critical_point_from<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    guess: (T, T),
    work: &mut [T],
) -> Result<CriticalPoint<T>, Error> {
    let n = mix.count();
    let sum = check_fractions("z", z, n)?;
    if z.iter().any(|&v| v <= T::ZERO) {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "critical point needs positive amounts",
        });
    }
    check_positive("guess", guess.0)?;
    check_positive("guess", guess.1)?;
    let mut w = split_critical(work, n)?;
    for (d, &v) in w.z.iter_mut().zip(z) {
        *d = v / sum;
    }
    let mut x = [guess.0.ln(), guess.1.ln()];
    newton_critical(mix, &mut x, &mut w)?;
    let (t, v) = (x[0].exp(), x[1].exp());
    let p = crate::pressure(mix, w.z, t, v, w.mw)?;
    Ok(CriticalPoint { t, p, v })
}

/// Numerical controls for [`full_phase_envelope`].
#[derive(Clone, Copy, Debug)]
pub struct FullEnvelopeOptions<T> {
    /// Positive maximum log-coordinate displacement of each continuation step, at most 1.
    pub step: T,
    /// Maximum number of samples of each branch; must be positive.
    pub points: usize,
}

impl<T: Float> Default for FullEnvelopeOptions<T> {
    fn default() -> Self {
        Self {
            step: T::ONE / T::from_f64(32.0),
            points: 64,
        }
    }
}

/// Result of [`full_phase_envelope`]; sample order is bubble branch (rising temperature),
/// the critical point, then the dew branch from the critical point down to the seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FullEnvelopeSummary<T> {
    /// Number of points written.
    pub written: usize,
    /// Index of the critical point in `out`.
    pub critical_index: usize,
    /// The critical point.
    pub critical: CriticalPoint<T>,
    /// The point of highest temperature of the closed curve, refined between samples.
    pub max_temperature: EnvelopePoint<T>,
    /// The point of highest pressure of the closed curve, refined between samples.
    pub max_pressure: EnvelopePoint<T>,
}

/// Work entries that [`full_phase_envelope`] needs for `n` components.
/// # Usage
/// Pass the component count; the result counts floating-point entries, not bytes.
/// Overflow returns `usize::MAX`.
/// # Examples
/// ```
/// use ricemath_cubic_eos::envelope::full_envelope_work_size;
/// assert!(full_envelope_work_size(2) >= 28);
/// ```
/// # See also
/// [`full_phase_envelope`].
///
/// Further reading: [Phase diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # References
///
/// Method: `docs/methods/envelope.md#full_envelope_work_size`.
/// - This crate defines the method; see the method page.
#[must_use]
pub fn full_envelope_work_size(n: usize) -> usize {
    let env = workspace_size(n).map_or(usize::MAX, |(_, size)| size);
    let crit = critical_work_size(n);
    if env > crit { env } else { crit }
}

fn rebuild_q<T: Float>(
    curve: &Curve<'_, '_, T>,
    point: &EnvelopePoint<T>,
    incipient: &[T],
    q: &mut [T],
) {
    let n = curve.feed.len();
    for (i, (&f, &o)) in curve.feed.iter().zip(incipient).enumerate() {
        let feed = f / curve.sum;
        let u = if curve.branch == EnvelopeBranch::Bubble {
            (o / feed).ln()
        } else {
            (feed / o).ln()
        };
        put(q, i, u);
    }
    put(q, n, point.t.ln());
    put(q, n + 1, point.p.ln());
}

fn probe<T: Float>(
    curve: &Curve<'_, '_, T>,
    solver: &mut Newton<'_, T>,
    vectors: (&mut [T], &mut [T]),
    coord: usize,
    target: T,
) -> Result<T, Error> {
    let (q, best) = vectors;
    let n = curve.feed.len();
    q.copy_from_slice(best);
    put(q, coord, target);
    solver.correct(curve, q, coord, target)?;
    best.copy_from_slice(q);
    Ok(at(q, if coord == n + 1 { n } else { n + 1 }))
}

// Golden-section maximum of the other log coordinate along the branch, with `coord` the
// parameter. `best` holds the converged state of a neighbouring sample on entry.
fn refine_extreme<T: Float>(
    curve: &Curve<'_, '_, T>,
    solver: &mut Newton<'_, T>,
    vectors: (&mut [T], &mut [T]),
    coord: usize,
    bracket: (T, T),
) -> Result<EnvelopePoint<T>, Error> {
    let (q, best) = vectors;
    let phi = T::from_f64(0.618_033_988_749_894_9);
    let (mut a, mut b) = bracket;
    let mut c = b - phi * (b - a);
    let mut d = a + phi * (b - a);
    let mut fc = probe(curve, solver, (&mut *q, &mut *best), coord, c)?;
    let mut fd = probe(curve, solver, (&mut *q, &mut *best), coord, d)?;
    for _ in 0..80 {
        if fc > fd {
            b = d;
            d = c;
            fd = fc;
            c = b - phi * (b - a);
            fc = probe(curve, solver, (&mut *q, &mut *best), coord, c)?;
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + phi * (b - a);
            fd = probe(curve, solver, (&mut *q, &mut *best), coord, d)?;
        }
    }
    probe(
        curve,
        solver,
        (&mut *q, &mut *best),
        coord,
        (a + b) * T::HALF,
    )?;
    curve.evaluate(q, solver.r, solver.eval)
}

fn too_short(name: &'static str, written: usize) -> EnvelopeError {
    EnvelopeError {
        error: Error::InvalidInput {
            name,
            reason: "too short for two branches and the critical point",
        },
        written,
    }
}

/// Traces the bubble and dew branches to the critical point and joins them.
/// # Usage
/// `z`: n finite positive amounts. `t`: positive seed temperature in K below the critical
/// temperature, where [`phase_envelope_with_options`] converges for both branches.
/// `work`: [`full_envelope_work_size`] entries. `out` and `incipient` (n entries per point)
/// need `2 * options.points + 1` points. Order: bubble samples, the critical point (found by
/// [`critical_point`]; both phases equal the feed, `incipient` is the feed), then dew
/// samples from the critical point down to the seed. A branch stops when a sample lies
/// within one `options.step` (sum of absolute log distances in T and P) of the critical
/// point, or when the corrector fails within eight steps of it, where the regular system is
/// singular. The summary holds the true highest temperature and pressure of the curve: the
/// sample maxima are refined between their neighbours by golden-section search on the
/// branch, so they do not depend on the sampling step.
/// # Errors
/// Input errors name `z`, `t`, `step`, `points`, `work`, `out` or `incipient`. A branch that
/// does not reach the critical point in `points` samples gives `NoConvergence`.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::envelope::{full_envelope_work_size, full_phase_envelope,
///     EnvelopePoint, FullEnvelopeOptions};
/// let c = [Component { tc: 190.56_f64, pc: 4.5992e6, omega: 0.0114 },
///     Component { tc: 425.125, pc: 3.796e6, omega: 0.201 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let mut points = [EnvelopePoint::default(); 801];
/// let mut inc = [0.0; 1602];
/// let mut work = [0.0; 200];
/// let s = full_phase_envelope(&mix, &[0.4, 0.6], 250.0,
///     FullEnvelopeOptions { points: 400, ..FullEnvelopeOptions::default() },
///     &mut work, &mut points, &mut inc).unwrap();
/// assert!(s.max_temperature.t >= s.critical.t);
/// ```
/// # See also
/// [`critical_point`], [`phase_envelope_with_options`].
///
/// Further reading: [Phase diagram](https://en.wikipedia.org/wiki/Phase_diagram).
///
/// # References
///
/// Method: `docs/methods/envelope.md#full_phase_envelope`.
/// - This crate derives the method; see the method page.
pub fn full_phase_envelope<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    options: FullEnvelopeOptions<T>,
    work: &mut [T],
    out: &mut [EnvelopePoint<T>],
    incipient: &mut [T],
) -> Result<FullEnvelopeSummary<T>, EnvelopeError> {
    let n = mix.count();
    let sum = check_fractions("z", z, n)?;
    check_positive("t", t)?;
    if !options.step.is_finite() || options.step <= T::ZERO || options.step > T::ONE {
        return Err(Error::InvalidInput {
            name: "step",
            reason: "must be finite, positive and at most 1",
        }
        .into());
    }
    check_min_len("points", options.points, 1)?;
    check_min_len("work", work.len(), full_envelope_work_size(n))?;
    let need = options
        .points
        .checked_mul(2)
        .and_then(|v| v.checked_add(1))
        .ok_or_else(failed)?;
    check_min_len("out", out.len(), need)?;
    check_min_len("incipient", incipient.len() / n, need)?;
    let cp = critical_point(mix, z, work)?;
    let target = Some((cp.t.ln(), cp.p.ln(), options.step));
    let mut scratch = split_scratch(work, n)?;
    let mut ends = [0_usize; 2];
    let mut base = 0;
    for (k, branch) in [EnvelopeBranch::Bubble, EnvelopeBranch::Dew]
        .into_iter()
        .enumerate()
    {
        let curve = Curve {
            mix,
            feed: z,
            sum,
            branch,
        };
        let opts = EnvelopeOptions {
            branch,
            step: options.step,
            points: options.points,
        };
        let (_, rest) = out.split_at_mut(base);
        let (_, inc_rest) = incipient.split_at_mut(base * n);
        let (summary, reached) = trace(
            &curve,
            t,
            opts,
            &mut scratch.newton,
            (&mut *scratch.q, &mut *scratch.tangent, &mut *scratch.saved),
            (rest, inc_rest),
            target,
        )?;
        if !reached {
            return Err(EnvelopeError {
                error: Error::NoConvergence {
                    reason: "a branch did not reach the critical point within points",
                },
                written: summary.written,
            });
        }
        if let Some(e) = ends.get_mut(k) {
            *e = summary.written;
        }
        base += summary.written;
        if k == 0 {
            base += 1;
        }
    }
    let (nb, nd) = (at_usize(&ends, 0), at_usize(&ends, 1));
    let total = join_branches(cp, (nb, nd), z, out, incipient)?;
    envelope_extrema(mix, z, cp, (nb, total), out, incipient, &mut scratch)
}

fn join_branches<T: Float>(
    cp: CriticalPoint<T>,
    counts: (usize, usize),
    z: &[T],
    out: &mut [EnvelopePoint<T>],
    incipient: &mut [T],
) -> Result<usize, EnvelopeError> {
    let (nb, nd) = counts;
    let n = z.len();
    let sum = z.iter().copied().fold(T::ZERO, |a, b| a + b);
    let total = nb + 1 + nd;
    // The dew samples were written away from the critical point; put the critical point
    // between the branches by reversing the dew block and writing the critical point first.
    let (_, dew_out) = out.split_at_mut(nb + 1);
    let (_, dew_inc) = incipient.split_at_mut((nb + 1) * n);
    dew_out
        .get_mut(..nd)
        .ok_or_else(|| too_short("out", 0))?
        .reverse();
    for i in 0..nd / 2 {
        for k in 0..n {
            dew_inc.swap(i * n + k, (nd - 1 - i) * n + k);
        }
    }
    let rt = T::from_f64(crate::GAS_CONSTANT) * cp.t;
    let zc = cp.p * cp.v / rt;
    *out.get_mut(nb).ok_or_else(|| too_short("out", 0))? = EnvelopePoint {
        t: cp.t,
        p: cp.p,
        z_liquid: zc,
        z_vapor: zc,
    };
    let dest = incipient
        .chunks_exact_mut(n)
        .nth(nb)
        .ok_or_else(|| too_short("incipient", 0))?;
    for (d, &f) in dest.iter_mut().zip(z) {
        *d = f / sum;
    }
    Ok(total)
}

fn envelope_extrema<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    cp: CriticalPoint<T>,
    counts: (usize, usize),
    out: &[EnvelopePoint<T>],
    incipient: &[T],
    scratch: &mut Scratch<'_, T>,
) -> Result<FullEnvelopeSummary<T>, EnvelopeError> {
    let (nb, total) = counts;
    let n = z.len();
    let sum = z.iter().copied().fold(T::ZERO, |a, b| a + b);
    let wrap = |error: Error| EnvelopeError {
        error,
        written: total,
    };
    let mut best = (0_usize, 0_usize);
    for (i, point) in out.iter().take(total).enumerate() {
        if point.t > out.get(best.0).map_or(T::ZERO, |b| b.t) {
            best.0 = i;
        }
        if point.p > out.get(best.1).map_or(T::ZERO, |b| b.p) {
            best.1 = i;
        }
    }
    let mut result = [out.get(best.0).copied().unwrap_or_default(); 2];
    if let Some(r) = result.get_mut(1) {
        *r = out.get(best.1).copied().unwrap_or_default();
    }
    for (slot, &(k, coord)) in [(best.0, n + 1), (best.1, n)].iter().enumerate() {
        let (branch, lo, hi) = if k < nb {
            (EnvelopeBranch::Bubble, 1, nb.saturating_sub(2))
        } else {
            (EnvelopeBranch::Dew, nb + 2, total.saturating_sub(2))
        };
        if k < lo || k > hi || k == nb {
            continue;
        }
        let curve = Curve {
            mix,
            feed: z,
            sum,
            branch,
        };
        let chunk = |i: usize| incipient.chunks_exact(n).nth(i).unwrap_or(&[]);
        let point_at = |i: usize| out.get(i).copied().unwrap_or_default();
        rebuild_q(&curve, &point_at(k), chunk(k), &mut *scratch.saved);
        let coordinate = |i: usize| {
            let p = point_at(i);
            if coord == n + 1 { p.p.ln() } else { p.t.ln() }
        };
        let (c0, c1) = (coordinate(k - 1), coordinate(k + 1));
        let bracket = if c0 < c1 { (c0, c1) } else { (c1, c0) };
        let refined = refine_extreme(
            &curve,
            &mut scratch.newton,
            (&mut *scratch.q, &mut *scratch.saved),
            coord,
            bracket,
        )
        .map_err(wrap)?;
        let sample = point_at(k);
        let better = if slot == 0 {
            refined.t > sample.t
        } else {
            refined.p > sample.p
        };
        if better {
            if let Some(r) = result.get_mut(slot) {
                *r = refined;
            }
        }
    }
    Ok(FullEnvelopeSummary {
        written: total,
        critical_index: nb,
        critical: cp,
        max_temperature: result.first().copied().unwrap_or_default(),
        max_pressure: result.get(1).copied().unwrap_or_default(),
    })
}

fn at_usize(a: &[usize], i: usize) -> usize {
    a.get(i).copied().unwrap_or(0)
}

#[rustfmt::skip]
#[path = "generated/envelope.rs"]
mod forms;
pub use forms::*;
