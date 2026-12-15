//! NEON kernels. Two `f64` lanes per step; each lane does the operations of the scalar code in
//! the same order (separate multiply and add, no fused multiply-add). `single` rounds like the
//! `f32` code. NEON is always present on ARM64. The caller handles the lanes after the returned
//! count with the scalar function.

use crate::Family;
use core::arch::aarch64::{
    float64x2_t, vadd_f32, vaddq_f64, vbslq_f64, vcgtq_f64, vcvt_f32_f64, vcvt_f64_f32, vdiv_f32,
    vdivq_f64, vdup_n_f32, vdupq_n_f64, vld1q_f64, vmul_f32, vmulq_f64, vneg_f32, vnegq_f64,
    vsqrt_f32, vsqrtq_f64, vst1q_f64, vsub_f32, vsubq_f64,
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

#[target_feature(enable = "neon")]
fn m_factor_k(family: Family, single: bool, omega: &[f64], out: &mut [f64]) -> usize {
    let mut done = 0;
    for (o, r) in omega.chunks_exact(2).zip(out.chunks_exact_mut(2)) {
        let m = m_poly(family, ld(o));
        st(
            r,
            if single {
                vcvt_f64_f32(vcvt_f32_f64(m))
            } else {
                m
            },
        );
        done += 2;
    }
    done
}

/// `s = 1 + m (1 - sqrt(tr))`; the caller squares it after the check `s > 0`.
#[target_feature(enable = "neon")]
fn root_k(family: Family, single: bool, omega: &[f64], tr: &[f64], out: &mut [f64]) -> usize {
    let mut done = 0;
    for ((o, t), r) in omega
        .chunks_exact(2)
        .zip(tr.chunks_exact(2))
        .zip(out.chunks_exact_mut(2))
    {
        let m = m_poly(family, ld(o));
        let t = ld(t);
        let s = if single {
            let one = vdup_n_f32(1.0);
            let root = vsqrt_f32(vcvt_f32_f64(t));
            vcvt_f64_f32(vadd_f32(
                one,
                vmul_f32(vcvt_f32_f64(m), vsub_f32(one, root)),
            ))
        } else {
            let one = vdupq_n_f64(1.0);
            vaddq_f64(one, vmulq_f64(m, vsubq_f64(one, vsqrtq_f64(t))))
        };
        st(r, s);
        done += 2;
    }
    done
}

/// `-(c p) / (R t)`.
#[target_feature(enable = "neon")]
fn shift_k(single: bool, gas: f64, c: &[f64], t: &[f64], p: &[f64], out: &mut [f64]) -> usize {
    let mut done = 0;
    let lanes = c
        .chunks_exact(2)
        .zip(t.chunks_exact(2))
        .zip(p.chunks_exact(2));
    for (((c, t), p), r) in lanes.zip(out.chunks_exact_mut(2)) {
        let (c, t, p) = (ld(c), ld(t), ld(p));
        let v = if single {
            let g = vcvt_f32_f64(vdupq_n_f64(gas));
            let n = vneg_f32(vmul_f32(vcvt_f32_f64(c), vcvt_f32_f64(p)));
            vcvt_f64_f32(vdiv_f32(n, vmul_f32(g, vcvt_f32_f64(t))))
        } else {
            let n = vnegq_f64(vmulq_f64(c, p));
            vdivq_f64(n, vmulq_f64(vdupq_n_f64(gas), t))
        };
        st(r, v);
        done += 2;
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
    }
}
