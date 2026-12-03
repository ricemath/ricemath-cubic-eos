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

/// Given an absent component with an opposing Wilson sign, when flashed, then it cannot change phase.
#[test]
fn flash_ignores_zero_feed_sign() {
    use ricemath_cubic_eos::{Component, FLASH_WORK, FlashPhase, Mixture, pt_flash};
    let components = [
        Component {
            tc: 1.0_f64,
            pc: 1e6,
            omega: 0.0,
        },
        Component {
            tc: 2.0,
            pc: 1e6,
            omega: 0.0,
        },
    ];
    let mix = Mixture::new(Family::Pr, &components, &[]).unwrap();
    for (feed, expected) in [
        ([1.0, 0.0], FlashPhase::Vapor),
        ([0.0, 1.0], FlashPhase::Liquid),
    ] {
        let (mut work, mut x, mut y) = ([0.0; FLASH_WORK * 2], [0.0; 2], [0.0; 2]);
        let flash = pt_flash(&mix, &feed, 1.5, 1e6, &mut work, &mut x, &mut y).unwrap();
        assert_eq!(flash.phase, expected);
        assert_eq!(flash.iterations, 1);
        assert_eq!(x, feed);
        assert_eq!(y, feed);
    }
}

/// Given almost identical components with opposing Wilson signs, when phases coincide, then Single is reported.
#[test]
fn flash_trivial_solution() {
    use ricemath_cubic_eos::{
        Component, FLASH_WORK, FlashPhase, Mixture, pt_flash, wilson_pressure,
    };
    let components = [
        Component {
            tc: 1.0_f64,
            pc: 1e6,
            omega: 0.0,
        },
        Component {
            tc: 1.0 + 1.0 / 1_048_576.0,
            pc: 1e6,
            omega: 0.0,
        },
    ];
    let mix = Mixture::new(Family::Pr, &components, &[]).unwrap();
    let p = libm::sqrt(
        wilson_pressure(&components[0], 1.0).unwrap()
            * wilson_pressure(&components[1], 1.0).unwrap(),
    );
    let (mut work, mut x, mut y) = ([0.0; FLASH_WORK * 2], [0.0; 2], [0.0; 2]);
    let flash = pt_flash(&mix, &[1.0, 1.0], 1.0, p, &mut work, &mut x, &mut y).unwrap();
    assert_eq!(flash.phase, FlashPhase::Single);
    assert_eq!(flash.iterations, 1);
    assert!(flash.v.is_nan());
    assert_eq!(x, [0.5, 0.5]);
    assert_eq!(x, y);
    assert_eq!(flash.z_liquid.to_bits(), flash.z_vapor.to_bits());
}

/// Given symmetric trace feeds that normalize to zero, when solving, then the exact midpoint survives.
#[test]
fn rachford_rice_zero_residual_and_derivative() {
    let tiny = f64::from_bits(1);
    let v = rachford_rice(&[tiny, tiny, f64::MAX / 2.0], &[2.0, 0.5, 1.0]).unwrap();
    assert_eq!(v.to_bits(), 0.5_f64.to_bits());
}

/// Given dyadic offsets on both sides of one, when solved, then the binary balance fixes V.
#[test]
fn binary_both_poles() {
    for left in 1..=12 {
        for right in -12..=12 {
            let positive = 2.0_f64.powi(right);
            let negative = 2.0_f64.powi(-left);
            for numerator in 1..16 {
                let first = f64::from(numerator) / 16.0;
                let expected = first / negative - (1.0 - first) / positive;
                let actual =
                    rachford_rice(&[first, 1.0 - first], &[1.0 + positive, 1.0 - negative])
                        .unwrap();
                assert!(
                    (actual - expected).abs()
                        <= 64.0 * f64::EPSILON * (first / negative + (1.0 - first) / positive),
                    "left={left} right={right} feed={first}: {actual} != {expected}"
                );
            }
        }
    }
}

/// Given exactly representable binary roots, when Newton reaches a bracket endpoint, then result bits agree.
#[test]
fn rachford_rice_exact_endpoint_bits() {
    for (numerator, scale) in [(1, 1.0), (16, 7.0), (18, 1.0), (19, 1.0)] {
        let first = f64::from(numerator) / 32.0;
        let expected = first * 2.0 - (1.0 - first) * 65_536.0;
        let actual = rachford_rice(
            &[scale * first, scale * (1.0 - first)],
            &[1.0 + 1.0 / 65_536.0, 0.5],
        )
        .unwrap();
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

/// Given an inert third component, when solving the binary balance, then the rounded exact root is retained.
#[test]
fn rachford_rice_inert_component_bits() {
    for (first, second, positive, negative) in [(1, 19, 1.0 / 4096.0, 0.5), (6, 21, 2.0, 0.5)] {
        let total = f64::from(first + second);
        let expected = (f64::from(first) / negative - f64::from(second) / positive) / total;
        let feed = [
            f64::from(first) / 32.0,
            f64::from(second) / 32.0,
            f64::from(32 - first - second) / 32.0,
        ];
        let actual = rachford_rice(&feed, &[1.0 + positive, 1.0 - negative, 1.0]).unwrap();
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

/// Given an absent component whose pole lies on an iterate, when solving, then zero feed stays inert.
#[test]
fn rachford_rice_absent_component_pole() {
    let expected = rachford_rice(&[5.0_f64, 1.0], &[1.0625, 0.5]).unwrap();
    let actual = rachford_rice(&[5.0_f64, 1.0, 0.0], &[1.0625, 0.5, 2.0]).unwrap();
    assert_eq!(actual.to_bits(), expected.to_bits());
}

/// Given a physical root rounded to B, when filtering admissible roots, then equality is rejected.
#[test]
fn rounded_root_equal_to_b() {
    assert!(matches!(
        z_roots(Family::VanDerWaals, 2.0_f64.powi(100), 1.0),
        Err(ricemath_cubic_eos::Error::NoValue { .. })
    ));
    assert!(matches!(
        z_roots(Family::VanDerWaals, 2.0_f32.powi(40), 1.0),
        Err(ricemath_cubic_eos::Error::NoValue { .. })
    ));
}

/// Given an oracle liquid root, when deflating, then the cancellation-resistant quadratic keeps its bits.
#[test]
fn deflated_root_oracle_bits() {
    let mut checked = 0;
    for line in include_str!("fixtures/values.tsv")
        .lines()
        .filter(|line| line.starts_with("z_roots\t"))
    {
        let row: Vec<_> = line.split('\t').collect();
        let number = |i: usize| row[i].parse::<f64>().unwrap();
        if row[8] == "-"
            && number(1).to_bits() == 0.0_f64.to_bits()
            && number(2).to_bits() == 0.05_f64.to_bits()
            && number(3).to_bits() == 0.01_f64.to_bits()
            && number(4).to_bits() == 1.0_f64.to_bits()
        {
            let roots = z_roots(Family::VanDerWaals, number(2), number(3)).unwrap();
            assert_eq!(roots.z[0].to_bits(), number(9).to_bits());
            checked += 1;
        }
    }
    assert_eq!(checked, 1);
}

/// Given states near Gibbs equality, when selecting stable, then rounding preserves ordering and first-on-tie.
#[test]
fn stable_gibbs_rounding_and_tie() {
    // The last state has equal rounded Gibbs values; the smallest root wins that tie.
    for (a_bits, b_bits, expected) in [
        (1_018_828_773, 994_050_048, Phase::Liquid),
        (1_031_670_263, 1_008_730_112, Phase::Vapor),
        (1_036_762_233, 1_016_070_144, Phase::Liquid),
    ] {
        let (a, b) = (f32::from_bits(a_bits), f32::from_bits(b_bits));
        let stable = z_phase(Family::VanDerWaals, a, b, Phase::Stable).unwrap();
        let expected = z_phase(Family::VanDerWaals, a, b, expected).unwrap();
        assert_eq!(stable.to_bits(), expected.to_bits());
    }
}
