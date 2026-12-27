//! SIMD lane kernels (feature `simd`). The scalar function is the definition: a lane that is
//! not plainly valid goes to the scalar function, so each result has its bits or its error.

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

use crate::batch::CHUNK;
#[cfg(target_arch = "aarch64")]
use crate::eos::gas;
#[cfg(target_arch = "aarch64")]
use crate::{ln_phi_shift, m_factor};
use crate::{Error, Family, Float, alpha};
use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "aarch64")]
use aarch64 as arch;
#[cfg(target_arch = "x86_64")]
use x86_64 as arch;

/// Stand-in kernels on other targets: no lane is done.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
mod arch {
    use crate::Family;
    pub(super) fn root(_: Family, _: &[f64], _: &[f64], _: &mut [f64]) -> usize {
        0
    }
}

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Force the scalar kernel (test hook).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// True when the SIMD kernels run: AVX2 (`x86_64`, std, AVX2 present) or NEON (ARM64), not
/// forced off.
pub(crate) fn active() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        !FORCE_SCALAR.load(Ordering::Relaxed) && is_x86_feature_detected!("avx2")
    }
    #[cfg(target_arch = "aarch64")]
    {
        !FORCE_SCALAR.load(Ordering::Relaxed)
    }
    #[cfg(not(any(all(target_arch = "x86_64", feature = "std"), target_arch = "aarch64")))]
    {
        false
    }
}

/// True when the AVX2 or NEON kernel of `m_factor` and `ln_phi_shift` runs. On x86-64 these
/// kernels were slower than the plain loop and are removed (`docs/benchmarks.md`).
pub(crate) fn lanes_active() -> bool {
    cfg!(target_arch = "aarch64") && active()
}

/// True when the kernel of `alpha` for the type `T` runs. On x86-64 only the `f64` kernel is
/// faster than the plain loop.
pub(crate) fn alpha_active<T: Float>() -> bool {
    active() && (cfg!(target_arch = "aarch64") || !single::<T>())
}

fn widen<T: Float>(a: &[T]) -> [f64; CHUNK] {
    let mut w = [0.0; CHUNK];
    for (d, s) in w.iter_mut().zip(a) {
        *d = s.to_f64();
    }
    w
}

fn single<T: Float>() -> bool {
    T::MANTISSA_DIGITS == 24
}

fn omega_ok<T: Float>(w: T) -> bool {
    w.is_finite() && w >= -T::ONE && w <= T::from_f64(3.0)
}

fn pos<T: Float>(v: T) -> bool {
    v.is_finite() && v > T::ZERO
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn m_factor_lanes<T: Float>(family: Family, omega: &[T], out: &mut [Result<T, Error>]) {
    let (w, mut v) = (widen(omega), [0.0; CHUNK]);
    let done = arch::m_factor(family, single::<T>(), &w, &mut v);
    for (i, (o, r)) in omega.iter().zip(out).enumerate() {
        *r = match v.get(i) {
            Some(x) if i < done && omega_ok(*o) => Ok(T::from_f64(*x)),
            _ => m_factor(family, *o),
        };
    }
}

pub(crate) fn alpha_lanes<T: Float>(
    family: Family,
    omega: &[T],
    tr: &[T],
    out: &mut [Result<T, Error>],
) {
    let (w, t, mut v) = (widen(omega), widen(tr), [0.0; CHUNK]);
    #[cfg(target_arch = "aarch64")]
    let done = arch::root(family, single::<T>(), &w, &t, &mut v);
    #[cfg(not(target_arch = "aarch64"))]
    let done = arch::root(family, &w, &t, &mut v);
    for (i, ((o, t), r)) in omega.iter().zip(tr).zip(out).enumerate() {
        let s = T::from_f64(v.get(i).copied().unwrap_or(0.0));
        *r = if i < done && omega_ok(*o) && pos(*t) && s > T::ZERO {
            Ok(s * s)
        } else {
            alpha(family, *o, *t)
        };
    }
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn ln_phi_shift_lanes<T: Float>(
    c: &[T],
    t: &[T],
    p: &[T],
    out: &mut [Result<T, Error>],
) {
    let (cw, tw, pw, mut v) = (widen(c), widen(t), widen(p), [0.0; CHUNK]);
    let done = arch::shift(single::<T>(), gas::<T>().to_f64(), &cw, &tw, &pw, &mut v);
    for (i, (((c, t), p), r)) in c.iter().zip(t).zip(p).zip(out).enumerate() {
        let x = T::from_f64(v.get(i).copied().unwrap_or(0.0));
        *r = if i < done && c.is_finite() && pos(*t) && pos(*p) && x.is_finite() {
            Ok(x)
        } else {
            ln_phi_shift(*c, *t, *p)
        };
    }
}
