//! Stability validation through independent reference data and thermodynamic identities.
mod common;
use ricemath_cubic_eos::fugacity::{stability_test, tangent_plane_distance};
use ricemath_cubic_eos::{Float, Mixture};

/// Given a feed, when tested against itself, then its tangent-plane distance is zero.
#[test]
fn feed_identity() {
    let c = common::case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let mut work = [0.0; 12];
    let z = c.x::<f64>();
    assert_eq!(
        tangent_plane_distance(&mix, &z, &z, 300.0, 1e6, &mut work).unwrap(),
        0.0
    );
    assert!(stability_test(&mix, &z, 300.0, 1e6, &mut work, &mut [0.0; 2]).unwrap() < 0.0);
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let number = |i: usize| f[i].parse::<f64>().unwrap();
        let c = common::case(number(2));
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(common::family(number(1)), &comps, &kij).unwrap();
        let n = comps.len();
        let mut z = c.x::<T>();
        let mut w: Vec<_> = z.iter().rev().copied().collect();
        let mut t = T::from_f64(number(3));
        let mut p = T::from_f64(number(4));
        let mut work = vec![T::ZERO; 6 * n + 1];
        let mut out = vec![T::from_f64(-99.0); n + 1];
        let (mut wl, mut ol) = (6 * n, n);
        match f[5] {
            "InvalidInput:z" => z.fill(T::ZERO),
            "InvalidInput:w" => w.fill(T::ZERO),
            "InvalidInput:t" => t = T::ZERO,
            "InvalidInput:p" => p = T::ZERO,
            "InvalidInput:work" => wl = 0,
            "InvalidInput:out" => ol = 0,
            _ => {}
        }
        let stability = f[0] == "stability_test";
        let result = if stability {
            stability_test(&mix, &z, t, p, &mut work[..wl], &mut out[..ol])
        } else {
            tangent_plane_distance(&mix, &z, &w, t, p, &mut work[..wl])
        };
        if f[5] != "-" {
            counts[2] += 1;
            match result {
                Err(ricemath_cubic_eos::Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[5], format!("InvalidInput:{name}"));
                }
                other => panic!("{line}: {other:?}"),
            }
            continue;
        }
        counts[usize::from(stability)] += 1;
        let value = result.unwrap().to_f64();
        let bound = number(8) * T::EPSILON.to_f64() * number(7);
        assert!(
            (value - number(6)).abs() <= bound,
            "{line}: got {value}, bound {bound}"
        );
        assert!((value - number(9)).abs() <= bound + 1e-7 * number(7).max(1.0));
        if stability {
            let expected: Vec<f64> = f[10].split(',').map(|v| v.parse().unwrap()).collect();
            for (actual, reference) in out.iter().zip(expected) {
                assert!(
                    (actual.to_f64() - reference).abs()
                        < if T::MANTISSA_DIGITS == 53 { 1e-7 } else { 1e-3 }
                );
            }
            assert!((out[..n].iter().map(|v| v.to_f64()).sum::<f64>() - 1.0).abs() < 1e-6);
            assert_eq!(out[n].to_f64(), -99.0);
        }
        assert_eq!(work[6 * n].to_f64(), 0.0);
    }
    assert_eq!(counts, [40, 24, 10]);
}

/// Given O/X references, when replayed in each type, then all bounds and errors pass.
#[test]
fn references() {
    replay::<f64>(include_str!("data/stability.tsv"));
    replay::<f32>(include_str!("data/stability_f32.tsv"));
    // Exercise shared replay validation and its checks of the generated case inputs.
    assert!(
        common::replay::<f64, _>("wilson_k", |a| {
            let comp = ricemath_cubic_eos::Component {
                tc: a[0],
                pc: a[1],
                omega: a[2],
            };
            ricemath_cubic_eos::wilson::wilson_k(&comp, a[3], a[4])
        })
        .counts()
        .0 > 0
    );
}

/// Given a pure fluid or zero-feed component, when evaluated, then support is preserved.
#[test]
fn pure_and_zero_support() {
    for id in [1.0, 2.0] {
        let c = common::case(id);
        let comps = c.comps::<f64>();
        let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
        let mut work = vec![0.0; 6 * comps.len()];
        let mut z = vec![0.0; comps.len()];
        z[0] = 2.0;
        assert_eq!(
            tangent_plane_distance(&mix, &z, &z, 300.0, 1e6, &mut work).unwrap(),
            0.0
        );
        let mut out = vec![0.0; comps.len()];
        assert_eq!(
            stability_test(&mix, &z, 300.0, 1e6, &mut work, &mut out).unwrap(),
            0.0
        );
        assert_eq!(out[0], 1.0);
        if comps.len() > 1 {
            assert_eq!(out[1], 0.0);
            assert!(matches!(
                tangent_plane_distance(&mix, &z, &[1.0, 1.0], 300.0, 1e6, &mut work),
                Err(ricemath_cubic_eos::Error::NoValue { .. })
            ));
        }
    }
}

/// Given a feed whose flash splits, when stability is tested, then modified TPD is negative.
#[test]
fn split_feed() {
    let c = common::case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let z = c.x::<f64>();
    let mut work = [0.0; 12];
    let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
    let flash =
        ricemath_cubic_eos::flash::pt_flash(&mix, &z, 300.0, 1e6, &mut work, &mut x, &mut y)
            .unwrap();
    assert_eq!(flash.phase, ricemath_cubic_eos::flash::FlashPhase::TwoPhase);
    let tm = stability_test(&mix, &z, 300.0, 1e6, &mut work, &mut x).unwrap();
    assert!(tm < 0.0);
    assert!(tangent_plane_distance(&mix, &z, &x, 300.0, 1e6, &mut work).unwrap() < 0.0);
}

/// Given an oscillating f32 trial, when 500 updates pass, then convergence failure is explicit.
#[test]
fn convergence_limit() {
    let c = common::case(3.0);
    let comps = c.comps::<f32>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    for fam in [1.0, 2.0, 3.0] {
        let mix = Mixture::new(common::family(fam), &comps, &[]).unwrap();
        for i in 0..60 {
            let t = 120.0_f32 + 2.0 * i as f32;
            for j in 0..40 {
                let p = 1e6_f32 * (1.0 + j as f32);
                let r = stability_test(&mix, &c.x::<f32>(), t, p, &mut [0.0; 30], &mut [0.0; 5]);
                if matches!(r, Err(ricemath_cubic_eos::Error::NoConvergence { .. })) {
                    eprintln!("PROBE nonconv fam={fam} t={t} p={p}");
                }
            }
        }
    }
    eprintln!("PROBE {:?}", stability_test(&mix, &c.x::<f32>(), 150.0, 2e7, &mut [0.0; 30], &mut [0.0; 5]));
    assert!(matches!(
        stability_test(
            &mix,
            &c.x::<f32>(),
            150.0,
            2e7,
            &mut [0.0; 30],
            &mut [0.0; 5]
        ),
        Err(ricemath_cubic_eos::Error::NoConvergence { .. })
    ));
}

/// Given several bad inputs, when checked, then signature order chooses the error name.
#[test]
fn validation_order() {
    use ricemath_cubic_eos::Error;
    let c = common::case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let z = c.x::<f64>();
    assert!(matches!(
        tangent_plane_distance(&mix, &[], &[], f64::NAN, 0.0, &mut []),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert!(matches!(
        tangent_plane_distance(&mix, &z, &[f64::NAN, 1.0], f64::NAN, 0.0, &mut []),
        Err(Error::InvalidInput { name: "w", .. })
    ));
    assert!(matches!(
        stability_test(&mix, &z, f64::NAN, 0.0, &mut [], &mut []),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        stability_test(&mix, &z, 300.0, f64::INFINITY, &mut [], &mut []),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        stability_test(&mix, &z, 300.0, 1e6, &mut [], &mut []),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}
