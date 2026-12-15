//! NEON kernels. Two `f64` or four `f32` lanes per step; each lane does the operations of the scalar code in
//! the same order (separate multiply and add, no fused multiply-add). `single` rounds like the
//! `f32` code. NEON is always present on ARM64. The caller handles the lanes after the returned
//! count with the scalar function.

use crate::Family;
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vbslq_f64, vcgtq_f64, vcombine_f32,
    vcvt_f32_f64, vcvt_f64_f32, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vget_high_f32,
    vget_low_f32, vld1q_f64, vmulq_f32, vmulq_f64, vnegq_f32, vnegq_f64, vsqrtq_f32, vsqrtq_f64,
    vst1q_f64, vsubq_f32, vsubq_f64,
};

#[target_feature(enable = "neon")]
fn ld(a: &[f64]) -> float64x2_t {
    match a.first_chunk::<2>() {
        // SAFETY: the array has 2 elements; NEON is part of every ARM64 processor.
        Some(c) => unsafe { vld1q_f64(c.as_ptr()) },
        None => vdupq_n_f64(0.0),
    }
}

#[target_feature(enable = "neon")]
fn st(a: &mut [f64], v: float64x2_t) {
    if let Some(c) = a.first_chunk_mut::<2>() {
        // SAFETY: the array has 2 elements; NEON is part of every ARM64 processor.
        unsafe { vst1q_f64(c.as_mut_ptr(), v) }
    }
}

/// `(a w + b) w + c`, with the same two roundings per step as the scalar code.
#[target_feature(enable = "neon")]
fn horner2(w: float64x2_t, a: f64, b: f64, c: f64) -> float64x2_t {
    let t = vaddq_f64(vmulq_f64(vdupq_n_f64(a), w), vdupq_n_f64(b));
    vaddq_f64(vmulq_f64(t, w), vdupq_n_f64(c))
}

/// The polynomial `m` of the scalar code, in `f64`.
#[target_feature(enable = "neon")]
fn m_poly(family: Family, w: float64x2_t) -> float64x2_t {
    match family {
        Family::VanDerWaals => vdupq_n_f64(0.0),
        Family::Srk => horner2(w, -0.176, 1.574, 0.480),
        Family::Pr => horner2(w, -0.269_92, 1.542_26, 0.374_64),
        Family::Pr78 => {
            let lo = horner2(w, -0.269_92, 1.542_26, 0.374_64);
            let t = vaddq_f64(
                vmulq_f64(vdupq_n_f64(0.016_666), w),
                vdupq_n_f64(-0.164_423),
            );
            let t = vaddq_f64(vmulq_f64(t, w), vdupq_n_f64(1.485_03));
            let hi = vaddq_f64(vmulq_f64(t, w), vdupq_n_f64(0.379_642));
            vbslq_f64(vcgtq_f64(w, vdupq_n_f64(0.491)), hi, lo)
        }
    }
}

// Inputs use widened storage. The polynomial still runs in f64 and rounds once,
// as in the scalar code. The other f32 operations use all four NEON lanes.
#[target_feature(enable = "neon")]
fn pack(a: &[f64]) -> float32x4_t {
    let (lo, hi) = a.split_at(2);
    vcombine_f32(vcvt_f32_f64(ld(lo)), vcvt_f32_f64(ld(hi)))
}

#[target_feature(enable = "neon")]
fn unpack(a: &mut [f64], v: float32x4_t) {
    let (lo, hi) = a.split_at_mut(2);
    st(lo, vcvt_f64_f32(vget_low_f32(v)));
    st(hi, vcvt_f64_f32(vget_high_f32(v)));
}

#[target_feature(enable = "neon")]
fn m_single(family: Family, omega: &[f64]) -> float32x4_t {
    let (lo, hi) = omega.split_at(2);
    vcombine_f32(
        vcvt_f32_f64(m_poly(family, ld(lo))),
        vcvt_f32_f64(m_poly(family, ld(hi))),
    )
}

#[target_feature(enable = "neon")]
fn m_factor_k(family: Family, single: bool, omega: &[f64], out: &mut [f64]) -> usize {
    let width = if single { 4 } else { 2 };
    let mut done = 0;
    for (o, r) in omega.chunks_exact(width).zip(out.chunks_exact_mut(width)) {
        if single {
            unpack(r, m_single(family, o));
        } else {
            st(r, m_poly(family, ld(o)));
        }
        done += width;
    }
    done
}

/// `s = 1 + m (1 - sqrt(tr))`; the caller squares it after the check `s > 0`.
#[target_feature(enable = "neon")]
fn root_k(family: Family, single: bool, omega: &[f64], tr: &[f64], out: &mut [f64]) -> usize {
    let width = if single { 4 } else { 2 };
    let mut done = 0;
    for ((o, t), r) in omega
        .chunks_exact(width)
        .zip(tr.chunks_exact(width))
        .zip(out.chunks_exact_mut(width))
    {
        if single {
            let one = vdupq_n_f32(1.0);
            let root = vsqrtq_f32(pack(t));
            unpack(
                r,
                vaddq_f32(one, vmulq_f32(m_single(family, o), vsubq_f32(one, root))),
            );
        } else {
            let one = vdupq_n_f64(1.0);
            let s = vaddq_f64(
                one,
                vmulq_f64(m_poly(family, ld(o)), vsubq_f64(one, vsqrtq_f64(ld(t)))),
            );
            st(r, s);
        }
        done += width;
    }
    done
}

/// `-(c p) / (R t)`.
#[target_feature(enable = "neon")]
fn shift_k(single: bool, gas: f64, c: &[f64], t: &[f64], p: &[f64], out: &mut [f64]) -> usize {
    let width = if single { 4 } else { 2 };
    let mut done = 0;
    let lanes = c
        .chunks_exact(width)
        .zip(t.chunks_exact(width))
        .zip(p.chunks_exact(width));
    for (((c, t), p), r) in lanes.zip(out.chunks_exact_mut(width)) {
        if single {
            let g = pack(&[gas; 4]);
            let n = vnegq_f32(vmulq_f32(pack(c), pack(p)));
            unpack(r, vdivq_f32(n, vmulq_f32(g, pack(t))));
        } else {
            let n = vnegq_f64(vmulq_f64(ld(c), ld(p)));
            st(r, vdivq_f64(n, vmulq_f64(vdupq_n_f64(gas), ld(t))));
        }
        done += width;
    }
    done
}

// The safe entry points. NEON is part of every ARM64 processor, so no check is needed.
pub(super) fn m_factor(family: Family, single: bool, omega: &[f64], out: &mut [f64]) -> usize {
    // SAFETY: NEON is part of every ARM64 processor.
    unsafe { m_factor_k(family, single, omega, out) }
}

pub(super) fn root(
    family: Family,
    single: bool,
    omega: &[f64],
    tr: &[f64],
    out: &mut [f64],
) -> usize {
    // SAFETY: NEON is part of every ARM64 processor.
    unsafe { root_k(family, single, omega, tr, out) }
}

pub(super) fn shift(
    single: bool,
    gas: f64,
    c: &[f64],
    t: &[f64],
    p: &[f64],
    out: &mut [f64],
) -> usize {
    // SAFETY: NEON is part of every ARM64 processor.
    unsafe { shift_k(single, gas, c, t, p, out) }
}

#[cfg(test)]
mod tests {
    use super::{m_factor, root, shift};
    use crate::Family;

    #[test]
    fn single_kernels_use_four_lanes() {
        // Given three lanes, when f32 kernels run, then all lanes remain for scalar tails.
        let input = [1.0; 3];
        let mut out = [7.0; 3];
        assert_eq!(m_factor(Family::Pr78, true, &input, &mut out), 0);
        assert_eq!(root(Family::Pr78, true, &input, &input, &mut out), 0);
        assert_eq!(shift(true, 8.0, &input, &input, &input, &mut out), 0);
        assert_eq!(out, [7.0; 3]);
        // Given five lanes, when f32 kernels run, then they write exactly four lanes.
        let input = [1.0; 5];
        let mut out = [7.0; 5];
        assert_eq!(m_factor(Family::Pr78, true, &input, &mut out), 4);
        assert_eq!(out[4], 7.0);
        assert_eq!(root(Family::Pr78, true, &input, &input, &mut out), 4);
        assert_eq!(out, [1.0, 1.0, 1.0, 1.0, 7.0]);
        assert_eq!(shift(true, 8.0, &input, &input, &input, &mut out), 4);
        assert_eq!(out, [-0.125, -0.125, -0.125, -0.125, 7.0]);
    }
}
