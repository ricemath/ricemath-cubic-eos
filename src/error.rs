//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, outside the domain of the function, a slice
    /// of the wrong length, or a work slice that is too short.
    InvalidInput {
        /// The name of the argument, as in the signature (`"t"`, `"x"`, `"kij"`, `"work"`,
        /// ...), or the name of the field of a component (`"tc"`, `"pc"`, `"omega"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but the result is not a finite value of the type (an
    /// overflow), or no root of the cubic is greater than `B`.
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration (Rachford-Rice, the flash) did not meet its stop rule within its limit of
    /// steps.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that a slice has at least `need` entries (a work or output slice).
pub(crate) fn check_min_len(name: &'static str, len: usize, need: usize) -> Result<(), Error> {
    if len >= need {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "the slice is too short",
        })
    }
}

/// Checks a slice of mole fractions (or amounts): exactly `n` entries, each finite and at
/// least 0, and a sum greater than 0. Returns the sum (added in index order); the functions
/// use `x_i / sum`, so the fractions need not add up to 1.
pub(crate) fn check_fractions<T: Float>(name: &'static str, x: &[T], n: usize) -> Result<T, Error> {
    let bad = Error::InvalidInput {
        name,
        reason: "needs one finite entry >= 0 for each component and a sum > 0",
    };
    if x.len() != n {
        return Err(bad);
    }
    let mut sum = T::ZERO;
    for &v in x {
        if !(v.is_finite() && v >= T::ZERO) {
            return Err(bad);
        }
        sum = sum + v;
    }
    if sum > T::ZERO && sum.is_finite() {
        Ok(sum)
    } else {
        Err(bad)
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (an overflow).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_fractions, check_min_len, check_positive, value};

    #[test]
    fn checks() {
        assert_eq!(check_positive("t", 2.5_f64), Ok(()));
        assert!(matches!(
            check_positive("t", 0.0_f64),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(check_positive("t", f32::NAN).is_err());
        assert!(check_positive("t", f64::INFINITY).is_err());
        assert_eq!(check_finite("v", -3.0_f64), Ok(()));
        assert!(check_finite("v", f64::NEG_INFINITY).is_err());
        assert_eq!(check_min_len("work", 6, 6), Ok(()));
        assert!(matches!(
            check_min_len("work", 5, 6),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[test]
    fn fractions() {
        assert_eq!(check_fractions("x", &[0.25_f64, 0.5], 2), Ok(0.75));
        assert_eq!(check_fractions("x", &[0.0_f32, 2.0], 2), Ok(2.0));
        for bad in [
            &[0.5_f64][..],
            &[0.5, -0.1],
            &[0.0, 0.0],
            &[f64::NAN, 1.0],
            &[f64::MAX, f64::MAX],
        ] {
            assert!(matches!(
                check_fractions("x", bad, 2),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "t",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input t: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
