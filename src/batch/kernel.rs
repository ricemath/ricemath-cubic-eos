//! Lane kernels. The scalar kernel runs the scalar function on each lane, in order.

use crate::{Error, Family, Float, alpha, ln_phi_shift, m_factor};

/// The name of the kernel in use: `"neon"` with the feature `simd` on ARM64 (x86-64 has no AVX2 kernel: each was slower than the plain loop),
/// else `"scalar"`.
///
/// # Usage
///
/// Call it to log which kernel a batch function uses.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "neon"].contains(&ricemath_cubic_eos::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// [`m_factor_batch`](super::m_factor_batch) runs this kernel.
///
/// Further reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// Method: `docs/methods/kernel.md#batch_kernel`.
/// - This crate defines the method; see the method page.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::active() {
        return "neon";
    }
    "scalar"
}

pub(super) fn m_factor_lanes<T: Float>(family: Family, omega: &[T], out: &mut [Result<T, Error>]) {
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::active() {
        return crate::simd::m_factor_lanes(family, omega, out);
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
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::active() {
        return crate::simd::alpha_lanes(family, omega, tr, out);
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
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::active() {
        return crate::simd::ln_phi_shift_lanes(c, t, p, out);
    }
    for (((c, t), p), r) in c.iter().zip(t).zip(p).zip(out) {
        *r = ln_phi_shift(*c, *t, *p);
    }
}
