//! C adapters of the PH and PS flash, the critical point and the phase envelope.
//!
//! Every adapter stages its results in stack storage and copies them to the caller
//! only on success, so an error leaves all caller outputs unchanged.
use super::adapters::with_mixture;
use super::{Fail, Float, RmCubiceosFlash, RmCubiceosMixture, flash_of};
use ricemath_cubic_eos::Mixture;
use ricemath_cubic_eos::envelope::{
    self, EnvelopeBranch, EnvelopeError, EnvelopeOptions, EnvelopePoint, FullEnvelopeOptions,
};
use ricemath_cubic_eos::flash_energy::{self, EnergyFlashInput, IdealGasCp};
use ricemath_cubic_eos::{Error, FLASH_WORK, MIX_WORK};

/// Largest component count of the C interface.
const MAX_N: usize = 64;
/// Largest number of envelope points that one call can stage.
pub(super) const MAX_POINTS: usize = 1024;
/// Largest number of incipient composition entries that one call can stage.
pub(super) const MAX_INCIPIENT: usize = 8192;
/// Reals per envelope point in the caller buffer: `t`, `p`, `z_liquid` and `z_vapor`.
const POINT_REALS: usize = 4;
/// Scratch entries for the critical point and the envelope of the largest mixture.
const WORK: usize = MAX_N * (MIX_WORK + 7) + 2 * MAX_N * MAX_N;

fn bad(name: &'static str, reason: &'static str) -> Fail {
    Fail::At(1, name, reason)
}

fn envelope_fail(e: EnvelopeError) -> Fail {
    Fail::Core(e.error)
}

/// Reads `len` items at `p`; the export contract makes `p` valid for them.
unsafe fn read<'a, T>(p: *const T, len: usize) -> &'a [T] {
    // SAFETY: the caller guarantees `p` is valid for `len` reads for the lifetime `'a`.
    unsafe { core::slice::from_raw_parts(p, len) }
}

/// Copies `src` to `dst`; the export contract makes `dst` valid for `src.len()` writes.
unsafe fn write_all<T: Copy>(dst: *mut T, src: &[T]) {
    // SAFETY: the caller guarantees `dst` is valid for `src.len()` writes and does not overlap `src`.
    unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len()) };
}

/// Builds one ideal-gas model per component from the caller arrays and runs `f` on them.
fn with_ideal<T: Float, R>(
    n: usize,
    coefficients: &[T],
    reference: &[T],
    f: impl FnOnce(&[IdealGasCp<'_, T>]) -> Result<R, Fail>,
) -> Result<R, Fail> {
    if n == 0 || coefficients.len() < n || coefficients.len() % n != 0 {
        return Err(bad(
            "coefficients",
            "the length is not a positive multiple of n",
        ));
    }
    if reference.len() != 4 * n {
        return Err(bad("reference", "the length is not 4 n"));
    }
    let k = coefficients.len() / n;
    let empty: &[T] = &[];
    let blank = IdealGasCp {
        coefficients: empty,
        t_ref: T::ZERO,
        p_ref: T::ZERO,
        h_ref: T::ZERO,
        s_ref: T::ZERO,
    };
    let mut models = [blank; MAX_N];
    for ((model, row), r) in models
        .iter_mut()
        .zip(coefficients.chunks_exact(k))
        .zip(reference.chunks_exact(4))
    {
        let mut it = r.iter().copied();
        let (Some(t_ref), Some(p_ref), Some(h_ref), Some(s_ref)) =
            (it.next(), it.next(), it.next(), it.next())
        else {
            return Err(bad("reference", "the length is not 4 n"));
        };
        *model = IdealGasCp {
            coefficients: row,
            t_ref,
            p_ref,
            h_ref,
            s_ref,
        };
    }
    models
        .get(..n)
        .ok_or_else(|| bad("coefficients", "has more than 64 components"))
        .and_then(f)
}

type Real<T> = (*const T, usize);

unsafe fn energy<T: Float>(
    ph: bool,
    mixture: *const RmCubiceosMixture<T>,
    (z, z_len): Real<T>,
    cp: (Real<T>, Real<T>),
    limits: (T, T, T, T),
    (x, y, xy_len): (*mut T, *mut T, usize),
    (t_out, out): (*mut T, *mut RmCubiceosFlash<T>),
) -> Result<(), Fail> {
    let (p, target, t_min, t_max) = limits;
    // SAFETY: the export contract makes each array valid for its stated length.
    let feed = unsafe { read(z, z_len) };
    // SAFETY: as above.
    let coefficients = unsafe { read(cp.0.0, cp.0.1) };
    // SAFETY: as above.
    let reference = unsafe { read(cp.1.0, cp.1.1) };
    let (mut xs, mut ys) = ([T::ZERO; MAX_N], [T::ZERO; MAX_N]);
    let mut result = None;
    let solve = |m: &Mixture<'_, T>| {
        with_ideal(m.count(), coefficients, reference, |ideal| {
            let take = xy_len.min(MAX_N);
            let (Some(xb), Some(yb)) = (xs.get_mut(..take), ys.get_mut(..take)) else {
                return Err(bad("x", "the buffer is not valid"));
            };
            let input = EnergyFlashInput {
                p,
                target,
                t_min,
                t_max,
            };
            let mut work = [T::ZERO; FLASH_WORK * MAX_N];
            let r = if ph {
                flash_energy::ph_flash(m, feed, ideal, input, &mut work, xb, yb)
            } else {
                flash_energy::ps_flash(m, feed, ideal, input, &mut work, xb, yb)
            }?;
            result = Some((r, m.count()));
            Ok(())
        })
    };
    // SAFETY: the export contract makes the mixture descriptor valid.
    unsafe { with_mixture(mixture, solve)? };
    let Some((r, n)) = result else {
        return Err(bad("mixture", "no result"));
    };
    // SAFETY: `x`, `y`, `t_out` and `out` are valid for writes of n, n, 1 and 1 items.
    unsafe { write_all(x, xs.get(..n).unwrap_or(&[])) };
    // SAFETY: as above.
    unsafe { write_all(y, ys.get(..n).unwrap_or(&[])) };
    // SAFETY: as above.
    unsafe { write_all(t_out, &[r.t]) };
    // SAFETY: as above.
    unsafe { write_all(out, &[flash_of(&r.flash)]) };
    Ok(())
}

pub(super) unsafe fn a_ph_flash<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    cp: (Real<T>, Real<T>),
    limits: (T, T, T, T),
    xy: (*mut T, *mut T, usize),
    outs: (*mut T, *mut RmCubiceosFlash<T>),
) -> Result<(), Fail> {
    // SAFETY: the export contract.
    unsafe { energy(true, mixture, z, cp, limits, xy, outs) }
}

pub(super) unsafe fn a_ps_flash<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    cp: (Real<T>, Real<T>),
    limits: (T, T, T, T),
    xy: (*mut T, *mut T, usize),
    outs: (*mut T, *mut RmCubiceosFlash<T>),
) -> Result<(), Fail> {
    // SAFETY: the export contract.
    unsafe { energy(false, mixture, z, cp, limits, xy, outs) }
}

/// Runs a critical-point solver on a mixture and writes `t`, `p`, `v` to `out`.
unsafe fn critical<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    (z, z_len): Real<T>,
    guess: Option<(T, T)>,
    out: *mut T,
) -> Result<(), Fail> {
    // SAFETY: `z` is valid for `z_len` reads.
    let feed = unsafe { read(z, z_len) };
    let mut result = [T::ZERO; 3];
    let solve = |m: &Mixture<'_, T>| {
        let mut work = [T::ZERO; WORK];
        let c = match guess {
            Some(g) => envelope::critical_point_from(m, feed, g, &mut work)?,
            None => envelope::critical_point(m, feed, &mut work)?,
        };
        result = [c.t, c.p, c.v];
        Ok(())
    };
    // SAFETY: the export contract makes the mixture descriptor valid.
    unsafe { with_mixture(mixture, solve)? };
    // SAFETY: `out` is valid for 3 writes.
    unsafe { write_all(out, &result) };
    Ok(())
}

pub(super) unsafe fn a_critical_point<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    out: *mut T,
) -> Result<(), Fail> {
    // SAFETY: the export contract.
    unsafe { critical(mixture, z, None, out) }
}

pub(super) unsafe fn a_critical_point_from<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    guess: (T, T),
    out: *mut T,
) -> Result<(), Fail> {
    // SAFETY: the export contract.
    unsafe { critical(mixture, z, Some(guess), out) }
}

/// The staged envelope arrays.
struct Stage<T> {
    points: [EnvelopePoint<T>; MAX_POINTS],
    incipient: [T; MAX_INCIPIENT],
}

/// Checks the staging limits for `count` points of `n` components.
fn capacity(n: usize, count: usize) -> Result<(), Fail> {
    if count == 0 {
        return Err(bad("points", "must be positive"));
    }
    if count > MAX_POINTS {
        return Err(bad("points", "more than 1024 points"));
    }
    if count.saturating_mul(n) > MAX_INCIPIENT {
        return Err(bad("incipient", "more than 8192 composition entries"));
    }
    Ok(())
}

/// Copies `written` staged points and their compositions to the caller.
unsafe fn deliver<T: Float>(
    s: &Stage<T>,
    written: usize,
    n: usize,
    (points, incipient): (*mut T, *mut T),
) {
    for (i, p) in s.points.iter().take(written).enumerate() {
        // SAFETY: the caller buffer has room for `written` points, checked by the core.
        let dst = unsafe { points.add(i * POINT_REALS) };
        // SAFETY: `dst` addresses 4 writable entries of that room.
        unsafe { write_all(dst, &[p.t, p.p, p.z_liquid, p.z_vapor]) };
    }
    // SAFETY: the caller buffer has room for `written * n` entries, checked by the core.
    unsafe { write_all(incipient, s.incipient.get(..written * n).unwrap_or(&[])) };
}

/// The request of one envelope call; `branch` is used by the options form only.
struct Request<T> {
    n_points: usize,
    lengths: (usize, usize),
    branch: i32,
    step: T,
}

/// Buffers and summary outputs of one envelope call.
struct Outputs<T> {
    buffers: (*mut T, *mut T),
    sizes: *mut usize,
    values: *mut T,
}

/// What a traced envelope reports: sizes and, for the full envelope, 11 real values.
struct Report<T> {
    written: usize,
    sizes: [usize; 3],
    values: [T; 11],
}

fn run_envelope<T: Float>(
    m: &Mixture<'_, T>,
    feed: &[T],
    t: T,
    r: &Request<T>,
    full: bool,
    s: &mut Stage<T>,
) -> Result<Report<T>, Fail> {
    let mut work = [T::ZERO; WORK];
    let np = (r.lengths.0 / POINT_REALS).min(MAX_POINTS);
    let ni = r.lengths.1.min(MAX_INCIPIENT);
    let (Some(pb), Some(ib)) = (s.points.get_mut(..np), s.incipient.get_mut(..ni)) else {
        return Err(bad("points", "the buffer is not valid"));
    };
    let mut report = Report {
        written: 0,
        sizes: [0; 3],
        values: [T::ZERO; 11],
    };
    if full {
        capacity(m.count(), r.n_points.saturating_mul(2).saturating_add(1))?;
        let o = FullEnvelopeOptions {
            step: r.step,
            points: r.n_points,
        };
        let f = envelope::full_phase_envelope(m, feed, t, o, &mut work, pb, ib)
            .map_err(envelope_fail)?;
        let (c, a, b) = (f.critical, f.max_temperature, f.max_pressure);
        report.written = f.written;
        report.sizes = [f.written, f.critical_index, 0];
        report.values = [
            c.t, c.p, c.v, a.t, a.p, a.z_liquid, a.z_vapor, b.t, b.p, b.z_liquid, b.z_vapor,
        ];
    } else {
        capacity(m.count(), r.n_points)?;
        let branch = match r.branch {
            0 => EnvelopeBranch::Bubble,
            1 => EnvelopeBranch::Dew,
            _ => return Err(bad("branch", "the code is not 0 or 1")),
        };
        let o = EnvelopeOptions {
            branch,
            step: r.step,
            points: r.n_points,
        };
        let f = envelope::phase_envelope_with_options(m, feed, t, o, &mut work, pb, ib)
            .map_err(envelope_fail)?;
        report.written = f.written;
        report.sizes = [f.written, f.max_temperature, f.max_pressure];
    }
    Ok(report)
}

unsafe fn trace<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    (z, z_len): Real<T>,
    t: T,
    (r, full): (&Request<T>, bool),
    o: &Outputs<T>,
) -> Result<(), Fail> {
    // SAFETY: `z` is valid for `z_len` reads.
    let feed = unsafe { read(z, z_len) };
    let mut stage = Stage {
        points: [EnvelopePoint::default(); MAX_POINTS],
        incipient: [T::ZERO; MAX_INCIPIENT],
    };
    let mut report = None;
    let go = |m: &Mixture<'_, T>| {
        report = Some((run_envelope(m, feed, t, r, full, &mut stage)?, m.count()));
        Ok(())
    };
    // SAFETY: the export contract makes the mixture descriptor valid.
    unsafe { with_mixture(mixture, go)? };
    let Some((report, n)) = report else {
        return Err(bad("mixture", "no result"));
    };
    // SAFETY: the buffers have room for the written points, checked by the core.
    unsafe { deliver(&stage, report.written, n, o.buffers) };
    let count = if full { 2 } else { 3 };
    // SAFETY: `sizes` is valid for 2 (full) or 3 writes.
    unsafe { write_all(o.sizes, report.sizes.get(..count).unwrap_or(&[])) };
    if full {
        // SAFETY: `values` is valid for 11 writes.
        unsafe { write_all(o.values, &report.values) };
    }
    Ok(())
}

pub(super) unsafe fn a_phase_envelope<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    t: T,
    (points, points_len): (*mut T, usize),
    (incipient, incipient_len): (*mut T, usize),
    sizes: *mut usize,
) -> Result<(), Fail> {
    let n_points = points_len / POINT_REALS;
    if n_points > MAX_POINTS {
        return Err(bad("points_len", "more than 1024 points"));
    }
    let r = Request {
        n_points,
        lengths: (points_len, incipient_len),
        branch: 0,
        step: T::ONE / T::from_f64(32.0),
    };
    let o = Outputs {
        buffers: (points, incipient),
        sizes,
        values: core::ptr::null_mut(),
    };
    // SAFETY: the export contract.
    unsafe { trace(mixture, z, t, (&r, false), &o) }
}

pub(super) unsafe fn a_phase_envelope_with_options<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    t: T,
    (branch, step, n_points): (i32, T, usize),
    (points, points_len): (*mut T, usize),
    (incipient, incipient_len): (*mut T, usize),
    sizes: *mut usize,
) -> Result<(), Fail> {
    let r = Request {
        n_points,
        lengths: (points_len, incipient_len),
        branch,
        step,
    };
    let o = Outputs {
        buffers: (points, incipient),
        sizes,
        values: core::ptr::null_mut(),
    };
    // SAFETY: the export contract.
    unsafe { trace(mixture, z, t, (&r, false), &o) }
}

pub(super) unsafe fn a_full_phase_envelope<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    t: T,
    (step, n_points): (T, usize),
    (points, points_len): (*mut T, usize),
    (incipient, incipient_len): (*mut T, usize),
    (sizes, values): (*mut usize, *mut T),
) -> Result<(), Fail> {
    let r = Request {
        n_points,
        lengths: (points_len, incipient_len),
        branch: 0,
        step,
    };
    let o = Outputs {
        buffers: (points, incipient),
        sizes,
        values,
    };
    // SAFETY: the export contract.
    unsafe { trace(mixture, z, t, (&r, true), &o) }
}

/// Buffer lengths (reals) of an envelope of `count` points: points, then incipient.
pub(crate) fn envelope_lengths(n: usize, count: usize) -> Result<[usize; 2], Fail> {
    if n == 0 || n > MAX_N {
        return Err(Fail::Core(Error::InvalidInput {
            name: "n",
            reason: "need 1 to 64 components",
        }));
    }
    capacity(n, count)?;
    Ok([count * POINT_REALS, count * n])
}
