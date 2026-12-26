//! Batch functions: slices in, slices out. Each lane has the bits (or the error) of the
//! scalar function for that element. Lanes run in chunks of at most [`CHUNK`] on the stack;
//! nothing is allocated.

mod kernel;

use crate::{Error, Family, Float};
use core::fmt;

pub use kernel::batch_kernel;

/// Force the scalar kernel on or off (test hook; feature `simd`).
///
/// # Usage
///
/// Tests call it to compare the kernels.
///
/// # Examples
///
/// ```
/// ricemath_cubic_eos::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_cubic_eos::batch::batch_kernel(), "scalar");
/// ricemath_cubic_eos::batch::force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// [`batch_kernel`] names the kernel in use.
///
/// Further reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// Method: `docs/methods/kernel.md#force_scalar_kernel`.
/// - This crate defines the method; see the method page.
#[cfg(feature = "simd")]
#[doc(hidden)]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::force_scalar(on);
}

/// The most lanes that one kernel call handles.
pub const CHUNK: usize = 64;

/// A batch slice has the wrong length. The output is not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The name of the slice that has the wrong length.
    pub name: &'static str,
    /// The length that the batch needs.
    pub expected: usize,
    /// The length that the caller gave.
    pub got: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "slice {}: length {} (need {})",
            self.name, self.got, self.expected
        )
    }
}

fn check(name: &'static str, expected: usize, got: usize) -> Result<(), BatchError> {
    if expected == got {
        Ok(())
    } else {
        Err(BatchError {
            name,
            expected,
            got,
        })
    }
}

/// [`m_factor`](crate::eos::m_factor)(crate::m_factor) for each element of `omega`; lane `i` of `out` is the
/// scalar result for `omega[i]`.
///
/// # Usage
///
/// Use it for a list of components.
///
/// # Errors
///
/// [`BatchError`] when `out.len() != omega.len()`; `out` is then not written. A bad lane gives
/// the scalar error in its own lane.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Error, batch::m_factor_batch};
/// let mut out = [Ok(0.0_f64); 2];
/// m_factor_batch(Family::Pr, &[0.0, 0.1], &mut out).unwrap();
/// assert_eq!(out[0], Ok(0.37464));
/// ```
///
/// # See also
///
/// [`m_factor`](crate::eos::m_factor)(crate::m_factor) is the single-value function.
///
/// Further reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// Same method as [`m_factor`](crate::eos::m_factor); no separate source.
pub fn m_factor_batch<T: Float>(
    family: Family,
    omega: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check("out", omega.len(), out.len())?;
    for (o, r) in omega.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
        kernel::m_factor_lanes(family, o, r);
    }
    Ok(())
}

/// [`alpha`](crate::eos::alpha)(crate::alpha()) for each pair `(omega[i], tr[i])`.
///
/// # Usage
///
/// Use it for many states of many components.
///
/// # Errors
///
/// [`BatchError`] when `tr` or `out` is not as long as `omega`; `out` is then not written. A
/// bad lane gives the scalar error in its own lane.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Error, batch::alpha_batch};
/// let mut out = [Ok(0.0_f64); 1];
/// alpha_batch(Family::Pr, &[0.2], &[1.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(1.0));
/// ```
///
/// # See also
///
/// [`alpha`](crate::eos::alpha)(crate::alpha()) is the single-value function.
///
/// Further reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// Same method as [`alpha`](crate::eos::alpha); no separate source.
pub fn alpha_batch<T: Float>(
    family: Family,
    omega: &[T],
    tr: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check("tr", omega.len(), tr.len())?;
    check("out", omega.len(), out.len())?;
    for ((o, t), r) in omega
        .chunks(CHUNK)
        .zip(tr.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK))
    {
        kernel::alpha_lanes(family, o, t, r);
    }
    Ok(())
}

/// [`ln_phi_shift`](crate::volume::ln_phi_shift)(crate::ln_phi_shift) for each triple `(c[i], t[i], p[i])`.
///
/// # Usage
///
/// Use it for many volume shifts.
///
/// # Errors
///
/// [`BatchError`] when `t`, `p` or `out` is not as long as `c`; `out` is then not written. A
/// bad lane gives the scalar error in its own lane.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Error, batch::ln_phi_shift_batch};
/// let mut out = [Ok(0.0_f64); 1];
/// ln_phi_shift_batch(&[3e-5], &[300.0], &[1e5], &mut out).unwrap();
/// assert!(out[0].unwrap() < 0.0);
/// ```
///
/// # See also
///
/// [`ln_phi_shift`](crate::volume::ln_phi_shift)(crate::ln_phi_shift) is the single-value function.
///
/// Further reading: [Single instruction, multiple data](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// Same method as [`ln_phi_shift`](crate::volume::ln_phi_shift); no separate source.
pub fn ln_phi_shift_batch<T: Float>(
    c: &[T],
    t: &[T],
    p: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check("t", c.len(), t.len())?;
    check("p", c.len(), p.len())?;
    check("out", c.len(), out.len())?;
    let lanes = c.chunks(CHUNK).zip(t.chunks(CHUNK)).zip(p.chunks(CHUNK));
    for (((c, t), p), r) in lanes.zip(out.chunks_mut(CHUNK)) {
        kernel::ln_phi_shift_lanes(c, t, p, r);
    }
    Ok(())
}
