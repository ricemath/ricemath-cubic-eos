//! AVX2 kernels. Four `f64` lanes per step; each lane does the operations of the scalar code in
//! the same order (no fused multiply-add). `single` rounds like the `f32` code. The caller checks
//! AVX2 first and handles the lanes after the returned count with the scalar function.

use crate::Family;
use core::arch::x86_64::{
    __m128, __m256d, _CMP_GT_OQ, _mm_add_ps, _mm_div_ps, _mm_mul_ps, _mm_set1_ps, _mm_sqrt_ps,
    _mm_sub_ps, _mm_xor_ps, _mm256_add_pd, _mm256_blendv_pd, _mm256_cmp_pd, _mm256_cvtpd_ps,
    _mm256_cvtps_pd, _mm256_div_pd, _mm256_loadu_pd, _mm256_mul_pd, _mm256_set1_pd,
    _mm256_setzero_pd, _mm256_sqrt_pd, _mm256_storeu_pd, _mm256_sub_pd, _mm256_xor_pd,
};

#[target_feature(enable = "avx2")]
fn ld(a: &[f64]) -> __m256d {
    match a.first_chunk::<4>() {
        // SAFETY: the array has 4 elements; the caller of the kernel checked AVX2.
        Some(c) => unsafe { _mm256_loadu_pd(c.as_ptr()) },
        None => _mm256_setzero_pd(),
    }
}

#[target_feature(enable = "avx2")]
fn st(a: &mut [f64], v: __m256d) {
    if let Some(c) = a.first_chunk_mut::<4>() {
        // SAFETY: the array has 4 elements; the caller of the kernel checked AVX2.
        unsafe { _mm256_storeu_pd(c.as_mut_ptr(), v) }
    }
}

/// `(a w + b) w + c`, with the same two roundings per step as the scalar code.
#[target_feature(enable = "avx2")]
fn horner2(w: __m256d, a: f64, b: f64, c: f64) -> __m256d {
    let t = _mm256_add_pd(_mm256_mul_pd(_mm256_set1_pd(a), w), _mm256_set1_pd(b));
    _mm256_add_pd(_mm256_mul_pd(t, w), _mm256_set1_pd(c))
}

/// The polynomial `m` of the scalar code, in `f64`.
#[target_feature(enable = "avx2")]
fn m_poly(family: Family, w: __m256d) -> __m256d {
    match family {
        Family::VanDerWaals => _mm256_setzero_pd(),
        Family::Srk => horner2(w, -0.176, 1.574, 0.480),
        Family::Pr => horner2(w, -0.269_92, 1.542_26, 0.374_64),
        Family::Pr78 => {
            let lo = horner2(w, -0.269_92, 1.542_26, 0.374_64);
            let t = _mm256_add_pd(
                _mm256_mul_pd(_mm256_set1_pd(0.016_666), w),
                _mm256_set1_pd(-0.164_423),
            );
            let t = _mm256_add_pd(_mm256_mul_pd(t, w), _mm256_set1_pd(1.485_03));
            let hi = _mm256_add_pd(_mm256_mul_pd(t, w), _mm256_set1_pd(0.379_642));
            _mm256_blendv_pd(
                lo,
                hi,
                _mm256_cmp_pd::<_CMP_GT_OQ>(w, _mm256_set1_pd(0.491)),
            )
        }
    }
}

#[target_feature(enable = "avx2")]
fn m_factor_k(family: Family, single: bool, omega: &[f64], out: &mut [f64]) -> usize {
    let mut done = 0;
    for (o, r) in omega.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        let m = m_poly(family, ld(o));
        st(
            r,
            if single {
                _mm256_cvtps_pd(_mm256_cvtpd_ps(m))
            } else {
                m
            },
        );
        done += 4;
    }
    done
}

/// `s = 1 + m (1 - sqrt(tr))`; the caller squares it after the check `s > 0`.
#[target_feature(enable = "avx2")]
fn root_k(family: Family, single: bool, omega: &[f64], tr: &[f64], out: &mut [f64]) -> usize {
    let mut done = 0;
    for ((o, t), r) in omega
        .chunks_exact(4)
        .zip(tr.chunks_exact(4))
        .zip(out.chunks_exact_mut(4))
    {
        let m = m_poly(family, ld(o));
        let t = ld(t);
        let s = if single {
            let one = _mm_set1_ps(1.0);
            let root: __m128 = _mm_sqrt_ps(_mm256_cvtpd_ps(t));
            let s = _mm_add_ps(one, _mm_mul_ps(_mm256_cvtpd_ps(m), _mm_sub_ps(one, root)));
            _mm256_cvtps_pd(s)
        } else {
            let one = _mm256_set1_pd(1.0);
            _mm256_add_pd(one, _mm256_mul_pd(m, _mm256_sub_pd(one, _mm256_sqrt_pd(t))))
        };
        st(r, s);
        done += 4;
    }
    done
}

/// `-(c p) / (R t)`.
#[target_feature(enable = "avx2")]
fn shift_k(single: bool, gas: f64, c: &[f64], t: &[f64], p: &[f64], out: &mut [f64]) -> usize {
    let mut done = 0;
    let lanes = c
        .chunks_exact(4)
        .zip(t.chunks_exact(4))
        .zip(p.chunks_exact(4));
    for (((c, t), p), r) in lanes.zip(out.chunks_exact_mut(4)) {
        let (c, t, p) = (ld(c), ld(t), ld(p));
        let v = if single {
            let g = _mm256_cvtpd_ps(_mm256_set1_pd(gas));
            let n = _mm_xor_ps(
                _mm_mul_ps(_mm256_cvtpd_ps(c), _mm256_cvtpd_ps(p)),
                _mm_set1_ps(-0.0),
            );
            _mm256_cvtps_pd(_mm_div_ps(n, _mm_mul_ps(g, _mm256_cvtpd_ps(t))))
        } else {
            let n = _mm256_xor_pd(_mm256_mul_pd(c, p), _mm256_set1_pd(-0.0));
            _mm256_div_pd(n, _mm256_mul_pd(_mm256_set1_pd(gas), t))
        };
        st(r, v);
        done += 4;
    }
    done
}

// The safe entry points: the caller (`super::active`) has checked AVX2.
pub(super) fn m_factor(family: Family, single: bool, omega: &[f64], out: &mut [f64]) -> usize {
    // SAFETY: `super::active` returned true, so the processor has AVX2.
    unsafe { m_factor_k(family, single, omega, out) }
}

pub(super) fn root(
    family: Family,
    single: bool,
    omega: &[f64],
    tr: &[f64],
    out: &mut [f64],
) -> usize {
    // SAFETY: `super::active` returned true, so the processor has AVX2.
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
    // SAFETY: `super::active` returned true, so the processor has AVX2.
    unsafe { shift_k(single, gas, c, t, p, out) }
}
