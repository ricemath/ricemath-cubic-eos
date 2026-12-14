//! Lane kernels. The scalar kernel runs the scalar function on each lane, in order.

use crate::{Error, Family, Float, alpha, ln_phi_shift, m_factor};

/// The name of the kernel in use: `"avx2"` when the feature `simd` is on and the processor has
/// AVX2, else `"scalar"`.
///
/// # Usage
///
/// Call it to log which kernel a batch function uses.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_cubic_eos::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// [`m_factor_batch`](super::m_factor_batch) runs this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::simd_x86_64::active() {
        return "avx2";
    }
    "scalar"
}

/// Force the scalar kernel on the calling thread (`true`) or let the run-time check choose
/// (`false`). A test hook: both kernels give the same bits.
///
/// # Usage
///
/// Call it in a test to compare the two kernels. It exists with the feature `simd` on `x86_64`.
///
/// # Examples
///
/// ```
/// #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
/// ricemath_cubic_eos::batch::force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// [`batch_kernel`] names the kernel in use.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
pub fn force_scalar_kernel(on: bool) {
    crate::simd_x86_64::force_scalar(on);
}

pub(super) fn m_factor_lanes<T: Float>(family: Family, omega: &[T], out: &mut [Result<T, Error>]) {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::simd_x86_64::active() {
        return crate::simd_x86_64::m_factor_lanes(family, omega, out);
    }
    for (o, r) in omega.iter().zip(out) {
        *r = m_factor(family, *o);
    }
}

pub(super) fn alpha_lanes<T: Float>(
    family: Family,
    omega: &[T],
    tr: &[T],
    out: &mut [Result<T, Error>],
) {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::simd_x86_64::active() {
        return crate::simd_x86_64::alpha_lanes(family, omega, tr, out);
    }
    for ((o, t), r) in omega.iter().zip(tr).zip(out) {
        *r = alpha(family, *o, *t);
    }
}

pub(super) fn ln_phi_shift_lanes<T: Float>(
    c: &[T],
    t: &[T],
    p: &[T],
    out: &mut [Result<T, Error>],
) {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if crate::simd_x86_64::active() {
        return crate::simd_x86_64::ln_phi_shift_lanes(c, t, p, out);
    }
    for (((c, t), p), r) in c.iter().zip(t).zip(p).zip(out) {
        *r = ln_phi_shift(*c, *t, *p);
    }
}
