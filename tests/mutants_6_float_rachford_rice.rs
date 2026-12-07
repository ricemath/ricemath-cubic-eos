//! Tests that kill mutants of `src/float.rs` (`f32_from_f64`) and `src/mixing.rs`
//! (`mixture_d2a_dt2`). The equivalent mutants are listed in `docs/mutants/6-float-rachford-rice.md`.
use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
use ricemath_cubic_eos::{Component, Error, Family, Float, MIX_WORK, Mixture};

/// The `f32` bits that `Float::from_f64` gives for the `f64` with bits `bits`.
fn f32_bits(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

// The documented NaN rule: keep the sign, keep the high 23 payload bits (fraction >> 29) and set
// the quiet bit 0x0040_0000. The expected bits follow from the IEEE 754 binary64 and binary32
// layouts of the input bits, not from the conversion code.
#[test]
fn quiet_nan_keeps_its_quiet_bit() {
    // Quiet NaN with payload 1 in the low bit: the quiet bit is set in the input already.
    assert_eq!(f32_bits(0x7ff8_0000_0000_0001), 0x7fc0_0000);
    assert!(<f32 as Float>::from_f64(f64::from_bits(0x7ff8_0000_0000_0001)).is_nan());
    // Quiet NaN with the highest kept payload bit below the quiet bit, and a negative sign.
    assert_eq!(f32_bits(0xfffc_0000_2000_0000), 0xffe0_0001);
}

#[test]
fn nan_low_payload_bits_are_dropped() {
    // The three lowest fraction bits are below the 29 bits that binary32 drops.
    assert_eq!(f32_bits(0x7ff0_0000_0000_0007), 0x7fc0_0000);
    assert_eq!(f32_bits(0x7ff0_0000_1fff_ffff), 0x7fc0_0000);
    // The lowest kept payload bit is fraction bit 29.
    assert_eq!(f32_bits(0x7ff0_0000_2000_0000), 0x7fc0_0001);
    // Infinities stay infinities with their sign.
    assert_eq!(f32_bits(f64::INFINITY.to_bits()), f32::INFINITY.to_bits());
    assert_eq!(
        f32_bits(f64::NEG_INFINITY.to_bits()),
        f32::NEG_INFINITY.to_bits()
    );
}

/// Given a temperature far above the critical temperature, where `1 + m (1 - sqrt(T / Tc)) < 0`,
/// when `mixture_d2a_dt2` runs, then it returns the `t` input error.
#[test]
fn d2a_dt2_rejects_negative_sqrt_alpha() {
    let comps = [Component {
        tc: 300.0_f64,
        pc: 4e6,
        omega: 0.1,
    }];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let mut work = [0.0; MIX_WORK];
    // sqrt(T / Tc) = 10 and m > 0.3, so 1 + m (1 - 10) < 0.
    let err = mixture_d2a_dt2(&mix, &[1.0], 30_000.0, &mut work).unwrap_err();
    assert!(
        matches!(err, Error::InvalidInput { name: "t", .. }),
        "{err:?}"
    );
    // Same for f32.
    let comps32 = [Component {
        tc: 300.0_f32,
        pc: 4e6,
        omega: 0.1,
    }];
    let mix32 = Mixture::new(Family::Pr, &comps32, &[]).unwrap();
    let mut work32 = [0.0_f32; MIX_WORK];
    let err = mixture_d2a_dt2(&mix32, &[1.0], 30_000.0, &mut work32).unwrap_err();
    assert!(
        matches!(err, Error::InvalidInput { name: "t", .. }),
        "{err:?}"
    );
    // Below the critical temperature the same mixture has a finite, positive value.
    let ok = mixture_d2a_dt2(&mix, &[1.0], 250.0, &mut work).unwrap();
    assert!(ok.is_finite() && ok > 0.0, "{ok}");
}
