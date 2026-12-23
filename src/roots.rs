//! The roots of the cubic in the compressibility factor `Z`, and the choice of the root of a
//! phase.
//!
//! Status: implemented. Row `CUBIC-ROOTS-AND-PHASE-SELECTION` writes this module and its test
//! file `tests/roots.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions and the type to write (keep each signature exactly; the spec file holds the
//! formula, the input rules, the citations and the routes). `a` and `b` are the reduced
//! parameters `A = a P / (R T)^2` and `B = b P / (R T)` (`crate::MixParams::reduced`).
//!
//! ```text
//! /// The real roots Z > B of the cubic, ascending; z[count..] are 0.
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Roots<T> { pub count: usize, pub z: [T; 3] }
//! pub fn z_roots<T: Float>(family: Family, a: T, b: T) -> Result<Roots<T>, Error>
//! pub fn z_phase<T: Float>(family: Family, a: T, b: T, phase: Phase) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/roots.yaml` | `z_roots`, `z_phase` | `z_roots (family, A, B, code)`: code 0 the count, 1 to 3 the root `z[code - 1]`; `z_phase (family, A, B, phase)` |
//!
//! Input rules (checked first, in the order of the signature): `a` finite and `>= 0` (else
//! `InvalidInput` `a`); `b` finite and `> 0` (`crate::error::check_positive`, name `b`).
//! When no root is greater than `B`: `Error::NoValue` (does not happen for valid input).
//!
//! Method (keep it: the tolerance factors of the fixture rows were measured for it with a
//! float mirror, `tools/oracle/mirror.py`). `(d1, d2) = family.deltas()`, `u = d1 + d2`,
//! `w = d1 d2`. Constants are `T::from_f64` of the decimal literals.
//!
//! ```text
//! c2 = (u - 1) B - 1;  c1 = (A + w B B) - u B (B + 1);  c0 = -(A B + w B B (B + 1))
//! c23 = c2 / 3;  p = c1 - c2 c23;  q = (2 c23 c23 c23 - c23 c1) + c0
//! h = q / 2;  p3 = p / 3;  disc = h h + p3 p3 p3
//! disc > 0:  sd = sqrt(disc);  w3 = cbrt(-h - sd) when h >= 0, else cbrt(-h + sd)
//!            t = 0 when w3 is 0, else w3 - p3 / w3
//! else:      r = sqrt(-p3);  t = 0 when r is 0,
//!            else t = 2 r cos(acos(clamp(-h / (r r r), -1, 1)) / 3)
//! z1 = polish(t - c23)                      (the largest root)
//! deflation: z1 = 0: e1 = c2, e0 = c1;  else e0 = -c0 / z1, e1 = (e0 - c1) / z1
//! d = e1 e1 - 4 e0;  when d >= 0: qq = -(e1 + sign(e1) sqrt(d)) / 2  (sign(0) = +1)
//!     the pair is (qq, e0 / qq), or (0, 0) when qq is 0; polish each
//! keep the roots > B, sort ascending
//! polish(z): at most 4 Newton steps on f = ((z + c2) z + c1) z + c0,
//!     f' = (3 z + 2 c2) z + c1; stop when f' is 0 (no step) or after a step with
//!     |step| <= eps |z| (z = z - step first)
//! ```
//!
//! `z_phase`: `Liquid` the smallest kept root, `Vapor` the largest, `Stable` the root with the
//! least `g(z) = ((z - 1) - r.ln_z_minus_b(z)) - (A / B) r.log_term(family, z)` with
//! `r = crate::Reduced { a: A, b: B }`; start with the smallest root and take a later root only
//! when its `g` is strictly less.
//!
//! The backward deflation (`e0` from `c0`, `e1` from `c1`) keeps the small liquid roots
//! accurate when `B` is small; the forward form `e1 = c2 + z1` loses them in `f32`.

use crate::eos::{Family, Phase, Reduced};
use crate::error::{Error, check_positive, value};
use crate::float::Float;

/// The real roots `Z > B` of `Z^3 + c2 Z^2 + c1 Z + c0 = 0`, ascending.
///
/// Returned by [`z_roots`] for finite `A >= 0`, finite `B > 0`; unused entries are zero.
///
/// # Errors
///
/// Construction by [`z_roots`] checks the inputs and rejects nonfinite results.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, roots::z_roots};
/// let roots = z_roots(Family::Srk, 0.0_f64, 0.125).unwrap();
/// assert_eq!(roots.count, 1);
/// assert!((roots.z[0] - 1.125).abs() <= 16.0 * f64::EPSILON * 1.125);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roots<T> {
    /// Number of roots greater than `B`, from 1 to 3.
    pub count: usize,
    /// Roots in ascending order; entries from `count` onward are zero.
    pub z: [T; 3],
}

/// Solves `Z^3 + c2 Z^2 + c1 Z + c0 = 0` for the real roots `Z > B`.
///
/// Coefficients and the Cardano/trigonometric method are given in the module doc.
/// Backward deflation preserves small roots; each candidate receives Newton polishing.
///
/// # Usage
///
/// Use this to inspect all admissible compressibility roots in ascending order; use
/// [`z_phase`] when only a liquid, vapor, or stable root is needed.
/// Inputs are dimensionless reduced parameters `A` (`a`, finite `>= 0`) and `B` (`b`, finite `> 0`),
/// obtained from [`crate::MixParams::reduced`], not the dimensional mixture parameters.
/// Only the first `count` entries of the result are roots. Near double roots the root count
/// is ill-conditioned; these cases are excluded from the fixture accuracy bounds.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `a` when nonfinite or negative, then `b` when nonfinite
/// or nonpositive. [`Error::NoValue`] reports a nonfinite result or no root greater than `b`.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, z_roots};
/// let r = z_roots(Family::Pr, 0.0_f64, 0.125).unwrap();
/// assert_eq!(r.count, 1);
/// assert!((r.z[0] - 1.125).abs() <= 16.0 * f64::EPSILON * 1.125);
/// ```
///
/// # See also
///
/// [`z_phase`] selects one root; [`crate::MixParams::reduced`] forms the dimensionless inputs;
/// [`crate::pressure`] evaluates pressure from molar volume instead.
///
/// Further reading: [Cubic equation](https://en.wikipedia.org/wiki/Cubic_equation).
pub fn z_roots<T: Float>(family: Family, a: T, b: T) -> Result<Roots<T>, Error> {
    if !(a.is_finite() && a >= T::ZERO) {
        return Err(Error::InvalidInput {
            name: "a",
            reason: "must be finite and at least 0",
        });
    }
    check_positive("b", b)?;
    let (d1, d2) = family.deltas::<T>();
    let (u, w) = (d1 + d2, d1 * d2);
    let c2 = (u - T::ONE) * b - T::ONE;
    let c1 = (a + w * b * b) - u * b * (b + T::ONE);
    let c0 = -(a * b + w * b * b * (b + T::ONE));
    let z1 = value(polish(largest(c2, c1, c0), c2, c1, c0))?;
    let (e1, e0) = if z1 == T::ZERO {
        (c2, c1)
    } else {
        let e0 = -c0 / z1;
        ((e0 - c1) / z1, e0)
    };
    let mut candidates = [z1, T::ZERO, T::ZERO];
    let d = e1 * e1 - T::from_f64(4.0) * e0;
    if d >= T::ZERO {
        let sd = if e1 >= T::ZERO { d.sqrt() } else { -d.sqrt() };
        let qq = -(e1 + sd) / T::TWO;
        let other = if qq == T::ZERO { T::ZERO } else { e0 / qq };
        candidates = [z1, polish(qq, c2, c1, c0), polish(other, c2, c1, c0)];
    }
    candidates.sort_unstable_by(|x, y| x.partial_cmp(y).unwrap_or(core::cmp::Ordering::Equal));
    let mut roots = Roots {
        count: 0,
        z: [T::ZERO; 3],
    };
    let mut slots = roots.z.iter_mut();
    for z in candidates {
        if z > b {
            let z = value(z)?;
            if let Some(slot) = slots.next() {
                *slot = z;
                roots.count += 1;
            }
        }
    }
    if roots.count == 0 {
        return Err(Error::NoValue {
            reason: "no real root greater than B",
        });
    }
    Ok(roots)
}

fn largest<T: Float>(c2: T, c1: T, c0: T) -> T {
    let three = T::from_f64(3.0);
    let c23 = c2 / three;
    let p = c1 - c2 * c23;
    let q = (T::TWO * c23 * c23 * c23 - c23 * c1) + c0;
    let h = q / T::TWO;
    let p3 = p / three;
    let disc = h * h + p3 * p3 * p3;
    let t = if disc > T::ZERO {
        let sd = disc.sqrt();
        let w3 = if h >= T::ZERO {
            (-h - sd).cbrt()
        } else {
            (-h + sd).cbrt()
        };
        if w3 == T::ZERO { T::ZERO } else { w3 - p3 / w3 }
    } else {
        let r = (-p3).sqrt();
        if r == T::ZERO {
            T::ZERO
        } else {
            let arg = -h / (r * r * r);
            let arg = if arg < -T::ONE {
                -T::ONE
            } else if arg > T::ONE {
                T::ONE
            } else {
                arg
            };
            T::TWO * r * (arg.acos() / three).cos()
        }
    };
    t - c23
}

fn polish<T: Float>(mut z: T, c2: T, c1: T, c0: T) -> T {
    for _ in 0..4 {
        let f = ((z + c2) * z + c1) * z + c0;
        let derivative = (T::from_f64(3.0) * z + T::TWO * c2) * z + c1;
        if derivative == T::ZERO {
            break;
        }
        let step = f / derivative;
        z = z - step;
        if step.abs() <= T::EPSILON * z.abs() {
            break;
        }
    }
    z
}

/// Selects the liquid (smallest), vapor (largest), or stable root `Z > B`.
///
/// Stable minimizes `g = (Z - 1) - ln(Z - B) - (A / B) L`, using the stable logarithms
/// of [`Reduced`]; the smallest root wins a tie.
///
/// # Usage
///
/// Use this to select a phase compressibility, or [`z_roots`] to inspect every admissible root.
/// Supply dimensionless reduced `A` (`a`, finite `>= 0`) and `B` (`b`, finite `> 0`),
/// using the same EOS `family` as the mixture. [`crate::MixParams::reduced`] converts SI parameters.
/// `Liquid` and `Vapor` select the smallest and largest roots, even when only one exists.
/// Near double roots or Gibbs ties, selection is ill-conditioned and fixture bounds do not apply.
/// Do not interpret the chosen root as a molar volume: `v = Z R T / P`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `a`, or nonfinite or nonpositive `b`.
/// [`Error::NoValue`] for a nonfinite root, no root greater than `b`, or nonfinite Gibbs energy
/// when selecting the stable root.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Phase, z_phase};
/// let z = z_phase(Family::Pr, 0.0_f64, 0.125, Phase::Stable).unwrap();
/// assert!((z - 1.125).abs() <= 16.0 * f64::EPSILON * 1.125);
/// ```
///
/// # See also
///
/// [`z_roots`] returns all roots; [`crate::residual_gibbs`] evaluates the dimensional Gibbs departure;
/// [`crate::MixParams::reduced`] converts mixture parameters.
///
/// Further reading: [Cubic equation](https://en.wikipedia.org/wiki/Cubic_equation).
pub fn z_phase<T: Float>(family: Family, a: T, b: T, phase: Phase) -> Result<T, Error> {
    let roots = z_roots(family, a, b)?;
    let mut kept = roots.z.iter().take(roots.count).copied();
    let mut chosen = kept.next().ok_or(Error::NoValue {
        reason: "no real root greater than B",
    })?;
    if phase == Phase::Vapor {
        return value(kept.last().unwrap_or(chosen));
    }
    if phase == Phase::Stable {
        let r = Reduced { a, b };
        let gibbs = |z| value(((z - T::ONE) - r.ln_z_minus_b(z)) - (a / b) * r.log_term(family, z));
        let mut best = gibbs(chosen)?;
        for z in kept {
            let g = gibbs(z)?;
            if g < best {
                chosen = z;
                best = g;
            }
        }
    }
    value(chosen)
}

#[cfg(test)]
mod tests {
    use super::{largest, polish};
    use crate::Float;

    /// Given (Z-1)^2(Z+2), when the discriminant is zero, then the largest root is 1.
    #[test]
    fn largest_at_double_root() {
        assert!((largest(0.0_f64, -3.0, 2.0) - 1.0).abs() <= f64::EPSILON * 4.0);
        assert!((largest(0.0_f32, -3.0, 2.0) - 1.0).abs() <= f32::EPSILON * 4.0);
        assert_eq!(largest(0.0_f64, -3.0, -2.0).to_bits(), 2.0_f64.to_bits());
    }

    /// Given Z^3, when four Newton steps start at 81, then the result is exactly 16.
    #[test]
    fn polish_four_steps() {
        assert_eq!(
            polish(81.0_f64, 0.0, 0.0, 0.0).to_bits(),
            16.0_f64.to_bits()
        );
        assert_eq!(
            polish(81.0_f32, 0.0, 0.0, 0.0).to_bits(),
            16.0_f32.to_bits()
        );
    }

    /// Given a stationary point, when polishing, then no division by zero occurs.
    #[test]
    fn polish_zero_derivative() {
        assert_eq!(polish(0.0_f64, 0.0, 0.0, 1.0).to_bits(), 0.0_f64.to_bits());
    }

    /// Given a simple nonzero root, when polishing, then a residual remains below one ulp.
    #[test]
    fn polish_simple_root() {
        for start in [0.99_f64, 1.01] {
            let root = polish(start, 2.0, -1.0, -2.0);
            assert!((root - 1.0).abs() <= f64::EPSILON);
        }
        assert!(Float::is_finite(largest(0.0_f64, -3.0, -2.0)));
    }
    /// Given a tiny Z^3 iterate, when polishing, then the relative stop rule keeps four steps.
    #[test]
    fn polish_small_relative_steps() {
        let scale = 1.0 / 1_099_511_627_776.0;
        assert_eq!(
            polish(81.0_f64 * scale, 0.0, 0.0, 0.0).to_bits(),
            (16.0_f64 * scale).to_bits()
        );
    }

    /// Given rounded near-double cubics, when acos would leave its domain, then clamping works.
    #[test]
    fn largest_clamps_roundoff() {
        // Dyadic coefficients place the rounded discriminant at zero and |acos argument| > 1.
        let c1 = -9_079_981.0_f32 / 2_097_152.0;
        let c0 = 7_272_112.0_f32 / 2_097_152.0;
        let lower = largest(0.0_f32, c1, c0);
        let upper = largest(0.0_f32, c1, -c0);
        assert!((1.0..1.5).contains(&lower));
        assert!((2.0..2.5).contains(&upper));
    }

    /// Given Z^3+8, when Cardano takes the one-real-root branch, then the root is -2.
    #[test]
    fn largest_avoids_cardano_cancellation() {
        assert_eq!(largest(0.0_f64, 0.0, 8.0).to_bits(), (-2.0_f64).to_bits());
    }
}
