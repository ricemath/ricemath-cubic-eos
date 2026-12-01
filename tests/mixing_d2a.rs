//! Tests of the second temperature derivative of the mixture parameter.

use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
use ricemath_cubic_eos::{Component, Family, Mixture};

#[test]
fn derivative_is_finite_and_checks_work() {
    let components = [Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.01142 }];
    let mix = Mixture::new(Family::Pr, &components, &[]).unwrap();
    assert!(mixture_d2a_dt2(&mix, &[1.0], 250.0, &mut [0.0; 3]).unwrap().is_finite());
    assert!(matches!(mixture_d2a_dt2(&mix, &[1.0], 250.0, &mut []), Err(ricemath_cubic_eos::Error::InvalidInput { name: "work", .. })));
}
