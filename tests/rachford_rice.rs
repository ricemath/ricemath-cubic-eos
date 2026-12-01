//! Replay routes O, X and P and negative-flash material-balance properties.
mod common;

use common::{case, index};
use ricemath_cubic_eos::rachford_rice::{phase_compositions, rachford_rice};
use ricemath_cubic_eos::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize, usize); 2] {
    [
        common::replay::<T, _>("rachford_rice", |a| {
            let c = case(a[0].to_f64());
            rachford_rice(&c.x::<T>(), &c.k::<T>())
        })
        .counts(),
        common::replay::<T, _>("phase_compositions", |a| {
            let c = case(a[0].to_f64());
            let n = c.x::<T>().len();
            let mut x = vec![T::ZERO; n];
            let mut y = vec![T::ZERO; n];
            phase_compositions(&c.x::<T>(), &c.k::<T>(), a[1], &mut x, &mut y)?;
            let i = index(a[2].to_f64());
            Ok(if i < n { x[i] } else { y[i - n] })
        })
        .counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(10, 3, 7), (145, 7, 138)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(10, 3, 7), (145, 7, 138)]);
}

/// Route P: the normalized feed is recovered and both phases sum to one.
#[test]
fn material_balance_and_phase_sums() {
    for code in 20..=26 {
        let c = case(f64::from(code));
        let z = c.x::<f64>();
        let k = c.k::<f64>();
        let v = rachford_rice(&z, &k).unwrap();
        let mut x = vec![0.0; z.len()];
        let mut y = vec![0.0; z.len()];
        phase_compositions(&z, &k, v, &mut x, &mut y).unwrap();
        let total: f64 = z.iter().sum();
        let mut sum_bound = 0.0;
        for i in 0..z.len() {
            assert!(((1.0 - v) * x[i] + v * y[i] - z[i] / total).abs() <= 64.0 * f64::EPSILON);
            sum_bound += 64.0 * f64::EPSILON;
        }
        assert!((x.iter().sum::<f64>() - 1.0).abs() <= sum_bound);
        assert!((y.iter().sum::<f64>() - 1.0).abs() <= sum_bound);
    }
}

/// Route P: exchanging liquid and vapor maps V to 1 - V.
#[test]
fn reciprocal_k_and_negative_flash() {
    let z = [0.5_f64, 0.5];
    for (k1, k2) in [(2.0, 0.5), (10.0, 0.1), (1.5, 0.2)] {
        let v = rachford_rice(&z, &[k1, k2]).unwrap();
        let swapped = rachford_rice(&z, &[1.0 / k1, 1.0 / k2]).unwrap();
        assert!((swapped - (1.0 - v)).abs() <= 64.0 * f64::EPSILON);
    }
    assert!(rachford_rice(&z, &[1.2, 0.1]).unwrap() < 0.0);
}

#[test]
fn input_checks() {
    assert!(matches!(
        rachford_rice(&[0.5_f64, 0.5], &[2.0, 3.0]),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        phase_compositions(&[0.5_f64, 0.5], &[2.0, 0.5], 0.5, &mut [0.0; 2], &mut [0.0]),
        Err(Error::InvalidInput { name: "y", .. })
    ));
}

/// Input errors follow signature order, including denominator checks after output lengths.
#[test]
fn invalid_inputs_and_precedence() {
    for z in [
        &[][..],
        &[0.0, 0.0],
        &[-1.0, 2.0],
        &[f64::NAN, 1.0],
        &[f64::MAX, f64::MAX],
    ] {
        assert!(matches!(
            rachford_rice(z, &[]),
            Err(Error::InvalidInput { name: "z", .. })
        ));
    }
    let z = [0.5_f64, 0.5];
    for k in [
        &[2.0][..],
        &[2.0, 0.0],
        &[2.0, f64::INFINITY],
        &[f64::NAN, 0.5],
        &[1.0, 1.0],
        &[0.2, 0.5],
    ] {
        assert!(matches!(
            rachford_rice(&z, k),
            Err(Error::InvalidInput { name: "k", .. })
        ));
    }
    assert!(matches!(
        rachford_rice(&[1.0, 0.0], &[2.0, 0.5]),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    let k = [2.0, 0.5];
    for (v, nx, ny, name) in [
        (f64::NAN, 0, 0, "v"),
        (2.0, 1, 0, "x"),
        (2.0, 2, 1, "y"),
        (2.0, 2, 2, "v"),
        (-1.0, 2, 2, "v"),
    ] {
        assert!(matches!(
            phase_compositions(&z, &k, v, &mut vec![0.0; nx], &mut vec![0.0; ny]),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name
        ));
    }
}

/// Route P: zero feed entries do not create poles, feed scaling preserves the phases,
/// and output entries beyond the component count remain untouched.
#[test]
fn zero_feed_scaling_and_output_tails() {
    let k = [2.0_f64, 0.5, 3.0];
    let v = rachford_rice(&[0.5, 0.5, 0.0], &k).unwrap();
    let scaled_v = rachford_rice(&[2.0, 2.0, 0.0], &k).unwrap();
    assert_eq!(v.to_bits(), scaled_v.to_bits());
    let (mut x, mut y) = ([7.0; 4], [7.0; 4]);
    phase_compositions(&[0.5, 0.5, 0.0], &k, -0.5, &mut x, &mut y).unwrap();
    assert_eq!(x[2].to_bits(), 0.0_f64.to_bits());
    assert_eq!(y[2].to_bits(), 0.0_f64.to_bits());
    assert_eq!(x[3].to_bits(), 7.0_f64.to_bits());
    assert_eq!(y[3].to_bits(), 7.0_f64.to_bits());
    assert!(rachford_rice(&[0.5, 0.5], &[1.0 / 1.2, 10.0]).unwrap() > 1.0);
}
