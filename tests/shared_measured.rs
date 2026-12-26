//! The measured-value types are the shared types of `ricemath-core`.

use ricemath_cubic_eos::uncertain::{Measured, UncertainError};
use num_core::measured::Measured as Shared;

#[test]
fn shared_measured_goes_into_u_function() {
    let m: Shared<f64> = Shared::new(0.2, 0.01).unwrap();
    let r = ricemath_cubic_eos::eos::m_factor_u(ricemath_cubic_eos::eos::Family::Pr, m).unwrap();
    assert!(r.value.is_finite() && r.std_dev > 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let f = num_core::Fraction::new(1, 4).unwrap();
    let m = Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn bad_std_dev_text_is_unchanged() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
