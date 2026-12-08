//! Tests that kill mutants of `src/fugacity.rs` (row 7): start guards, brackets and scale invariance.
use ricemath_cubic_eos::fugacity::{
    SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure, saturation_temperature,
    stability_test,
};
use ricemath_cubic_eos::{Component, Error, Family, Float, MIX_WORK, Mixture};

const FAMILIES: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];

fn component<T: Float>(tc: f64, pc: f64, omega: f64) -> Component<T> {
    Component {
        tc: T::from_f64(tc),
        pc: T::from_f64(pc),
        omega: T::from_f64(omega),
    }
}

/// Given the work layout `MIX_WORK * n` scratch plus K, liquid and vapor `ln phi` (`n` each),
/// when the constant is read, then it is exactly `MIX_WORK + 3`, and one entry less is refused.
#[test]
fn saturation_work_is_mix_work_plus_three() {
    assert_eq!(SATURATION_WORK, MIX_WORK + 3);
    let c = [
        component::<f64>(190.6, 4.6e6, 0.011),
        component(305.3, 4.9e6, 0.1),
    ];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let mut work = vec![0.0; SATURATION_WORK * 2 - 1];
    let err = bubble_pressure(&mix, &[1.0, 1.0], 180.0, &mut work, &mut [0.0; 2]).unwrap_err();
    assert!(
        matches!(err, Error::InvalidInput { name: "work", .. }),
        "{err}"
    );
}

/// Given a temperature so small that `(R t)^2` underflows, when the saturation pressure is
/// asked, then the answer is the documented `NoValue` for unrepresentable parameters.
#[test]
fn saturation_pressure_unrepresentable_parameters() {
    for family in FAMILIES {
        let c = component::<f64>(190.6, 4.6e6, 0.011);
        let err = saturation_pressure(family, &c, 1e-300).unwrap_err();
        assert_eq!(
            err,
            Error::NoValue {
                reason: "saturation parameters not representable"
            },
            "{family:?}"
        );
    }
}

/// Given very low reduced temperatures (the Wilson start is below the bracket), when the
/// saturation pressure is solved, then the result stays in the bracket `[pc / sqrt(MAX), pc)`.
fn low_temperature_bracket<T: Float>(trs: &[f64]) {
    for family in FAMILIES {
        for omega in [0.011, 0.5, 1.2] {
            let c = component::<T>(190.6, 4.6e6, omega);
            let floor = c.pc / (T::MAX.ln() * T::HALF).exp();
            for &tr in trs {
                let t = c.tc * T::from_f64(tr);
                let p = saturation_pressure(family, &c, t)
                    .unwrap_or_else(|e| panic!("{family:?} {omega} {tr}: {e}"));
                let low = floor * (T::ONE - T::from_f64(8.0) * T::EPSILON);
                assert!(
                    p >= low && p < c.pc,
                    "{family:?} {omega} {tr}: {p} < {floor}"
                );
            }
        }
    }
}

#[test]
fn saturation_pressure_low_temperature_bracket_f64() {
    low_temperature_bracket::<f64>(&[0.005, 0.01, 0.02, 0.04]);
}

#[test]
fn saturation_pressure_low_temperature_bracket_f32() {
    low_temperature_bracket::<f32>(&[0.05, 0.1, 0.2, 0.3]);
}

/// Given a round trip `t -> p -> t`, when the temperature is solved from the forward
/// pressure, then it comes back within 4 eps (the Newton stop is `4 eps t`).
#[test]
fn saturation_temperature_round_trip_tight() {
    let mut worst = 0.0_f64;
    for family in FAMILIES {
        for omega in [0.011, 0.3, 0.8] {
            let c = component::<f64>(190.6, 4.6e6, omega);
            for tr in [0.3, 0.45, 0.6, 0.7, 0.8, 0.9, 0.95] {
                let t = c.tc * tr;
                let p = saturation_pressure(family, &c, t).unwrap();
                let back = saturation_temperature(family, &c, p).unwrap();
                worst = worst.max((back / t - 1.0).abs() / f64::EPSILON);
            }
        }
    }
    assert!(worst <= 4.0, "worst round trip {worst} eps");
}

/// Returns the worst `|got / o - 1| / eps` of `function` over the f64 fixture rows with no error.
fn worst_fixture_error(function: &str) -> f64 {
    let text = include_str!("data/pure_saturation.tsv");
    let mut worst = 0.0_f64;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let v: Vec<&str> = line.split('\t').collect();
        if v[0] != function || v[7] != "-" || v[6] != "0" {
            continue;
        }
        let f = |i: usize| v[i].parse::<f64>().unwrap();
        let c = component::<f64>(f(2), f(3), f(4));
        // The fixture family codes 0 to 3 are the order of `FAMILIES` (tests/common `family`).
        let family = FAMILIES[v[1].parse::<usize>().unwrap()];
        let got = match function {
            "saturation_pressure" => saturation_pressure(family, &c, f(5)),
            _ => saturation_temperature(family, &c, f(5)),
        }
        .unwrap_or_else(|e| panic!("{line}: {e}"));
        worst = worst.max((got / f(8) - 1.0).abs() / f64::EPSILON);
    }
    worst
}

/// Given the f64 pure saturation fixture, when the pressure and the temperature are solved,
/// then `p` is within 32 eps and `t` within 4 eps of the 60-digit reference (the Newton stop
/// of `t` is a step under `4 eps t`; a Newton step in the wrong direction ends looser).
#[test]
fn pure_saturation_tight_against_fixture() {
    let p = worst_fixture_error("saturation_pressure");
    let t = worst_fixture_error("saturation_temperature");
    assert!(p <= 32.0 && t <= 4.0, "worst p {p} eps, t {t} eps");
}

fn unstable_mixture() -> [Component<f64>; 2] {
    [component(190.6, 4.6e6, 0.011), component(507.6, 3.0e6, 0.3)]
}

/// Given an unstable feed and the same feed times 1024 (exact in binary), when tested, then
/// the result and the trial have the same bits: the Wilson starts use the normalized feed.
#[test]
fn stability_test_is_scale_invariant_for_unstable_feed() {
    let comps = unstable_mixture();
    let mut seen = 0;
    for family in FAMILIES {
        let mix = Mixture::new(family, &comps, &[]).unwrap();
        for (t, p) in [(200.0, 3e6), (250.0, 5e6), (300.0, 6e6), (220.0, 2e6)] {
            for z in [[0.5, 0.5], [0.7, 0.3], [0.9, 0.1]] {
                let mut out = [0.0; 2];
                let r = stability_test(&mix, &z, t, p, &mut [0.0; 12], &mut out);
                let scaled = z.map(|v| v * 1024.0);
                let mut out2 = [0.0; 2];
                let r2 = stability_test(&mix, &scaled, t, p, &mut [0.0; 12], &mut out2);
                let bits = |r: Result<f64, Error>| r.map(f64::to_bits);
                assert_eq!(bits(r.clone()), bits(r2), "{family:?} {t} {p} {z:?}");
                assert_eq!(out.map(f64::to_bits), out2.map(f64::to_bits));
                seen += usize::from(r.is_ok_and(|v| v < 0.0));
            }
        }
    }
    assert!(seen > 0, "no unstable feed in the grid");
}

/// Given binary mixtures, when bubble and dew pressures are solved for a feed and the same
/// feed times 1024, then the pressures and the incipient phases have the same bits.
#[test]
fn mixture_saturation_is_scale_invariant() {
    let comps = [
        component::<f64>(190.6, 4.6e6, 0.011),
        component(305.3, 4.9e6, 0.1),
    ];
    for family in FAMILIES {
        let mix = Mixture::new(family, &comps, &[]).unwrap();
        for solve in [bubble_pressure, dew_pressure] {
            for x in [[0.5, 0.5], [0.2, 0.8]] {
                let mut w = [0.0; 2 * SATURATION_WORK];
                let (mut a, mut b) = ([0.0; 2], [0.0; 2]);
                let p = solve(&mix, &x, 180.0, &mut w, &mut a).unwrap();
                let q = solve(&mix, &x.map(|v| v * 1024.0), 180.0, &mut w, &mut b).unwrap();
                assert_eq!(p.to_bits(), q.to_bits(), "{family:?} {x:?}");
                assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
            }
        }
    }
}
