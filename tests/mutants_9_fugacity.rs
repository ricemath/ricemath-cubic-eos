//! Tests that kill mutants of `src/fugacity.rs` (row 9): states where a changed start,
//! bracket or stop rule changes the answer a caller sees.
use ricemath_cubic_eos::fugacity::{
    SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure, saturation_temperature,
    stability_test,
};
use ricemath_cubic_eos::{Component, Error, Family, Float, Mixture};

fn comp<T: Float>(tc: f64, pc: f64, omega: f64) -> Component<T> {
    Component {
        tc: T::from_f64(tc),
        pc: T::from_f64(pc),
        omega: T::from_f64(omega),
    }
}

/// Bubble or dew pressure of methane (fraction `x`) with a second component.
fn binary<T: Float>(
    family: Family,
    second: (f64, f64, f64),
    kij: f64,
    x: f64,
    t: f64,
    dew: bool,
) -> Result<T, Error> {
    let comps = [
        comp::<T>(190.6, 4.6e6, 0.011),
        comp(second.0, second.1, second.2),
    ];
    let k = [T::ZERO, T::from_f64(kij), T::from_f64(kij), T::ZERO];
    let mix = Mixture::new(family, &comps, &k).unwrap();
    let feed = [T::from_f64(x), T::from_f64(1.0 - x)];
    let mut work = [T::ZERO; 2 * SATURATION_WORK];
    let solve = if dew { dew_pressure } else { bubble_pressure };
    solve(&mix, &feed, T::from_f64(t), &mut work, &mut [T::ZERO; 2])
}

const ETHANE: (f64, f64, f64) = (305.3, 4.9e6, 0.1);
const HEXANE: (f64, f64, f64) = (507.6, 3.0e6, 0.3);

/// Given feed amounts near `1e200`, when stability is tested, then the answer is that of the
/// same feed near 1, because only the mole fractions matter.
#[test]
fn stability_test_accepts_very_large_amounts() {
    let comps = [comp::<f64>(190.6, 4.6e6, 0.011), comp(507.6, 3.0e6, 0.3)];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let solve = |scale: f64| {
        let mut out = [0.0; 2];
        let feed = [scale, scale];
        let tm = stability_test(&mix, &feed, 250.0, 2e6, &mut [0.0; 12], &mut out).unwrap();
        (tm, out)
    };
    let (small, big) = (solve(1.0), solve(1e200));
    assert!((small.0 - big.0).abs() <= 1e-9, "{small:?} {big:?}");
    assert!((small.1[0] - big.1[0]).abs() <= 1e-9, "{small:?} {big:?}");
}

/// Given Peng-Robinson close to the critical pressure, when the saturation temperature is
/// solved, then it converges to a temperature whose saturation pressure is that pressure.
#[test]
fn saturation_temperature_converges_near_critical() {
    let c = comp::<f64>(190.6, 4.6e6, 1.2);
    let p = c.pc * 0.99999;
    let t = saturation_temperature(Family::Pr, &c, p).unwrap();
    assert!(t < c.tc);
    let back = saturation_pressure(Family::Pr, &c, t).unwrap();
    assert!((back / p - 1.0).abs() <= 1e-9, "{back} {p}");
}

/// Given an `f32` state whose Wilson start is below the pressure bracket, when the saturation
/// temperature is solved, then the reset to the middle of the bracket lets it converge.
#[test]
fn saturation_temperature_with_reset_pressure_start() {
    let c = comp::<f32>(190.6, 1e36, 3.0);
    let t = saturation_temperature(Family::VanDerWaals, &c, c.pc * 0.03).unwrap();
    assert!(t > 0.0 && t < c.tc, "{t}");
}

/// Given `f32` data where `B` underflows to zero, when the saturation pressure is asked, then
/// the answer is `NoValue` for the parameters, not an input error of the root solver.
#[test]
fn saturation_pressure_zero_b_is_not_representable() {
    let c = comp::<f32>(1e-18, 1e36, 0.0);
    let err = saturation_pressure(Family::Pr78, &c, c.tc * 0.1).unwrap_err();
    let reason = "saturation parameters not representable";
    assert_eq!(err, Error::NoValue { reason });
}

/// Given `f32` pressures just below `pc`, when the temperature iteration cannot converge, then
/// it never leaves `t < tc`: the error is the pressure solver's, not "requires t < tc".
#[test]
fn saturation_temperature_stays_below_tc() {
    for omega in [0.2, 1.2, 2.0, 3.0] {
        let c = comp::<f32>(190.6, 4.6e6, omega);
        let p = c.pc * <f32 as Float>::from_f64(0.999_999_9);
        let err = saturation_temperature(Family::Srk, &c, p).unwrap_err();
        let reason = "saturation pressure exceeded 100 steps";
        assert_eq!(err, Error::NoConvergence { reason }, "{omega}");
    }
}

/// Given a dew point with a tiny incipient fraction, when solved, then it converges.
#[test]
fn dew_pressure_converges_with_a_tiny_incipient_fraction() {
    let p = binary::<f64>(Family::Srk, HEXANE, 0.5, 0.8, 100.0, true).unwrap();
    assert!(p > 0.0 && p < 1e-6, "{p}");
}

/// Given states whose `ln K` residuals stay above 64 eps, when solved, then no pressure is
/// returned: every residual must meet the stop rule.
#[test]
fn mixture_pressure_requires_every_residual() {
    let reason = "mixture saturation pressure exceeded 500 steps";
    let stalled = Error::NoConvergence { reason };
    let a = binary::<f32>(Family::Pr78, HEXANE, 0.0, 0.05, 100.0, false);
    assert_eq!(a.unwrap_err(), stalled);
    let b = binary::<f64>(Family::Srk, HEXANE, 0.0, 0.001, 100.0, false);
    assert_eq!(b.unwrap_err(), stalled);
    let c = binary::<f32>(Family::Pr, HEXANE, 0.0, 0.3, 150.0, true);
    assert_eq!(c.unwrap_err(), stalled);
}

/// Given a dew point that runs into equal phases, when solved, then it is reported as trivial.
#[test]
fn dew_pressure_reports_the_trivial_solution() {
    let err = binary::<f32>(Family::Pr78, ETHANE, 0.5, 0.3, 290.0, true).unwrap_err();
    let reason = "trivial saturation solution";
    assert_eq!(err, Error::NoValue { reason });
}
