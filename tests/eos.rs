//! Tests of the pure-component functions of the seed: the replay of every fixture row with
//! the routes O, X and P, and properties (limits, scale, the van der Waals case).

mod common;

use common::family;
use ricemath_cubic_eos::{
    Component, Error, Family, Float, alpha, m_factor, omega_a, omega_b, pure_a, pure_b, pure_da_dt,
};

fn comp<T: Float>(a: &[T]) -> Component<T> {
    Component {
        tc: a[1],
        pc: a[2],
        omega: a[3],
    }
}

fn fam<T: Float>(a: &[T]) -> Family {
    family(a[0].to_f64())
}

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 7] {
    [
        common::replay::<T, _>("omega_a", |a| Ok(omega_a::<T>(fam(a)))).counts(),
        common::replay::<T, _>("omega_b", |a| Ok(omega_b::<T>(fam(a)))).counts(),
        common::replay::<T, _>("m_factor", |a| m_factor(fam(a), a[1])).counts(),
        common::replay::<T, _>("alpha", |a| alpha(fam(a), a[1], a[2])).counts(),
        common::replay::<T, _>("pure_a", |a| pure_a(fam(a), &comp(a), a[4])).counts(),
        common::replay::<T, _>("pure_da_dt", |a| pure_da_dt(fam(a), &comp(a), a[4])).counts(),
        common::replay::<T, _>("pure_b", |a| pure_b(fam(a), &comp(a))).counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [
            (4, 0, 4),
            (4, 0, 4),
            (43, 3, 40),
            (104, 20, 84),
            (126, 18, 108),
            (126, 18, 108),
            (49, 13, 36)
        ]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [
            (4, 0, 4),
            (4, 0, 4),
            (43, 3, 40),
            (104, 20, 84),
            (126, 18, 108),
            (126, 18, 108),
            (49, 13, 36)
        ]
    );
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

const C: Component<f64> = Component {
    tc: 369.89,
    pc: 4.2512e6,
    omega: 0.1521,
};

/// Route P: alpha is 1 at the critical temperature, so `a(Tc) = Omega_a (R Tc)^2 / Pc`; van
/// der Waals has alpha 1 and `da/dT = 0` at every temperature.
#[test]
fn critical_point_and_van_der_waals() {
    for f in [Family::Srk, Family::Pr, Family::Pr78] {
        assert_eq!(alpha(f, 0.3_f64, 1.0).unwrap().to_bits(), 1.0_f64.to_bits());
        let a = pure_a(f, &C, C.tc).unwrap();
        let rtc = ricemath_cubic_eos::GAS_CONSTANT * C.tc;
        assert!(close(a, omega_a::<f64>(f) * rtc * rtc / C.pc, 2.0));
    }
    for t in [100.0, 369.89, 2000.0] {
        assert_eq!(
            pure_da_dt(Family::VanDerWaals, &C, t)
                .unwrap()
                .abs()
                .to_bits(),
            0
        );
        assert!(close(
            pure_a(Family::VanDerWaals, &C, t).unwrap(),
            pure_a(Family::VanDerWaals, &C, 1.0).unwrap(),
            0.0
        ));
    }
}

/// Route P: `da/dT` agrees with a central difference of `a(T)`.
#[test]
fn derivative_matches_a_difference() {
    for f in [Family::Srk, Family::Pr, Family::Pr78] {
        for t in [200.0, 369.89, 600.0] {
            let h = 1e-3;
            let fd = (pure_a(f, &C, t + h).unwrap() - pure_a(f, &C, t - h).unwrap()) / (2.0 * h);
            let d = pure_da_dt(f, &C, t).unwrap();
            assert!((d - fd).abs() <= 1e-7 * d.abs(), "{f:?} {t}: {d} {fd}");
        }
    }
}

/// Route P: `b` scales with `Tc / Pc`; the Omega constants give `Zc = 1/3 + ...` that the
/// families state (`Omega_b` of van der Waals is 1/8).
#[test]
fn co_volume_scale() {
    let b1 = pure_b(Family::Pr, &C).unwrap();
    let twice = Component {
        tc: 2.0 * C.tc,
        ..C
    };
    assert!(close(pure_b(Family::Pr, &twice).unwrap(), 2.0 * b1, 2.0));
    assert_eq!(
        omega_b::<f64>(Family::VanDerWaals).to_bits(),
        0.125_f64.to_bits()
    );
    assert_eq!(
        omega_a::<f32>(Family::Pr).to_bits(),
        omega_a::<f32>(Family::Pr78).to_bits()
    );
}

/// The input checks name the field of the component and the argument.
#[test]
fn input_checks() {
    let bad = |c: Component<f64>, t: f64| match pure_a(Family::Pr, &c, t) {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(bad(Component { tc: 0.0, ..C }, 300.0), "tc");
    assert_eq!(bad(Component { pc: f64::NAN, ..C }, 300.0), "pc");
    assert_eq!(bad(Component { omega: 3.5, ..C }, 300.0), "omega");
    assert_eq!(bad(C, -1.0), "t");
    assert_eq!(bad(C, 1e9), "t");
    assert!(matches!(
        alpha(Family::Pr78, 0.7_f32, 20.0),
        Err(Error::InvalidInput { name: "tr", .. })
    ));
    assert!(matches!(
        m_factor(Family::Srk, f64::INFINITY),
        Err(Error::InvalidInput { name: "omega", .. })
    ));
}
