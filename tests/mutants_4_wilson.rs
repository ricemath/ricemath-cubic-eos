//! Tests that kill mutants of `src/wilson.rs` (`saturation_residual`, `saturation_temperature`).
//!
//! Each result is checked through the public `wilson_k`, which shares no solver code: at a bubble
//! temperature `sum(x K) = 1`, and at a dew temperature `sum(y / K) = 1`.
use ricemath_cubic_eos::wilson::{wilson_bubble_temperature, wilson_dew_temperature};
use ricemath_cubic_eos::{wilson_k, Component, Error};

fn comp(tc: f64, pc: f64, omega: f64) -> Component<f64> {
    Component { tc, pc, omega }
}

fn bubble_sum(comps: &[Component<f64>], x: &[f64], t: f64, p: f64) -> f64 {
    let total: f64 = x.iter().sum();
    comps
        .iter()
        .zip(x)
        .filter(|(_, xi)| **xi > 0.0)
        .map(|(c, &xi)| (xi / total) * wilson_k(c, t, p).unwrap())
        .sum()
}

fn dew_sum(comps: &[Component<f64>], y: &[f64], t: f64, p: f64) -> f64 {
    let total: f64 = y.iter().sum();
    comps
        .iter()
        .zip(y)
        .filter(|(_, yi)| **yi > 0.0)
        .map(|(c, &yi)| (yi / total) / wilson_k(c, t, p).unwrap())
        .sum()
}

fn assert_bubble(comps: &[Component<f64>], x: &[f64], p: f64) -> f64 {
    let t = wilson_bubble_temperature(comps, x, p).unwrap();
    assert!(t.is_finite() && t > 0.0, "t = {t}");
    let s = bubble_sum(comps, x, t, p);
    assert!((s - 1.0).abs() < 1e-9, "sum(x K) = {s} at t = {t}");
    t
}

fn assert_dew(comps: &[Component<f64>], y: &[f64], p: f64) -> f64 {
    let t = wilson_dew_temperature(comps, y, p).unwrap();
    assert!(t.is_finite() && t > 0.0, "t = {t}");
    let s = dew_sum(comps, y, t, p);
    assert!((s - 1.0).abs() < 1e-9, "sum(y / K) = {s} at t = {t}");
    t
}

fn missing() -> Error {
    Error::NoValue {
        reason: "no finite positive Wilson saturation temperature",
    }
}

// A component with a tiny tc makes the first bracket [0, 1e20] wide: bisection alone needs more
// than 100 steps there, so the solve needs correct Newton steps (derivative, step and bracket test).
#[test]
fn wide_bracket_bubble_needs_newton_steps() {
    let comps = [comp(1e-20, 1e3, 0.0), comp(300.0, 4e6, 0.1)];
    assert_bubble(&comps, &[0.01, 0.99], 1e5);
}

#[test]
fn wide_bracket_dew_needs_newton_steps() {
    let comps = [comp(1e-20, 1e3, 0.0), comp(300.0, 4e6, 0.1)];
    assert_dew(&comps, &[0.01, 0.99], 1e5);
}

#[test]
fn moderate_bubble_and_dew_temperatures_meet_their_sums() {
    let comps = [
        comp(190.564, 4.5992e6, 0.01142),
        comp(425.125, 3.796e6, 0.201),
    ];
    for p in [1e4, 1e5, 1e6, 3e6] {
        assert_bubble(&comps, &[0.3, 0.7], p);
        assert_dew(&comps, &[0.3, 0.7], p);
    }
}

// A zero dew fraction with tc = 1e308 gives a NaN term (`-inf + inf`) once tc * u overflows; the
// residual must skip it.
#[test]
fn zero_fraction_with_overflowing_term_is_skipped() {
    let comps = [comp(1.0, 1e5, 0.0), comp(1e308, 1e5, 0.0)];
    let t = assert_dew(&comps, &[1.0, 0.0], 2e4);
    assert!(t < 1.0, "t = {t}");
}

// A zero fraction, or a constant (omega = -1) component, with a tiny tc must not set the first
// bracket end: with u = 1 / tc = 1e300 the solve cannot converge in 100 steps.
#[test]
fn zero_fraction_does_not_set_the_bracket() {
    let comps = [comp(300.0, 4e6, 0.1), comp(1e-300, 1e5, 0.0)];
    assert_bubble(&comps, &[1.0, 0.0], 1e6);
    assert_dew(&comps, &[1.0, 0.0], 1e6);
}

#[test]
fn constant_component_does_not_set_the_bracket() {
    let comps = [comp(300.0, 4e6, 0.1), comp(1e-300, 1e5, -1.0)];
    assert_bubble(&comps, &[0.5, 0.5], 1e6);
}

// The first bracket end is 1 / tc; with tc = 1e300 the value tc (not 1 / tc) cannot converge.
#[test]
fn large_tc_uses_the_inverse_for_the_bracket() {
    let c = [comp(1e300, 4e6, 0.1)];
    assert_bubble(&c, &[1.0], 2e6);
    assert_dew(&c, &[1.0], 2e6);
}

// The bracket end doubles: from 1 / tc = 1000 it must reach u = 1430; adding 2 a hundred times
// reaches only 1200.
#[test]
fn bracket_end_grows_by_doubling() {
    let c = [comp(1e-3, 1e6, 0.0)];
    let t = assert_bubble(&c, &[1.0], 1e5);
    assert!(t < 1e-3 / 1.2, "t = {t}");
}

// The first Newton point is the half of the bracket end. With 1 / tc = 1e308, twice the end is inf.
#[test]
fn first_point_is_half_the_bracket_end() {
    let c = [comp(1e-308, 2e6, 0.0)];
    assert_bubble(&c, &[1.0], 3e6);
    assert_dew(&c, &[1.0], 3e6);
}

// The floor is sum(x pc) over constant components with normalized x: amounts [1, 1] give
// floor = 0.5 * 2e6 = 1e6.
#[test]
fn bubble_floor_uses_normalized_fraction_times_pc() {
    let comps = [comp(300.0, 2e6, -1.0), comp(300.0, 2e6, 0.0)];
    assert_bubble(&comps, &[1.0, 1.0], 1.5e6);
    assert_eq!(
        wilson_bubble_temperature(&comps, &[1.0, 1.0], 1e6),
        Err(missing())
    );
    assert_eq!(
        wilson_bubble_temperature(&comps, &[1.0, 1.0], 9e5),
        Err(missing())
    );
}

// At p equal to the floor (here 0.5 * 2 = 1 Pa, ln terms cancel exactly) there is no root.
#[test]
fn bubble_pressure_exactly_at_the_floor_has_no_temperature() {
    let comps = [comp(300.0, 2.0, -1.0), comp(300.0, 2.0, 0.0)];
    assert_eq!(
        wilson_bubble_temperature(&comps, &[1.0, 1.0], 1.0),
        Err(missing())
    );
}
