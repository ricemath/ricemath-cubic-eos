//! Lane kernels. The scalar kernel runs the scalar function on each lane, in order.

use crate::{Error, Family, Float, alpha, ln_phi_shift, m_factor};

/// The name of the kernel in use: always `"scalar"` in this build.
///
/// # Usage
///
/// Call it to log which kernel a batch function uses.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_cubic_eos::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// [`m_factor_batch`](super::m_factor_batch) runs this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

pub(super) fn m_factor_lanes<T: Float>(family: Family, omega: &[T], out: &mut [Result<T, Error>]) {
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
    for (((c, t), p), r) in c.iter().zip(t).zip(p).zip(out) {
        *r = ln_phi_shift(*c, *t, *p);
    }
}
