//! Independent release verification and reproducible defect witnesses.
mod common;

use ricemath_cubic_eos::{Family, Float, m_factor};

#[test]
fn fresh_oracle_points() {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py"));
    assert!(text.lines().count() > 2);
}

#[test]
fn published_coefficients_round_once() {
    let w = 0.717_f32;
    let expected = <f32 as Float>::from_f64(m_factor(Family::Pr78, f64::from(w)).unwrap());
    assert_eq!(m_factor(Family::Pr78, w).unwrap(), expected);
}
