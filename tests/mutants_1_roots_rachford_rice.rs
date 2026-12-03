//! Exact binary-mixture and excluded-volume boundary regressions.
use ricemath_cubic_eos::{Family, Phase, rachford_rice, z_phase, z_roots};

/// Given K=(2, 1/2), when the feed varies, then V=3*z1-1, including both endpoints.
#[test]
fn binary_exact_fractions() {
    for numerator in 1..64 {
        let fraction = f64::from(numerator) / 64.0;
        let expected = 3.0 * fraction - 1.0;
        let actual = rachford_rice(&[fraction, 1.0 - fraction], &[2.0, 0.5]).unwrap();
        assert!((actual - expected).abs() <= 4.0 * f64::EPSILON * expected.abs().max(1.0));
        let fraction = f32::from(u8::try_from(numerator).unwrap()) / 64.0;
        let expected = 3.0 * fraction - 1.0;
        let actual = rachford_rice(&[fraction, 1.0 - fraction], &[2.0, 0.5]).unwrap();
        assert!((actual - expected).abs() <= 4.0 * f32::EPSILON * expected.abs().max(1.0));
    }
}

/// Given zero attraction, when B is exactly representable, then only Z=1+B is admissible.
#[test]
fn roots_at_excluded_volume() {
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for b in [0.125_f64, 0.5, 1.0, 2.0] {
            let roots = z_roots(family, 0.0, b).unwrap();
            assert_eq!(roots.count, 1, "{family:?} B={b}");
            assert!((roots.z[0] - (1.0 + b)).abs() <= 4.0 * f64::EPSILON * (1.0 + b));
            for phase in [Phase::Liquid, Phase::Vapor, Phase::Stable] {
                assert_eq!(
                    z_phase(family, 0.0, b, phase).unwrap().to_bits(),
                    roots.z[0].to_bits()
                );
            }
        }
    }
}

/// Given binary feeds and dyadic K offsets, when solved, then the exact linear root is retained.
#[test]
fn binary_scaled_poles() {
    for exponent in -8..=8 {
        let offset = 2.0_f64.powi(exponent);
        for numerator in 1..32 {
            let first = f64::from(numerator) / 32.0;
            // Cross-multiplication of the two-component balance cancels its quadratic term.
            let expected = 2.0 * first - (1.0 - first) / offset;
            for scale in [1.0, 8.0] {
                let actual = rachford_rice(
                    &[scale * first, scale * (1.0 - first)],
                    &[1.0 + offset, 0.5],
                )
                .unwrap();
                assert!(
                    (actual - expected).abs() <= 8.0 * f64::EPSILON * expected.abs().max(1.0),
                    "offset={offset} first={first} actual={actual} expected={expected}"
                );
            }
        }
    }
}
