//! Boundary tests for `f32_from_f64` (through `Float::from_f64`): quiet NaN bit, infinity, and
//! round-to-nearest-even ties. Expected bits come from IEEE 754 layouts, worked out by hand.
use ricemath_cubic_eos::Float;

fn f32_bits(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

#[test]
fn f32_from_f64_infinity_and_nan_payloads() {
    assert_eq!(f32_bits(0x7ff0_0000_0000_0000), 0x7f80_0000);
    assert_eq!(f32_bits(0xfff0_0000_0000_0000), 0xff80_0000);
    // Fraction bit 51 only: already the quiet bit; the quiet NaN keeps it set.
    assert_eq!(f32_bits(0x7ff8_0000_0000_0000), 0x7fc0_0000);
    // Fraction bit 29 only (signalling): payload 1 survives and the quiet bit is added.
    assert_eq!(f32_bits(0x7ff0_0000_2000_0000), 0x7fc0_0001);
    // Quiet bit and payload bit together.
    assert_eq!(f32_bits(0x7ff8_0000_2000_0000), 0x7fc0_0001);
}

#[test]
fn f32_from_f64_ties_round_to_even() {
    assert_eq!(f32_bits(0x3ff0_0000_1000_0000), 0x3f80_0000); // tie, retained even: down
    assert_eq!(f32_bits(0x3ff0_0000_3000_0000), 0x3f80_0002); // tie, retained odd: up
    assert_eq!(f32_bits(0x3ff0_0000_1000_0001), 0x3f80_0001); // above the tie: up
    assert_eq!(f32_bits(0x3ff0_0000_0fff_ffff), 0x3f80_0000); // below the tie: down
    assert_eq!(f32_bits(0xbff0_0000_3000_0000), 0xbf80_0002); // sign kept
}
