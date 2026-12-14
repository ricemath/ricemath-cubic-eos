//! AVX2 lane kernels. Four `f64` lanes per step. Each operation of the scalar code runs once,
//! in the same order, with no fused multiply-add. For `f32` every result is rounded to `f32`
//! after each operation; a `f64` operation on `f32` inputs then rounded once has the bits of
//! the `f32` operation. A lane that the scalar code rejects, and the tail of a chunk, use the
//! scalar function.

use crate::eos::{check_omega, gas};
use crate::error::{check_finite, check_positive};
use crate::{Error, Family, Float, alpha, ln_phi_shift, m_factor};
use core::arch::x86_64::{
    __m256d, _CMP_GT_OQ, _mm256_add_pd, _mm256_blendv_pd, _mm256_cmp_pd, _mm256_cvtpd_ps,
    _mm256_cvtps_pd, _mm256_div_pd, _mm256_mul_pd, _mm256_set_pd, _mm256_set1_pd, _mm256_sqrt_pd,
    _mm256_storeu_pd, _mm256_sub_pd,
};
use core::cell::Cell;

thread_local! {
    static FORCE_SCALAR: Cell<bool> = const { Cell::new(false) };
}

/// Force the scalar kernel on this thread (test hook).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.with(|f| f.set(on));
}

/// True when the AVX2 kernel runs: the processor has AVX2 and the hook is off.
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.with(Cell::get) && is_x86_feature_detected!("avx2")
}

#[target_feature(enable = "avx2")]
fn rnd(v: __m256d, single: bool) -> __m256d {
    if single {
        _mm256_cvtps_pd(_mm256_cvtpd_ps(v))
    } else {
        v
    }
}

#[target_feature(enable = "avx2")]
fn load(a: &[f64; 4]) -> __m256d {
    _mm256_set_pd(a[3], a[2], a[1], a[0])
}

#[target_feature(enable = "avx2")]
fn store(v: __m256d) -> [f64; 4] {
    let mut o = [0.0; 4];
    // SAFETY: `o` holds four `f64`; the store has no alignment need.
    unsafe { _mm256_storeu_pd(o.as_mut_ptr(), v) };
    o
}

/// The `m` polynomial of `eos::m_of`, Horner order, in `f64`.
#[target_feature(enable = "avx2")]
fn m_poly(family: Family, w: __m256d) -> __m256d {
    let k = _mm256_set1_pd;
    let pr = _mm256_add_pd(
        _mm256_mul_pd(
            _mm256_add_pd(_mm256_mul_pd(k(-0.269_92), w), k(1.542_26)),
            w,
        ),
        k(0.374_64),
    );
    match family {
        Family::VanDerWaals => k(0.0),
        Family::Srk => _mm256_add_pd(
            _mm256_mul_pd(_mm256_add_pd(_mm256_mul_pd(k(-0.176), w), k(1.574)), w),
            k(0.480),
        ),
        Family::Pr => pr,
        Family::Pr78 => {
            let h = _mm256_add_pd(_mm256_mul_pd(k(0.016_666), w), k(-0.164_423));
            let h = _mm256_add_pd(_mm256_mul_pd(h, w), k(1.485_03));
            let hi = _mm256_add_pd(_mm256_mul_pd(h, w), k(0.379_642));
            _mm256_blendv_pd(pr, hi, _mm256_cmp_pd::<_CMP_GT_OQ>(w, k(0.491)))
        }
    }
}

#[target_feature(enable = "avx2")]
fn m_avx2(family: Family, w: &[f64; 4]) -> [f64; 4] {
    store(m_poly(family, load(w)))
}

#[target_feature(enable = "avx2")]
fn alpha_avx2(family: Family, w: &[f64; 4], tr: &[f64; 4], single: bool) -> ([f64; 4], [f64; 4]) {
    let one = _mm256_set1_pd(1.0);
    let m = rnd(m_poly(family, load(w)), single);
    let st = rnd(_mm256_sqrt_pd(load(tr)), single);
    let u = rnd(_mm256_sub_pd(one, st), single);
    let s = rnd(_mm256_add_pd(one, rnd(_mm256_mul_pd(m, u), single)), single);
    (store(s), store(rnd(_mm256_mul_pd(s, s), single)))
}

#[target_feature(enable = "avx2")]
fn shift_avx2(c: &[f64; 4], t: &[f64; 4], p: &[f64; 4], r: f64, single: bool) -> [f64; 4] {
    let cp = rnd(_mm256_mul_pd(load(c), load(p)), single);
    let neg = _mm256_sub_pd(_mm256_set1_pd(0.0), cp);
    let den = rnd(_mm256_mul_pd(_mm256_set1_pd(r), load(t)), single);
    store(rnd(_mm256_div_pd(neg, den), single))
}

fn quad<T: Float>(x: &[T]) -> Option<[f64; 4]> {
    x.first_chunk::<4>().map(|a| a.map(Float::to_f64))
}

/// AVX2 version of `m_factor` for each lane. Call only when [`active`] is true.
pub(crate) fn m_factor_lanes<T: Float>(family: Family, omega: &[T], out: &mut [Result<T, Error>]) {
    for (o, r) in omega.chunks(4).zip(out.chunks_mut(4)) {
        let Some(w) = quad(o) else {
            for (o, r) in o.iter().zip(r) {
                *r = m_factor(family, *o);
            }
            continue;
        };
        // SAFETY: the caller checked that the processor has AVX2 (`active`).
        let m = unsafe { m_avx2(family, &w) };
        for ((o, r), m) in o.iter().zip(r).zip(m) {
            *r = check_omega(*o).map(|()| T::from_f64(m));
        }
    }
}

/// AVX2 version of `alpha` for each lane. Call only when [`active`] is true.
pub(crate) fn alpha_lanes<T: Float>(
    family: Family,
    omega: &[T],
    tr: &[T],
    out: &mut [Result<T, Error>],
) {
    let single = T::MANTISSA_DIGITS == 24;
    let lanes = omega.chunks(4).zip(tr.chunks(4)).zip(out.chunks_mut(4));
    for ((o, t), r) in lanes {
        let v = match (quad(o), quad(t)) {
            // SAFETY: the caller checked that the processor has AVX2 (`active`).
            (Some(w), Some(x)) => Some(unsafe { alpha_avx2(family, &w, &x, single) }),
            _ => None,
        };
        for (i, ((o, t), r)) in o.iter().zip(t).zip(r).enumerate() {
            let good = check_omega(*o).is_ok() && check_positive("tr", *t).is_ok();
            *r = match v.and_then(|(s, a)| Some((*s.get(i)?, *a.get(i)?))) {
                Some((s, a)) if good && s > 0.0 => Ok(T::from_f64(a)),
                _ => alpha(family, *o, *t),
            };
        }
    }
}

/// AVX2 version of `ln_phi_shift` for each lane. Call only when [`active`] is true.
pub(crate) fn ln_phi_shift_lanes<T: Float>(
    c: &[T],
    t: &[T],
    p: &[T],
    out: &mut [Result<T, Error>],
) {
    let single = T::MANTISSA_DIGITS == 24;
    let rg = gas::<T>().to_f64();
    let lanes = c
        .chunks(4)
        .zip(t.chunks(4))
        .zip(p.chunks(4))
        .zip(out.chunks_mut(4));
    for (((c, t), p), r) in lanes {
        let v = match (quad(c), quad(t), quad(p)) {
            // SAFETY: the caller checked that the processor has AVX2 (`active`).
            (Some(a), Some(b), Some(d)) => Some(unsafe { shift_avx2(&a, &b, &d, rg, single) }),
            _ => None,
        };
        for (i, (((c, t), p), r)) in c.iter().zip(t).zip(p).zip(r).enumerate() {
            let good = check_finite("c", *c).is_ok()
                && check_positive("t", *t).is_ok()
                && check_positive("p", *p).is_ok();
            *r = match v.and_then(|q| q.get(i).copied()) {
                Some(q) if good && T::from_f64(q).is_finite() => Ok(T::from_f64(q)),
                _ => ln_phi_shift(*c, *t, *p),
            };
        }
    }
}
