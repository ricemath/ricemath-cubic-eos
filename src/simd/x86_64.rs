//! AVX2 kernels. Four `f64` lanes per step; each lane does the operations of the scalar code in
//! the same order (no fused multiply-add). The caller checks AVX2 first and handles the lanes
//! after the returned count with the scalar function.
//!
//! Only the `f64` root kernel of `alpha` is here: measured, it beats the plain loop at 1000
//! elements. The kernels of `m_factor`, `ln_phi_shift` and `f32` `alpha` did not (see
//! `docs/benchmarks.md`), so they are removed and those batches use the scalar kernel.

use crate::Family;
use core::arch::x86_64::{
    __m256d, _CMP_GT_OQ, _mm256_add_pd, _mm256_blendv_pd, _mm256_cmp_pd, _mm256_loadu_pd,
    _mm256_mul_pd, _mm256_set1_pd, _mm256_setzero_pd, _mm256_sqrt_pd, _mm256_storeu_pd,
    _mm256_sub_pd,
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

/// `s = 1 + m (1 - sqrt(tr))`; the caller squares it after the check `s > 0`.
#[target_feature(enable = "avx2")]
fn root_k(family: Family, omega: &[f64], tr: &[f64], out: &mut [f64]) -> usize {
    let mut done = 0;
    for ((o, t), r) in omega
        .chunks_exact(4)
        .zip(tr.chunks_exact(4))
        .zip(out.chunks_exact_mut(4))
    {
        let m = m_poly(family, ld(o));
        let t = ld(t);
        let one = _mm256_set1_pd(1.0);
        let s = _mm256_add_pd(one, _mm256_mul_pd(m, _mm256_sub_pd(one, _mm256_sqrt_pd(t))));
        st(r, s);
        done += 4;
    }
    done
}

// The safe entry point: the caller (`super::active`) has checked AVX2.
pub(super) fn root(family: Family, omega: &[f64], tr: &[f64], out: &mut [f64]) -> usize {
    // SAFETY: `super::active` returned true, so the processor has AVX2.
    unsafe { root_k(family, omega, tr, out) }
}
