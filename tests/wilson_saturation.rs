//! Wilson saturation estimates: oracle replay and independent identities.
use ricemath_cubic_eos::{
    Component,
    wilson::{
        wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure,
        wilson_dew_temperature,
    },
};
#[test]
fn pure_round_trip() {
    let c = [Component {
        tc: 300.0_f64,
        pc: 4.0e6,
        omega: 0.1,
    }];
    let p = wilson_bubble_pressure(&c, &[1.0], 250.0).unwrap();
    assert_eq!(p, wilson_dew_pressure(&c, &[1.0], 250.0).unwrap());
    assert!((wilson_bubble_temperature(&c, &[1.0], p).unwrap() - 250.0).abs() < 1e-10);
    assert!((wilson_dew_temperature(&c, &[1.0], p).unwrap() - 250.0).abs() < 1e-10);
}
