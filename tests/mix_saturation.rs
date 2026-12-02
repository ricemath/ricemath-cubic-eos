//! Given normalized or scaled feeds, saturation returns equilibrium phase compositions.
use ricemath_cubic_eos::fugacity::{
    SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure,
};
use ricemath_cubic_eos::{Component, Family, Float, Mixture};

fn pure<T: Float>() {
    let c = [Component {
        tc: T::from_f64(190.6),
        pc: T::from_f64(4.6e6),
        omega: T::from_f64(0.011),
    }];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let t = T::from_f64(140.0);
    let expected = saturation_pressure(Family::Pr, &c[0], t).unwrap();
    for solve in [bubble_pressure, dew_pressure] {
        let p = solve(
            &mix,
            &[T::TWO],
            t,
            &mut [T::ZERO; SATURATION_WORK],
            &mut [T::ZERO],
        )
        .unwrap();
        assert!((p / expected - T::ONE).abs() <= T::from_f64(128.0) * T::EPSILON);
    }
}
#[test]
fn pure_f64() {
    pure::<f64>();
}
#[test]
fn pure_f32() {
    pure::<f32>();
}
