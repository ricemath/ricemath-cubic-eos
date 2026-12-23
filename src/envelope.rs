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
use crate::{Error, Float, Mixture, Phase, mixture_params, z_phase};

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
    stop: Option<(T, T, T)>,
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
            Err(_) if last_distance.is_some_and(|d| stop.is_some_and(|c| d <= c.2 * T::from_f64(8.0))) => {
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
        if let Some((lt, lp, radius)) = stop {
            let d = (point.t.ln() - lt).abs() + (point.p.ln() - lp).abs();
            last_distance = Some(d);
            if index > 0 && d <= radius {
                reached = true;
                break;
            }
        }
    }
    Ok((summary, reached))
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
