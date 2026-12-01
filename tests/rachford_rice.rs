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
            assert!(((1.0 - v) * x[i] + v * y[i] - z[i] / total).abs()
                <= 64.0 * f64::EPSILON);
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
