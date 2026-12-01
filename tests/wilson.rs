//! Tests of the Wilson K-value estimate: the replay of every fixture row with the routes O,
//! X and P, and the properties that tie the three functions together.

mod common;

use ricemath_cubic_eos::wilson::{wilson_k, wilson_ln_k, wilson_pressure};
use ricemath_cubic_eos::{Component, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize, usize); 3] {
    let comp = |a: &[T]| Component {
        tc: a[0],
        pc: a[1],
        omega: a[2],
    };
    [
        common::replay::<T, _>("wilson_k", |a| wilson_k(&comp(a), a[3], a[4])).counts(),
        common::replay::<T, _>("wilson_ln_k", |a| wilson_ln_k(&comp(a), a[3], a[4])).counts(),
        common::replay::<T, _>("wilson_pressure", |a| wilson_pressure(&comp(a), a[3])).counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(104, 23, 81), (104, 23, 81), (54, 18, 36)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(104, 23, 81), (104, 23, 81), (54, 18, 36)]
    );
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Three recalled test components (near methane, propane and water).
const COMPS: [Component<f64>; 3] = [
    Component {
        tc: 190.564,
        pc: 4.5992e6,
        omega: 0.011_42,
    },
    Component {
        tc: 369.89,
        pc: 4.2512e6,
        omega: 0.1521,
    },
    Component {
        tc: 647.096,
        pc: 2.2064e7,
        omega: 0.3443,
    },
];

/// Route P: `wilson_k` at `p = wilson_pressure` is 1 within 64 eps.
#[test]
fn k_is_one_at_wilson_pressure() {
    for c in COMPS {
        for factor in [0.6, 1.0, 1.5] {
            let t = factor * c.tc;
            let p = wilson_pressure(&c, t).unwrap();
            let k = wilson_k(&c, t, p).unwrap();
            assert!(
                (k - 1.0).abs() <= 64.0 * f64::EPSILON,
                "K at the Wilson pressure is {k}"
            );
        }
    }
}

/// Route P: `ln` of `wilson_k` equals `wilson_ln_k` within `16 eps max(1, |ln K|)`, where
/// `wilson_k` is between `1e-30` and `1e30`.
#[test]
fn ln_of_k_matches_wilson_ln_k() {
    let mut compared = 0;
    for c in COMPS {
        for factor in [0.6, 1.0, 1.5] {
            let t = factor * c.tc;
            for scale in [1e-6, 1.0, 1e6] {
                let p = c.pc * scale;
                let k = wilson_k(&c, t, p).unwrap();
                assert!(
                    (1e-30..=1e30).contains(&k),
                    "this row is outside the compared band: {k}"
                );
                let from_k = Float::ln(k);
                let direct = wilson_ln_k(&c, t, p).unwrap();
                let scale_ln = direct.abs().max(1.0);
                assert!(
                    (from_k - direct).abs() <= 16.0 * f64::EPSILON * scale_ln,
                    "ln K {from_k} versus wilson_ln_k {direct}"
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 0);
}

/// Route P: at `t = tc`, `wilson_k` is `pc / p` within 16 eps (relative).
#[test]
fn k_at_critical_temperature_is_pc_over_p() {
    for c in COMPS {
        for p in [1e3, 1e5, 5e6] {
            let k = wilson_k(&c, c.tc, p).unwrap();
            assert!(close(k, c.pc / p, 16.0), "{k} versus {}", c.pc / p);
        }
    }
}

/// Route P: `wilson_pressure` rises with `t` (the fixture column `mono` is checked by the
/// replay; this is the direct test).
#[test]
fn pressure_rises_with_temperature() {
    for c in COMPS {
        let low = wilson_pressure(&c, 0.6 * c.tc).unwrap();
        let mid = wilson_pressure(&c, c.tc).unwrap();
        let high = wilson_pressure(&c, 1.5 * c.tc).unwrap();
        assert!(low < mid && mid < high, "{low} {mid} {high}");
    }
}

/// `t = 0` is `InvalidInput` `t`.
#[test]
fn zero_temperature_is_invalid() {
    let c = COMPS[0];
    assert!(matches!(
        wilson_k(&c, 0.0, 1e5),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        wilson_ln_k(&c, 0.0, 1e5),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        wilson_pressure(&c, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}

/// `omega = 4` is `InvalidInput` `omega`.
#[test]
fn omega_above_three_is_invalid() {
    let wide = Component {
        omega: 4.0,
        ..COMPS[0]
    };
    assert!(matches!(
        wilson_k(&wide, wide.tc, 1e5),
        Err(Error::InvalidInput { name: "omega", .. })
    ));
    assert!(matches!(
        wilson_ln_k(&wide, wide.tc, 1e5),
        Err(Error::InvalidInput { name: "omega", .. })
    ));
    assert!(matches!(
        wilson_pressure(&wide, wide.tc),
        Err(Error::InvalidInput { name: "omega", .. })
    ));
}

/// A bad `tc` is named before `t`, and `t` before `p`.
#[test]
fn checks_follow_the_signature_order() {
    let c = COMPS[0];
    let zero_tc = Component { tc: 0.0, ..c };
    assert!(matches!(
        wilson_k(&zero_tc, 0.0, 0.0),
        Err(Error::InvalidInput { name: "tc", .. })
    ));
    assert!(matches!(
        wilson_k(&c, 0.0, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}

/// A result that overflows is `NoValue`.
#[test]
fn overflow_is_no_value() {
    let c = COMPS[0];
    assert!(matches!(
        wilson_k(&c, c.tc, 1e-306),
        Err(Error::NoValue { .. })
    ));
    let huge = Component { pc: 1.0e308, ..c };
    assert!(matches!(
        wilson_pressure(&huge, 2.0 * c.tc),
        Err(Error::NoValue { .. })
    ));
}
