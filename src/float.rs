//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The cosine of an angle in radians (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The arc cosine in radians, in `[0, pi]` (libm).
    #[must_use]
    fn acos(self) -> Self;
    /// `self * a + b` with one rounding (libm `fma`).
    #[must_use]
    fn mul_add(self, a: Self, b: Self) -> Self;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $pi:expr, $from:path, $to:path, $sqrt:path, $cbrt:path, $exp:path,
     $ln:path, $ln1p:path, $cos:path, $acos:path, $fma:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn cbrt(self) -> Self {
                $cbrt(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn acos(self) -> Self {
                $acos(self)
            }
            #[inline]
            fn mul_add(self, a: Self, b: Self) -> Self {
                $fma(self, a, b)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
fn f32_from_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = match exponent {
        // Preserve infinities; retain the high NaN payload bits and quiet NaNs.
        0x7ff => 0x7f80_0000 | (fraction >> 29) | if fraction == 0 { 0 } else { 0x0040_0000 },
        1151.. => 0x7f80_0000,
        // Binary64 exponents below -150 round to signed zero in binary32.
        0..=872 => 0,
        _ => {
            let significand = (1 << 52) | fraction;
            // Normal results discard 29 bits. Subnormal results discard more.
            let shift = if exponent < 897 { 926 - exponent } else { 29 };
            let halfway = 1_u64 << (shift - 1);
            let retained = significand >> shift;
            let discarded = significand & ((1_u64 << shift) - 1);
            let rounded = retained
                + u64::from(discarded > halfway || (discarded == halfway && retained & 1 != 0));
            // Adding the hidden bit also handles carries into the next exponent,
            // including subnormal-to-normal rounding and overflow to infinity.
            if exponent < 897 {
                rounded
            } else {
                ((exponent - 897) << 23) + rounded
            }
        }
    };
    // The packed result occupies exactly 32 bits; extract them without a cast.
    let [a, b, c, d, ..] = (sign | magnitude).to_le_bytes();
    f32::from_bits(u32::from_le_bytes([a, b, c, d]))
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    u32,
    core::f32::consts::PI,
    f32_from_f64,
    f64::from,
    libm::sqrtf,
    libm::cbrtf,
    libm::expf,
    libm::logf,
    libm::log1pf,
    libm::cosf,
    libm::acosf,
    libm::fmaf
);
impl_float!(
    f64,
    u64,
    core::f64::consts::PI,
    f64_from_f64,
    f64_from_f64,
    libm::sqrt,
    libm::cbrt,
    libm::exp,
    libm::log,
    libm::log1p,
    libm::cos,
    libm::acos,
    libm::fma
);

#[cfg(test)]
mod tests {
    use super::Float;

    /// Given the narrowing helper, when inspected, then it needs no lint exception.
    #[test]
    fn narrowing_has_no_lint_exception() {
        assert!(!include_str!("float.rs").contains(concat!("#[ex", "pect")));
    }

    /// Given rounding boundaries, when narrowed, then ties select the even significand.
    #[test]
    fn narrowing_rounds_boundaries_and_preserves_special_values() {
        for bits in [
            0_u32,
            1,
            2,
            0x007f_ffff,
            0x0080_0000,
            0x3f80_0000,
            0x3f80_0001,
            0x7f7f_fffe,
        ] {
            let lower = f64::from(f32::from_bits(bits));
            let upper = f64::from(f32::from_bits(bits + 1));
            let middle = f64::midpoint(lower, upper);
            for (input, expected) in [
                (lower, bits),
                (upper, bits + 1),
                (middle, bits + (bits & 1)),
                (f64::from_bits(middle.to_bits() - 1), bits),
                (f64::from_bits(middle.to_bits() + 1), bits + 1),
            ] {
                assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
                assert_eq!(
                    <f32 as Float>::from_f64(-input).to_bits(),
                    expected | 0x8000_0000
                );
            }
        }
        for (input, expected) in [
            (0.0, 0),
            (-0.0, 0x8000_0000),
            (f64::INFINITY, 0x7f80_0000),
            (f64::NEG_INFINITY, 0xff80_0000),
            (f64::MAX, 0x7f80_0000),
            (f64::MIN_POSITIVE, 0),
            (f64::from_bits(1), 0),
            (f64::from_bits(0x47ef_ffff_f000_0000), 0x7f80_0000),
            (f64::from_bits(0x47ef_ffff_efff_ffff), 0x7f7f_ffff),
        ] {
            assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
        }
        for bits in [
            0x7ff0_0000_0000_0001,
            0x7ff8_2468_a000_0000,
            0xfff0_0000_0000_0001,
        ] {
            assert!(<f32 as Float>::from_f64(f64::from_bits(bits)).is_nan());
        }
    }

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::cbrt(-27.0_f32), -3.0));
        assert!(same(Float::cbrt(8.0_f64), 2.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::acos(1.0_f64), 0.0));
        assert!((Float::acos(-1.0_f32) - core::f32::consts::PI).abs() <= f32::EPSILON * 4.0);
        assert!(same(Float::mul_add(2.0_f64, 3.0, 1.0), 7.0));
        assert!(same(Float::mul_add(0.5_f32, 4.0, -2.0), 0.0));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
    }
}
