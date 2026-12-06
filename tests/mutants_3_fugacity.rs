//! Tests that kill mutants of `src/fugacity.rs`.
use ricemath_cubic_eos::fugacity::{
    saturation_pressure, saturation_temperature, stability_test, tangent_plane_distance,
};
use ricemath_cubic_eos::{Component, Error, Family, Mixture};

fn pair() -> [Component<f64>; 2] {
    [
        Component {
            tc: 190.564,
            pc: 4_599_200.0,
            omega: 0.01142,
        },
        Component {
            tc: 617.7,
            pc: 2.103e6,
            omega: 0.4884,
        },
    ]
}

/// Given two components, when scratch has `5 n - 1` or `6 n - 1` entries, then `work` is rejected.
#[test]
fn work_length_is_five_and_six_per_component() {
    let comps = pair();
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let z = [0.5, 0.5];
    let e = tangent_plane_distance(&mix, &z, &z, 300.0, 1e5, &mut [0.0; 9]).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "work", .. }));
    let e = stability_test(&mix, &z, 300.0, 1e5, &mut [0.0; 11], &mut [0.0; 2]).unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "work", .. }));
}

/// Given an unnormalized one-component feed, when tested, then the trivial trial returns exactly 0.
#[test]
fn unnormalized_single_component_is_trivial() {
    let comps = [pair()[0]];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let mut out = [0.0];
    let r = stability_test(&mix, &[2.0], 300.0, 1e5, &mut [0.0; 6], &mut out).unwrap();
    assert_eq!(r.to_bits(), 0.0_f64.to_bits());
    assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
}

/// Given a hot low-pressure mixture, when tested, then both trials are trivial and `out` is the feed.
#[test]
fn stable_mixture_returns_zero_and_feed() {
    let comps = pair();
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    for scale in [1.0, 4.0] {
        let z = [0.3 * scale, 0.7 * scale];
        let mut out = [0.0; 2];
        let r = stability_test(&mix, &z, 1000.0, 1e5, &mut [0.0; 12], &mut out).unwrap();
        assert_eq!(r.to_bits(), 0.0_f64.to_bits());
        assert_eq!(out[0].to_bits(), (z[0] / (z[0] + z[1])).to_bits());
        assert_eq!(out[1].to_bits(), (z[1] / (z[0] + z[1])).to_bits());
    }
}

/// Given an unstable feed, when its amounts are doubled, then result and trial have the same bits.
#[test]
fn stability_is_scale_invariant_bit_for_bit() {
    let comps = pair();
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let z = [0.5, 0.5];
    let z2: Vec<f64> = z.iter().map(|v| v * 2.0).collect();
    let n = z.len();
    let (mut o1, mut o2) = (vec![0.0; n], vec![0.0; n]);
    let r1 = stability_test(&mix, &z, 300.0, 1e6, &mut vec![0.0; 6 * n], &mut o1).unwrap();
    let r2 = stability_test(&mix, &z2, 300.0, 1e6, &mut vec![0.0; 6 * n], &mut o2).unwrap();
    assert!(r1 < 0.0);
    assert_eq!(r1.to_bits(), r2.to_bits());
    for (a, b) in o1.iter().zip(&o2) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

/// Given a subcritical temperature, when the pressure is inverted, then the same temperature returns.
#[test]
fn saturation_round_trip_from_temperature() {
    let comp = Component {
        tc: 190.564_f64,
        pc: 4_599_200.0,
        omega: 0.01142,
    };
    for t in [60.0, 100.0, 150.0, 190.0] {
        let p = saturation_pressure(Family::Pr, &comp, t).unwrap();
        assert!(p > 0.0 && p < comp.pc, "t {t}: {p}");
        let ts = saturation_temperature(Family::Pr, &comp, p).unwrap();
        assert!((ts / t - 1.0).abs() < 1e-9, "t {t}: {ts}");
    }
}

/// Given a pressure just under `pc`, when inverted, then the temperature is below `tc`.
#[test]
fn saturation_temperature_near_critical_and_low() {
    let comp = Component {
        tc: 190.564_f64,
        pc: 4_599_200.0,
        omega: 0.01142,
    };
    for p in [1e-3, 1.0, 1e5, 4.5e6] {
        let t = saturation_temperature(Family::Pr, &comp, p).unwrap();
        assert!(t > 0.0 && t < comp.tc);
        let back = saturation_pressure(Family::Pr, &comp, t).unwrap();
        assert!((back / p - 1.0).abs() < 1e-9, "p {p}: {back}");
    }
}
