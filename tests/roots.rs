//! Replay routes O, X and P, cubic residuals, phase selection and small-root accuracy.
mod common;

use common::{family, index, phase};
use ricemath_cubic_eos::roots::{z_phase, z_roots};
use ricemath_cubic_eos::{Error, Family, Float, Phase};

fn replay_all<T: Float>() {
    let roots = common::replay::<T, _>("z_roots", |a| {
        let r = z_roots(family(a[0].to_f64()), a[1], a[2])?;
        Ok(match index(a[3].to_f64()) {
            0 => T::from_f64(f64::from(u32::try_from(r.count).unwrap_or(u32::MAX))),
            i => r.z[i - 1],
        })
    });
    assert_eq!(roots.counts(), (358, 10, 348));
    let phases = common::replay::<T, _>("z_phase", |a| {
        z_phase(family(a[0].to_f64()), a[1], a[2], phase(a[3].to_f64()))
    });
    assert_eq!(phases.counts(), (462, 9, 453));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

const FAMILIES: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];
const STATES: [(f64, f64); 4] = [(0.5, 0.01), (2.0, 0.1), (1e-3, 1e-6), (0.05, 0.05)];

/// Given representative states, when roots are computed, then each satisfies the cubic,
/// exceeds B, is sorted, and leaves zero-filled unused entries.
#[test]
fn cubic_residual_and_order() {
    for f in FAMILIES {
        for (a, b) in STATES {
            let (d1, d2) = f.deltas::<f64>();
            let (u, w) = (d1 + d2, d1 * d2);
            let c2 = (u - 1.0) * b - 1.0;
            let c1 = (a + w * b * b) - u * b * (b + 1.0);
            let c0 = -(a * b + w * b * b * (b + 1.0));
            let r = z_roots(f, a, b).unwrap();
            assert!((1..=3).contains(&r.count));
            let mut previous = b;
            for &z in &r.z[..r.count] {
                let residual = ((z + c2) * z + c1) * z + c0;
                let scale = z.abs().powi(3) + c2.abs() * z * z + c1.abs() * z.abs() + c0.abs();
                assert!(
                    residual.abs() <= 64.0 * f64::EPSILON * scale,
                    "{f:?} {a} {b} {z}"
                );
                assert!(z > previous);
                previous = z;
            }
            for z in &r.z[r.count..] {
                assert_eq!(z.to_bits(), 0.0_f64.to_bits());
            }
        }
    }
}

fn zero_attraction<T: Float>() {
    for f in FAMILIES {
        for b in [0.01, 0.1, 1e-6, 0.05] {
            let b = T::from_f64(b);
            let r = z_roots(f, T::ZERO, b).unwrap();
            assert_eq!(r.count, 1);
            let expected = T::ONE + b;
            assert!((r.z[0] - expected).abs() <= T::from_f64(16.0) * T::EPSILON * expected);
        }
    }
}

/// Given A=0, when either float type is used, then the sole physical root is 1+B.
#[test]
fn ideal_gas_root() {
    zero_attraction::<f64>();
    zero_attraction::<f32>();
}

/// Given each state, when selecting phases, then stable is a returned root between liquid
/// and vapor, and minimizes the independently evaluated residual Gibbs energy.
#[test]
fn phase_order_and_stability() {
    for f in FAMILIES {
        for (a, b) in STATES {
            let r = z_roots(f, a, b).unwrap();
            let liquid = z_phase(f, a, b, Phase::Liquid).unwrap();
            let vapor = z_phase(f, a, b, Phase::Vapor).unwrap();
            let stable = z_phase(f, a, b, Phase::Stable).unwrap();
            assert!(liquid <= stable && stable <= vapor);
            assert_eq!(liquid.to_bits(), r.z[0].to_bits());
            assert_eq!(vapor.to_bits(), r.z[r.count - 1].to_bits());
            assert!(
                r.z[..r.count]
                    .iter()
                    .any(|z| z.to_bits() == stable.to_bits())
            );
            let (d1, d2) = f.deltas::<f64>();
            let gibbs = |z: f64| {
                let term = if f == Family::VanDerWaals {
                    b / z
                } else {
                    ((z + d1 * b) / (z + d2 * b)).ln() / (d1 - d2)
                };
                (z - 1.0) - (z - b).ln() - (a / b) * term
            };
            for &z in &r.z[..r.count] {
                assert!(gibbs(stable) <= gibbs(z) + 64.0 * f64::EPSILON * (1.0 + gibbs(z).abs()));
            }
        }
    }
}

/// Given small B and three PR roots, when using f32, then backward deflation preserves
/// relative accuracy against f64 with the same exact input values.
#[test]
fn small_liquid_roots_f32() {
    let (a, b) = (2.5e-3_f32, 1e-6_f32);
    let r32 = z_roots(Family::Pr, a, b).unwrap();
    let r64 = z_roots(Family::Pr, f64::from(a), f64::from(b)).unwrap();
    assert_eq!(r32.count, 3);
    assert_eq!(r64.count, 3);
    for (x, y) in r32.z.into_iter().zip(r64.z) {
        assert!((f64::from(x) - y).abs() <= 64.0 * f64::from(f32::EPSILON) * y.abs());
    }
}

/// Given invalid arguments, when either API is called, then the first invalid input is
/// named and nonfinite inputs are rejected.
#[test]
fn input_checks() {
    for (a, b, name) in [
        (-1.0, 0.01, "a"),
        (-1.0, 0.0, "a"),
        (0.5, 0.0, "b"),
        (f64::NAN, 0.01, "a"),
        (0.5, f64::NAN, "b"),
        (f64::INFINITY, 0.01, "a"),
        (0.5, f64::INFINITY, "b"),
    ] {
        assert!(
            matches!(z_roots(Family::Pr, a, b), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
        for p in [Phase::Liquid, Phase::Vapor, Phase::Stable] {
            assert!(
                matches!(z_phase(Family::Pr, a, b, p), Err(Error::InvalidInput { name: n, .. }) if n == name)
            );
        }
    }
}
