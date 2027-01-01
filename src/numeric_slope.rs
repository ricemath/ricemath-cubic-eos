//! Slopes by central differences, for the forms with uncertainty that have no analytic derivative.
//!
//! The rule is the first-order rule `s^2 = sum (df/dx_i s_i)^2` for independent inputs. A slope is accepted only
//! if the slope from the left, the slope from the right and two step widths agree. At a corner, a step or an
//! infinite slope there is no result: a wrong number never comes out.

use crate::error::Error;
use crate::float::Float;
use crate::uncertain::{Measured, Uncertain, Unavailable, UncertainError, Warning, WarningKind};

/// Largest step as a part of the input (or of its standard deviation, if that is larger).
const STEP: f64 = 1e-3;
/// Number of step widths, each a quarter of the one before.
const TRIES: usize = 8;

const NO_SLOPE: UncertainError = UncertainError::Unavailable(Unavailable {
    reason: "no single finite slope at this input",
});

/// Rounding noise of a difference quotient with the step `h`.
fn noise(h: f64, values: [f64; 3]) -> f64 {
    let largest = values.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
    256.0 * f64::EPSILON * largest / h
}

/// Slope from both sides, or `None` if a point is outside the domain or the sides do not agree.
fn both_sides(g: &impl Fn(f64) -> Option<f64>, x: f64, f0: f64, h: f64) -> Option<f64> {
    let (right1, left1) = (g(x + h)?, g(x - h)?);
    let (right2, left2) = (g(x + 0.5 * h)?, g(x - 0.5 * h)?);
    let right = (4.0 * right2 - 3.0 * f0 - right1) / h;
    let left = (3.0 * f0 - 4.0 * left2 + left1) / h;
    let wide = (right1 - left1) / (2.0 * h);
    let narrow = (right2 - left2) / h;
    let slope = (4.0 * narrow - wide) / 3.0;
    let bend = (right1 - 2.0 * f0 + left1).abs() / h;
    let limit = 1e-4 * (right.abs() + left.abs()) + 1e-3 * bend + noise(h, [f0, right1, left1]);
    let agree = (right - left).abs() <= limit && (slope - narrow).abs() <= limit;
    (agree && slope.is_finite()).then_some(slope)
}

/// Slope from one side (`side` is 1 or -1), for a value at the edge of the domain.
fn one_side(g: &impl Fn(f64) -> Option<f64>, x: f64, f0: f64, h: f64, side: f64) -> Option<f64> {
    let (a, b, c) = (
        g(x + side * h)?,
        g(x + side * 0.5 * h)?,
        g(x + side * 0.25 * h)?,
    );
    let wide = (4.0 * b - 3.0 * f0 - a) / h;
    let narrow = (4.0 * c - 3.0 * f0 - b) / (0.5 * h);
    let slope = side * (4.0 * narrow - wide) / 3.0;
    let limit = 1e-3 * narrow.abs() + noise(h, [f0, a, b]);
    ((wide - narrow).abs() <= limit && slope.is_finite()).then_some(slope)
}

/// Slope of `g` at `x`; `u` is the standard deviation of the input (more than 0).
fn slope(g: &impl Fn(f64) -> Option<f64>, x: f64, u: f64) -> Option<f64> {
    let f0 = g(x)?;
    let first = STEP * x.abs().max(u);
    let steps = || core::iter::successors(Some(first), |h| Some(0.25 * h)).take(TRIES);
    if let Some(s) = steps().find_map(|h| both_sides(g, x, f0, h)) {
        return Some(s);
    }
    let last = steps().last()?;
    match (g(x - last), g(x + last)) {
        (None, Some(_)) => steps().find_map(|h| one_side(g, x, f0, h, 1.0)),
        (Some(_), None) => steps().find_map(|h| one_side(g, x, f0, h, -1.0)),
        _ => None,
    }
}

/// `x` with the input number `i` changed to `v`.
fn with_input<const N: usize>(x: &[f64; N], i: usize, v: f64) -> [f64; N] {
    let mut y = *x;
    if let Some(c) = y.get_mut(i) {
        *c = v;
    }
    y
}

/// Standard deviation of each of the `M` results of `f`, for independent inputs `x` with the standard
/// deviations `u`. An input with the standard deviation 0 is not varied.
///
/// # Errors
/// A result has no single finite slope for an input that has a standard deviation.
pub(crate) fn std_devs<const N: usize, const M: usize>(
    f: impl Fn(&[f64; N]) -> Option<[f64; M]>,
    names: &[&'static str; N],
    x: &[f64; N],
    u: &[f64; N],
) -> Result<([f64; M], Option<Warning>), UncertainError> {
    let mut out = [0.0_f64; M];
    let mut warning = None;
    for (i, ((xi, ui), name)) in x.iter().zip(u).zip(names).enumerate() {
        if *ui <= 0.0 {
            continue;
        }
        for (j, o) in out.iter_mut().enumerate() {
            let g = |v: f64| {
                f(&with_input(x, i, v))
                    .and_then(|r| r.get(j).copied())
                    .filter(|r| r.is_finite())
            };
            let part = slope(&g, *xi, *ui).ok_or(NO_SLOPE)? * ui;
            *o = libm::hypot(*o, part);
        }
        let outside = |v: f64| f(&with_input(x, i, v)).is_none();
        if warning.is_none() && (outside(xi - 2.0 * ui) || outside(xi + 2.0 * ui)) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    if out.iter().all(|s| s.is_finite()) {
        Ok((out, warning))
    } else {
        Err(NO_SLOPE)
    }
}

/// A form with uncertainty for a plain function with `N` real inputs and one real result.
///
/// The value is the plain result, bit for bit. The standard deviation comes from `std_devs`.
///
/// # Errors
/// The plain error as `UncertainError::Plain`, or no single finite slope.
pub(crate) fn scalar_u<T: Float, const N: usize>(
    plain: impl Fn(&[T; N]) -> Result<T, Error>,
    names: &[&'static str; N],
    inputs: [Measured<T>; N],
) -> Result<Uncertain<T>, UncertainError> {
    let x = inputs.map(|m| m.value());
    let value = plain(&x)?;
    let xf = x.map(Float::to_f64);
    let uf = inputs.map(|m| m.std_dev().to_f64());
    if uf.iter().all(|s| *s == 0.0) {
        return Ok(Uncertain {
            value,
            std_dev: T::ZERO,
            warning: None,
        });
    }
    let f = |a: &[f64; N]| {
        plain(&a.map(T::from_f64))
            .ok()
            .map(|v| [v.to_f64()])
    };
    let ([s], warning) = std_devs(f, names, &xf, &uf)?;
    Ok(Uncertain {
        value,
        std_dev: T::from_f64(s),
        warning,
    })
}

#[cfg(test)]
mod tests {
    use super::slope;

    #[test]
    fn smooth_functions_have_the_analytic_slope() {
        let near = |a: Option<f64>, b: f64| {
            assert!(
                (a.unwrap() - b).abs() <= 1e-8 * b.abs().max(1.0),
                "{a:?} {b}"
            );
        };
        near(slope(&|x| Some(libm::sin(x)), 1.2, 0.01), libm::cos(1.2));
        near(slope(&|x| Some(x * x), 0.0, 0.5), 0.0);
        near(slope(&|x| Some(libm::exp(x)), 5.0, 1e-9), libm::exp(5.0));
        near(
            slope(&|x| (x >= 0.0).then(|| libm::pow(x, 1.5)), 4.0, 9.0),
            3.0,
        );
        // The corner at 1 is nearer than the first step.
        near(slope(&|x: f64| Some((x - 1.0).abs()), 1.0001, 0.1), 1.0);
    }

    #[test]
    fn an_edge_of_the_domain_uses_one_side() {
        let s = slope(&|x| (x >= 0.0).then(|| libm::sin(x)), 0.0, 0.1).unwrap();
        assert!((s - 1.0).abs() < 1e-7);
        let s = slope(&|x| (x <= 2.0).then_some(x * x), 2.0, 0.1).unwrap();
        assert!((s - 4.0).abs() < 1e-7);
    }

    #[test]
    fn a_corner_a_step_and_an_infinite_slope_have_no_result() {
        assert_eq!(slope(&|x: f64| Some(x.abs()), 0.0, 0.1), None);
        assert_eq!(
            slope(
                &|x: f64| Some(if x < 1.0 { x } else { 1.01 * x - 0.01 }),
                1.0,
                0.1
            ),
            None
        );
        assert_eq!(
            slope(&|x: f64| Some(if x < 3.0 { 0.0 } else { 1.0 }), 3.0, 0.1),
            None
        );
        assert_eq!(
            slope(&|x| (x >= 0.0).then(|| libm::sqrt(x)), 0.0, 0.1),
            None
        );
    }
}
