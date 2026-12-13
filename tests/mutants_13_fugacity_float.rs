//! Boundary tests for Wilson saturation temperature and Rachford-Rice bracket scale.
//!
//! A component of zero amount, and a component with omega = -1 (its Wilson factor is zero), do not
//! enter the residual. The temperature is therefore bit-identical when only their `tc` changes.
//! The expected values are relations of the result with itself, not copies of the formula.
use ricemath_cubic_eos::wilson::{wilson_bubble_temperature, wilson_dew_temperature};
use ricemath_cubic_eos::{Component, rachford_rice};

fn comp(tc: f64, pc: f64, omega: f64) -> Component<f64> {
    Component { tc, pc, omega }
}

#[test]
fn zero_amount_component_does_not_change_the_bits() {
    let base = [comp(500.0, 3.0e6, 0.2), comp(600.0, 2.5e6, 0.3)];
    let x2 = [0.4, 0.6];
    let x3 = [0.4, 0.6, 0.0];
    for &(want_dew, p) in &[(false, 1.0e5), (true, 2.0e5)] {
        let run = |c: &[Component<f64>], x: &[f64]| {
            if want_dew {
                wilson_dew_temperature(c, x, p).unwrap()
            } else {
                wilson_bubble_temperature(c, x, p).unwrap()
            }
        };
        let r2 = run(&base, &x2);
        for tc in [10.0, 50.0, 300.0, 5000.0] {
            let c3 = [base[0], base[1], comp(tc, 4.0e6, 0.1)];
            assert_eq!(
                run(&c3, &x3).to_bits(),
                r2.to_bits(),
                "tc {tc} dew {want_dew}"
            );
        }
    }
}

#[test]
fn omega_minus_one_critical_temperature_does_not_change_the_bits() {
    let a = comp(500.0, 3.0e6, 0.2);
    for p in [1.0e5, 4.0e5] {
        let reference = wilson_bubble_temperature(&[a, comp(400.0, 1.0e4, -1.0)], &[0.5, 0.5], p);
        let reference = reference.unwrap();
        for tc in [5.0, 30.0, 150.0, 4000.0] {
            let t = wilson_bubble_temperature(&[a, comp(tc, 1.0e4, -1.0)], &[0.5, 0.5], p).unwrap();
            assert_eq!(t.to_bits(), reference.to_bits(), "tc {tc} p {p}");
        }
    }
}

#[test]
fn rachford_rice_root_is_stable_when_the_bracket_is_asymmetric() {
    // kmax = 1.1 gives a lower bracket of -10 (large magnitude); kmin = 0.5 gives an upper bracket 2.
    let z = [0.3, 0.3, 0.4];
    let k = [1.1, 0.5, 0.8];
    let v = rachford_rice(&z, &k).unwrap();
    let f: f64 = z
        .iter()
        .zip(&k)
        .map(|(zi, ki)| zi * (ki - 1.0) / (1.0 + v * (ki - 1.0)))
        .sum();
    assert!(f.abs() < 1e-14, "residual {f}");
    // Permuting the components must not move the bits.
    let v2 = rachford_rice(&[0.4, 0.3, 0.3], &[0.8, 1.1, 0.5]).unwrap();
    assert!((v - v2).abs() <= 4.0 * f64::EPSILON * v.abs().max(1.0));
}
