//! Boundary tests at the places of the 19 mutants that `docs/mutants/10-float-rachford-rice.md`
//! lists as equivalent. Each test runs the real code exactly at the boundary that a mutant moves
//! (`<` to `<=`, `>` to `>=`, `*` to `/`) and checks the value that a user can see. The mutants give
//! the same value there; the document gives the code fact for each one. The expected values come
//! from exact mathematics (IEEE 754 layouts, a Rachford-Rice root solved by hand).
use ricemath_cubic_eos::{Component, Error, Family, Float, MIX_WORK, Mixture};
use ricemath_cubic_eos::{rachford_rice, residual_enthalpy};

/// The `f32` bits that `Float::from_f64` gives for the `f64` with bits `bits`.
fn f32_bits(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

// `f32_from_f64`, lines with `exponent < 897`: a binary64 exponent field of 897 is 2^-126, the
// smallest normal binary32 value (exponent field 1).
#[test]
fn f32_from_f64_at_smallest_normal_exponent() {
    // 2^-126 exactly: binary32 bits 0x0080_0000.
    assert_eq!(f32_bits(0x3810_0000_0000_0000), 0x0080_0000);
    // The negative value keeps its sign bit (sign | magnitude).
    assert_eq!(f32_bits(0xb810_0000_0000_0000), 0x8080_0000);
    // 2^-126 (1 + 2^-23): the lowest kept fraction bit is fraction bit 29.
    assert_eq!(f32_bits(0x3810_0000_2000_0000), 0x0080_0001);
    // The largest binary64 value with this exponent rounds up to 2^-125 (carry into the exponent).
    assert_eq!(f32_bits(0x381f_ffff_ffff_ffff), 0x0100_0000);
    // One exponent step lower (896) is subnormal in binary32: 2^-127 is 0x0040_0000.
    assert_eq!(f32_bits(0x3800_0000_0000_0000), 0x0040_0000);
}

// `rachford_rice`, the K bounds (`ki < k_min`, `ki > k_max`) with equal K values. With z = (1/2,
// 1/2) and K = (1/2, 2) the root of 1/2 (-1/2)/(1 - v/2) + 1/2 (1)/(1 + v) = 0 is v = 1/2 exactly,
// and the first step evaluates g(1/2) = -1/3 + 1/3 = 0 in binary arithmetic, so the result is 1/2.
#[test]
fn rachford_rice_equal_k_values_give_the_same_root() {
    let v = rachford_rice(&[0.5_f64, 0.5], &[0.5, 2.0]).unwrap();
    assert_eq!(v.to_bits(), 0.5_f64.to_bits());
    // The same feed split over two equal minimum K values and two equal maximum K values.
    let v = rachford_rice(&[0.25_f64, 0.25, 0.25, 0.25], &[0.5, 0.5, 2.0, 2.0]).unwrap();
    assert_eq!(v.to_bits(), 0.5_f64.to_bits());
    let v = rachford_rice(&[0.25_f32, 0.25, 0.25, 0.25], &[0.5, 0.5, 2.0, 2.0]).unwrap();
    assert_eq!(v.to_bits(), 0.5_f32.to_bits());
}

// `terms` in `src/residual.rs`, the length check `MIX_WORK * n` of `work`: one entry short gives
// the error for `work`; the exact length is accepted.
#[test]
fn residual_work_length_at_the_limit() {
    let c = [
        Component {
            tc: 190.6_f64,
            pc: 4.6e6,
            omega: 0.011,
        },
        Component {
            tc: 305.3,
            pc: 4.9e6,
            omega: 0.099,
        },
    ];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let x = [0.5, 0.5];
    let mut short = [0.0; 2 * MIX_WORK - 1];
    let err = residual_enthalpy(&mix, &x, 300.0, 1.0e5, 0.99, &mut short).unwrap_err();
    assert!(
        matches!(err, Error::InvalidInput { name: "work", .. }),
        "{err:?}"
    );
    let mut exact = [0.0; 2 * MIX_WORK];
    assert!(
        residual_enthalpy(&mix, &x, 300.0, 1.0e5, 0.99, &mut exact)
            .unwrap()
            .is_finite()
    );
}
