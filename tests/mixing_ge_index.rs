//! `KijModel::value` returns 0 for an index outside the matrix.

use ricemath_cubic_eos::mixing_ge::KijModel;

fn model() -> KijModel<'static, f64> {
    KijModel::new(2, &[0.0, 0.03, 0.01, 0.0], &[], &[]).unwrap()
}

#[test]
fn row_outside_gives_zero() {
    assert_eq!(model().value(2, 0, 300.0), 0.0);
}

#[test]
fn column_outside_gives_zero() {
    assert_eq!(model().value(0, 2, 300.0), 0.0);
}

#[test]
fn both_outside_give_zero() {
    assert_eq!(model().value(2, 2, 300.0), 0.0);
    assert_eq!(model().value(usize::MAX, usize::MAX, 300.0), 0.0);
}

#[test]
fn inside_unchanged() {
    assert_eq!(model().value(0, 1, 300.0), 0.03);
    assert_eq!(model().value(1, 0, 300.0), 0.01);
}
