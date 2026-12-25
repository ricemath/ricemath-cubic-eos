//! C adapters of the PH and PS flash, the critical point and the phase envelope.
//!
//! Every adapter stages its results in stack storage and copies them to the caller
//! only on success, so an error leaves all caller outputs unchanged.
use super::adapters::with_mixture;
use super::{Fail, Float, RmCubiceosFlash, RmCubiceosMixture, flash_of};
use ricemath_cubic_eos::envelope::{
    self, EnvelopeBranch, EnvelopeError, EnvelopeOptions, EnvelopePoint, FullEnvelopeOptions,
};
use ricemath_cubic_eos::flash_energy::{EnergyFlashInput, IdealGasCp};
use ricemath_cubic_eos::{Error, FLASH_WORK, MIX_WORK};

/// Largest component count of the C interface.
const MAX_N: usize = 64;
/// Largest number of envelope points that one call can stage.
pub(super) const MAX_POINTS: usize = 1024;
/// Largest number of incipient composition entries that one call can stage.
pub(super) const MAX_INCIPIENT: usize = 8192;
/// Reals per envelope point in the caller buffer: t, p, z_liquid, z_vapor.
const POINT_REALS: usize = 4;
/// Scratch entries for the critical point and the envelope of the largest mixture.
const WORK: usize = MAX_N * (MIX_WORK + 7) + 2 * MAX_N * MAX_N;

fn bad(name: &'static str, reason: &'static str) -> Fail {
    Fail::At(1, name, reason)
}

fn envelope_fail(e: EnvelopeError) -> Fail {
    Fail::Core(e.error)
}

/// Reads the caller arrays of one ideal-gas model per component and runs `f` on them.
unsafe fn with_ideal<T: Float, R>(
    n: usize,
    (coef, coef_len): (*const T, usize),
    (reference, reference_len): (*const T, usize),
    f: impl FnOnce(&[IdealGasCp<'_, T>]) -> Result<R, Fail>,
) -> Result<R, Fail> {
    if n == 0 || coef_len < n || coef_len % n != 0 {
        return Err(bad(
            "coefficients",
            "the length is not a positive multiple of n",
        ));
    }
    if reference_len != 4 * n {
        return Err(bad("reference", "the length is not 4 n"));
    }
    let k = coef_len / n;
    // SAFETY: the export contract makes each pointer valid for its stated length.
    let coefficients = unsafe { core::slice::from_raw_parts(coef, coef_len) };
    // SAFETY: as above.
    let reference = unsafe { core::slice::from_raw_parts(reference, reference_len) };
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
    // SAFETY: the export contract makes the mixture and every array valid.
    unsafe {
        with_mixture(mixture, |m| {
            let n = m.count();
            // The enclosing unsafe block covers this closure: `z` is valid for `z_len` reads.
            let feed = core::slice::from_raw_parts(z, z_len);
            with_ideal(n, cp.0, cp.1, |ideal| {
                let (mut xs, mut ys) = ([T::ZERO; MAX_N], [T::ZERO; MAX_N]);
                let take = xy_len.min(MAX_N);
                let (xb, yb) = (xs.get_mut(..take), ys.get_mut(..take));
                let (Some(xb), Some(yb)) = (xb, yb) else {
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
                    ricemath_cubic_eos::flash_energy::ph_flash(
                        m, feed, ideal, input, &mut work, xb, yb,
                    )
                } else {
                    ricemath_cubic_eos::flash_energy::ps_flash(
                        m, feed, ideal, input, &mut work, xb, yb,
                    )
                }?;
                // SAFETY: `x`, `y`, `t_out` and `out` are valid for writes of n, n, 1 and 1 items.
                core::ptr::copy_nonoverlapping(xs.as_ptr(), x, n);
                core::ptr::copy_nonoverlapping(ys.as_ptr(), y, n);
                t_out.write(r.t);
                out.write(flash_of(&r.flash));
                Ok(())
            })
        })
    }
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

pub(super) unsafe fn a_critical_point<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    (z, z_len): Real<T>,
    out: *mut T,
) -> Result<(), Fail> {
    // SAFETY: the export contract.
    unsafe {
        with_mixture(mixture, |m| {
            let mut work = [T::ZERO; WORK];
            // The enclosing unsafe block covers this closure: `z` is valid for `z_len` reads.
            let feed = core::slice::from_raw_parts(z, z_len);
            let c = envelope::critical_point(m, feed, &mut work)?;
            // SAFETY: `out` is valid for 3 writes.
            core::ptr::copy_nonoverlapping([c.t, c.p, c.v].as_ptr(), out, 3);
            Ok(())
        })
    }
}

pub(super) unsafe fn a_critical_point_from<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    (z, z_len): Real<T>,
    guess: (T, T),
    out: *mut T,
) -> Result<(), Fail> {
    // SAFETY: the export contract.
    unsafe {
        with_mixture(mixture, |m| {
            let mut work = [T::ZERO; WORK];
            // The enclosing unsafe block covers this closure: `z` is valid for `z_len` reads.
            let feed = core::slice::from_raw_parts(z, z_len);
            let c = envelope::critical_point_from(m, feed, guess, &mut work)?;
            // SAFETY: `out` is valid for 3 writes.
            core::ptr::copy_nonoverlapping([c.t, c.p, c.v].as_ptr(), out, 3);
            Ok(())
        })
    }
}

/// The staged envelope arrays and the caller buffers that receive them.
struct Stage<T> {
    points: [EnvelopePoint<T>; MAX_POINTS],
    incipient: [T; MAX_INCIPIENT],
}

fn stage<T: Float>() -> Stage<T> {
    Stage {
        points: [EnvelopePoint::default(); MAX_POINTS],
        incipient: [T::ZERO; MAX_INCIPIENT],
    }
}

/// Checks the capacity of the caller buffers and the staging limits for `count` points.
fn capacity(
    n: usize,
    count: usize,
    points_len: usize,
    incipient_len: usize,
) -> Result<(usize, usize), Fail> {
    if count == 0 {
        return Err(bad("points", "must be positive"));
    }
    if count > MAX_POINTS {
        return Err(bad("points", "more than 1024 points"));
    }
    if count.saturating_mul(n) > MAX_INCIPIENT {
        return Err(bad("incipient", "more than 8192 composition entries"));
    }
    Ok((points_len / POINT_REALS, incipient_len))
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
        unsafe {
            let d = points.add(i * POINT_REALS);
            d.write(p.t);
            d.add(1).write(p.p);
            d.add(2).write(p.z_liquid);
            d.add(3).write(p.z_vapor);
        }
    }
    // SAFETY: the caller buffer has room for `written * n` entries, checked by the core.
    unsafe { core::ptr::copy_nonoverlapping(s.incipient.as_ptr(), incipient, written * n) };
}

/// Calls the core through the staged buffers.
struct Request<T> {
    n_points: usize,
    points_len: usize,
    incipient_len: usize,
    branch: i32,
    step: T,
}

unsafe fn trace<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    (z, z_len): Real<T>,
    t: T,
    r: Request<T>,
    full: bool,
    bufs: (*mut T, *mut T),
    (sizes, reals): (*mut usize, *mut T),
) -> Result<(), Fail> {
    // SAFETY: the export contract.
    unsafe {
        with_mixture(mixture, |m| {
            let n = m.count();
            let need = if full {
                r.n_points.saturating_mul(2).saturating_add(1)
            } else {
                r.n_points
            };
            let (cap_points, cap_inc) = capacity(n, need, r.points_len, r.incipient_len)?;
            let mut s = stage::<T>();
            let mut work = [T::ZERO; WORK];
            // The enclosing unsafe block covers this closure: `z` is valid for `z_len` reads.
            let feed = core::slice::from_raw_parts(z, z_len);
            let np = cap_points.min(MAX_POINTS);
            let ni = cap_inc.min(MAX_INCIPIENT);
            let (Some(pb), Some(ib)) = (s.points.get_mut(..np), s.incipient.get_mut(..ni)) else {
                return Err(bad("points", "the buffer is not valid"));
            };
            if full {
                let o = FullEnvelopeOptions {
                    step: r.step,
                    points: r.n_points,
                };
                let f = envelope::full_phase_envelope(m, feed, t, o, &mut work, pb, ib)
                    .map_err(envelope_fail)?;
                let c = f.critical;
                let (a, b) = (f.max_temperature, f.max_pressure);
                let reals_out = [
                    c.t, c.p, c.v, a.t, a.p, a.z_liquid, a.z_vapor, b.t, b.p, b.z_liquid, b.z_vapor,
                ];
                // SAFETY: `sizes` and `reals` are valid for 2 and 11 writes.
                deliver(&s, f.written, n, bufs);
                sizes.write(f.written);
                sizes.add(1).write(f.critical_index);
                core::ptr::copy_nonoverlapping(reals_out.as_ptr(), reals, reals_out.len());
            } else {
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
                // SAFETY: `sizes` is valid for 3 writes.
                deliver(&s, f.written, n, bufs);
                sizes.write(f.written);
                sizes.add(1).write(f.max_temperature);
                sizes.add(2).write(f.max_pressure);
            }
            Ok(())
        })
    }
}

pub(super) unsafe fn a_phase_envelope<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    t: T,
    (points, points_len): (*mut T, usize),
    (incipient, incipient_len): (*mut T, usize),
    sizes: *mut usize,
) -> Result<(), Fail> {
    let r = Request {
        n_points: points_len / POINT_REALS,
        points_len,
        incipient_len,
        branch: 0,
        step: T::ONE / T::from_f64(32.0),
    };
    if r.n_points > MAX_POINTS {
        return Err(bad("points_len", "more than 1024 points"));
    }
    // SAFETY: the export contract.
    unsafe {
        trace(
            mixture,
            z,
            t,
            r,
            false,
            (points, incipient),
            (sizes, core::ptr::null_mut()),
        )
    }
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
        points_len,
        incipient_len,
        branch,
        step,
    };
    // SAFETY: the export contract.
    unsafe {
        trace(
            mixture,
            z,
            t,
            r,
            false,
            (points, incipient),
            (sizes, core::ptr::null_mut()),
        )
    }
}

pub(super) unsafe fn a_full_phase_envelope<T: Float>(
    mixture: *const RmCubiceosMixture<T>,
    z: Real<T>,
    t: T,
    (step, n_points): (T, usize),
    (points, points_len): (*mut T, usize),
    (incipient, incipient_len): (*mut T, usize),
    (sizes, reals): (*mut usize, *mut T),
) -> Result<(), Fail> {
    let r = Request {
        n_points,
        points_len,
        incipient_len,
        branch: 0,
        step,
    };
    // SAFETY: the export contract.
    unsafe { trace(mixture, z, t, r, true, (points, incipient), (sizes, reals)) }
}

/// Buffer lengths (reals) of an envelope of `count` points: points, then incipient.
pub(crate) fn envelope_lengths(n: usize, count: usize) -> Result<[usize; 2], Fail> {
    if n == 0 || n > MAX_N {
        return Err(Fail::Core(Error::InvalidInput {
            name: "n",
            reason: "need 1 to 64 components",
        }));
    }
    capacity(n, count, 0, 0)?;
    Ok([count * POINT_REALS, count * n])
}
