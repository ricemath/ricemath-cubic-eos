//! Tests for Wilson flash values and property identities.
mod common;
use ricemath_cubic_eos::wilson::{wilson_flash, wilson_vapor_fraction};
use ricemath_cubic_eos::{Component, Error, Float};

fn replay<T: Float>(text: &str) {
    assert_eq!(
        common::replay::<T, _>("wilson_pressure", |a| {
            ricemath_cubic_eos::wilson::wilson_pressure(
                &Component {
                    tc: a[0],
                    pc: a[1],
                    omega: a[2],
                },
                a[3],
            )
        })
        .counts(),
        (54, 18, 36),
    );
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[0] != "wilson_flash" {
            continue;
        }
        let parse = |value: &str| value.parse::<f64>().unwrap();
        let case_data = common::case(parse(fields[1]));
        let comps = case_data.comps::<T>();
        let z = case_data.x::<T>();
        let t = T::from_f64(parse(fields[2]));
        let p = T::from_f64(parse(fields[3]));
        let mut k = vec![T::ZERO; comps.len()];
        let mut x = vec![T::ZERO; comps.len()];
        let mut y = vec![T::ZERO; comps.len()];
        let expected_k: Vec<f64> = fields[5].split(',').map(parse).collect();
        if !expected_k.iter().any(|value| *value < 1.0)
            || !expected_k.iter().any(|value| *value > 1.0)
        {
            continue;
        }
        let v = wilson_flash(&comps, &z, t, p, &mut k, &mut x, &mut y).unwrap();
        let want = parse(fields[4]);
        assert!((v.to_f64() - want).abs() <= 32.0 * T::EPSILON.to_f64() * want.abs().max(1.0));
        let expected_x: Vec<f64> = fields[6].split(',').map(parse).collect();
        let expected_y: Vec<f64> = fields[7].split(',').map(parse).collect();
        for i in 0..comps.len() {
            assert!(
                (k[i].to_f64() - expected_k[i]).abs()
                    <= 64.0 * T::EPSILON.to_f64() * expected_k[i].abs().max(1.0)
            );
            assert!(
                (x[i].to_f64() - expected_x[i]).abs()
                    <= 64.0 * T::EPSILON.to_f64() * expected_x[i].abs().max(1.0)
            );
            assert!(
                (y[i].to_f64() - expected_y[i]).abs()
                    <= 64.0 * T::EPSILON.to_f64() * expected_y[i].abs().max(1.0)
            );
            assert!(
                (y[i].to_f64() - k[i].to_f64() * x[i].to_f64()).abs() <= 8.0 * T::EPSILON.to_f64()
            );
        }
        assert!(
            (x.iter().map(|q| q.to_f64()).sum::<f64>() - 1.0).abs() <= 64.0 * T::EPSILON.to_f64()
        );
        assert!(
            (y.iter().map(|q| q.to_f64()).sum::<f64>() - 1.0).abs() <= 64.0 * T::EPSILON.to_f64()
        );
        let mut kout = vec![T::ZERO; comps.len()];
        let fraction = wilson_vapor_fraction(&comps, &z, t, p, &mut kout).unwrap();
        assert!((fraction.to_f64() - v.to_f64()).abs() <= T::EPSILON.to_f64());
    }
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/wilson_flash.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/wilson_flash_f32.tsv"));
}
#[test]
fn validation_errors() {
    let c = Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.01142,
    };
    let err = wilson_vapor_fraction(&[], &[], 300.0, 1e5, &mut []).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "comps", .. }));
    let err = wilson_vapor_fraction(&[c], &[], 300.0, 1e5, &mut []).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "z", .. }));
}
