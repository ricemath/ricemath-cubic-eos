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
use crate::uncertain::{
    Field, Lim, Measured, Propagated, Seam, Unavailable, Uncertain, UncertainError, assemble,
    prepare,
};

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
///
/// # References
///
/// Method: `docs/methods/roots.md#z_roots`.
/// - This crate derives the method; see the method page.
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
///
/// # References
///
/// Method: `docs/methods/roots.md#z_phase`.
/// - This crate derives the method; see the method page.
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

// ---- Uncertain forms (`_u`, `_propagate`) ----------------------------------------------
//
// The slope of a root is the implicit derivative of the cubic, `dZ = -(f_A dA + f_B dB)/f_Z`.
// A seam is a change of the identity of the chosen root (its index or the root count) within
// 2 standard deviations; it is found by sampling and bisection with the plain function in `f64`.

/// The roots with their standard deviations: one [`Field`] for each of the three slots.
///
/// An unused slot (index `count` or more) is unavailable with the reason `no such root`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct RootsU<T> {
    /// Number of roots greater than `B`, from 1 to 3.
    pub count: usize,
    /// The roots in ascending order.
    pub z: [Field<T>; 3],
}

/// [`RootsU`] with the gradient `[dZ/dA, dZ/dB]` of each slot (zeros for an unavailable slot).
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct RootsPropagated<T> {
    /// Number of roots greater than `B`, from 1 to 3.
    pub count: usize,
    /// The roots in ascending order.
    pub z: [Field<T>; 3],
    /// The partial derivatives of each slot with respect to `[a, b]`.
    pub gradient: [[T; 2]; 3],
}

const NAMES_AB: [&str; 2] = ["a", "b"];

fn lims_ab() -> [Lim; 2] {
    [
        Lim {
            name: "a",
            lo: 0.0,
            lo_open: false,
            hi: f64::INFINITY,
        },
        Lim::positive("b"),
    ]
}

/// The implicit slopes `[dZ/dA, dZ/dB]` of the root `z`; none at a double root.
pub(crate) fn root_grad(family: Family, a: f64, b: f64, z: f64) -> Option<[f64; 2]> {
    let (d1, d2) = family.deltas::<f64>();
    let (u, w) = (d1 + d2, d1 * d2);
    let c2 = (u - 1.0) * b - 1.0;
    let c1 = (a + w * b * b) - u * b * (b + 1.0);
    let fz = (3.0 * z + 2.0 * c2) * z + c1;
    let scale = 3.0 * z * z + 2.0 * c2.abs() * z.abs() + c1.abs();
    if !fz.is_finite() || fz.abs() <= 1e-12 * scale {
        return None;
    }
    let fa = z - b;
    let fb = (u - 1.0) * z * z + (2.0 * w * b - u * (2.0 * b + 1.0)) * z
        - (a + w * (3.0 * b * b + 2.0 * b));
    let g = [-fa / fz, -fb / fz];
    (g[0].is_finite() && g[1].is_finite()).then_some(g)
}

/// Identity, value and slopes of one output at `(a, b)`; `None` when the plain call fails.
type Eval<'a> = &'a dyn Fn(f64, f64) -> Option<(u32, f64, Option<[f64; 2]>)>;

/// Looks for a change of identity within 2 standard deviations of `(a, b)`; gives the seam
/// with the largest step of the output value.
fn find_seam(x: [f64; 2], u: [f64; 2], eval: Eval<'_>) -> Option<Seam<2>> {
    let (nom_id, _, nom_grad) = eval(x[0], x[1])?;
    let mut best: Option<Seam<2>> = None;
    for da in [-2_i32, 0, 2] {
        for db in [-2_i32, 0, 2] {
            let skip = (da == 0 && db == 0) || (da != 0 && u[0] == 0.0) || (db != 0 && u[1] == 0.0);
            let end = [x[0] + f64::from(da) * u[0], x[1] + f64::from(db) * u[1]];
            if skip || end[0] < 0.0 || end[1] <= 0.0 {
                continue;
            }
            let at = |t: f64| [x[0] + t * (end[0] - x[0]), x[1] + t * (end[1] - x[1])];
            let same = |t: f64| {
                let p = at(t);
                eval(p[0], p[1]).map(|e| e.0)
            };
            if same(1.0) == Some(nom_id) {
                continue;
            }
            let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
            for _ in 0..60 {
                let mid = lo.midpoint(hi);
                if same(mid) == Some(nom_id) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let (pl, ph) = (at(lo), at(hi));
            let v_lo = eval(pl[0], pl[1]).map_or(f64::NAN, |e| e.1);
            let other = eval(ph[0], ph[1]);
            let v_hi = other.map_or(f64::NAN, |e| e.1);
            let step = (v_hi - v_lo).abs();
            let g_other = other.and_then(|e| e.2);
            let (grads, step) = match (nom_grad, g_other) {
                (Some(g0), Some(g1)) => ([g0, g1], step),
                _ => ([[0.0; 2]; 2], f64::NAN),
            };
            let better = best
                .as_ref()
                .is_none_or(|b| step.is_nan() || (!b.step.is_nan() && step > b.step));
            if better {
                best = Some(Seam {
                    input: if da == 0 { "b" } else { "a" },
                    grads,
                    step,
                });
            }
        }
    }
    best
}

fn to_field<T: Float>(r: Result<Propagated<T, 2>, UncertainError>) -> (Field<T>, [T; 2]) {
    match r {
        Ok(p) => (Ok(p.output), p.gradient),
        Err(UncertainError::Unavailable(un)) => (Err(un), [T::ZERO; 2]),
        Err(_) => (
            Err(Unavailable {
                reason: "std_dev or gradient is not finite",
            }),
            [T::ZERO; 2],
        ),
    }
}

const NO_SLOPE: Unavailable = Unavailable {
    reason: "the derivative at a double root is not finite or has no single value",
};

fn roots_core<T: Float>(
    family: Family,
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<RootsPropagated<T>, UncertainError> {
    let inp = prepare(NAMES_AB, &x, &std_dev, corr)?;
    let roots = z_roots(family, x[0], x[1])?;
    let exact = inp.u.iter().all(|u| *u == 0.0);
    let mut out = RootsPropagated {
        count: roots.count,
        z: [Err(Unavailable {
            reason: "no such root",
        }); 3],
        gradient: [[T::ZERO; 2]; 3],
    };
    for (i, (slot, grad)) in out.z.iter_mut().zip(out.gradient.iter_mut()).enumerate() {
        if i >= roots.count {
            continue;
        }
        let v = roots.z.get(i).copied().unwrap_or(T::ZERO);
        let eval = |a: f64, b: f64| {
            let r = z_roots::<f64>(family, a, b).ok()?;
            let id = u32::try_from(r.count).ok()?;
            let zi = r.z.get(i).copied().filter(|_| i < r.count);
            Some((
                id,
                zi.unwrap_or(f64::NAN),
                zi.and_then(|z| root_grad(family, a, b, z)),
            ))
        };
        let Some((_, _, Some(g))) = eval(inp.x[0], inp.x[1]) else {
            *slot = if exact && !strict {
                Ok(Uncertain {
                    value: v,
                    std_dev: T::ZERO,
                    warning: None,
                })
            } else {
                Err(NO_SLOPE)
            };
            continue;
        };
        let seam = find_seam(inp.x, inp.u, &eval);
        let (f, gr) = to_field(assemble(v, &inp, g, lims_ab(), seam));
        *slot = f;
        *grad = gr;
    }
    Ok(out)
}

/// `z_roots` with standard deviations of `a` and `b`; the gradient of each slot is `[dZ/da, dZ/db]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass the values `[a, b]`, their standard deviations and an optional correlation matrix.
/// A slot is unavailable at a double root, where the slope is not finite, and where the root
/// count changes within 2 standard deviations by more than 1 percent of its `std_dev`.
///
/// Valid range: `a` finite and at least 0, `b` finite and positive.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, roots::z_roots_propagate};
/// let r = z_roots_propagate(Family::Pr, [0.0_f64, 0.125], [0.0, 0.001], None).unwrap();
/// assert!(r.z[0].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// The plain function [`z_roots`] and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `z_roots`; no separate source.
pub fn z_roots_propagate<T: Float>(
    family: Family,
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<RootsPropagated<T>, UncertainError> {
    roots_core(family, x, std_dev, corr, true)
}

/// `z_roots` for a measured `a` and a measured `b`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function. When all inputs are exact the
/// result is the plain value with `std_dev` 0, also at a double root.
///
/// Valid range: as [`z_roots_propagate`].
///
/// # Errors
///
/// As [`z_roots_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, roots::z_roots_u, uncertain::Measured};
/// let b = Measured::new(0.125_f64, 0.001).unwrap();
/// let r = z_roots_u(Family::Pr, Measured::exact(0.0), b).unwrap();
/// assert_eq!(r.count, 1);
/// ```
///
/// # See also
///
/// The plain function [`z_roots`] and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `z_roots`; no separate source.
pub fn z_roots_u<T: Float>(
    family: Family,
    a: Measured<T>,
    b: Measured<T>,
) -> Result<RootsU<T>, UncertainError> {
    let r = roots_core(
        family,
        [a.value(), b.value()],
        [a.std_dev(), b.std_dev()],
        None,
        false,
    )?;
    Ok(RootsU {
        count: r.count,
        z: r.z,
    })
}

fn phase_core<T: Float>(
    family: Family,
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    phase: Phase,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let inp = prepare(NAMES_AB, &x, &std_dev, corr)?;
    let v = z_phase(family, x[0], x[1], phase)?;
    let eval = |a: f64, b: f64| {
        let r = z_roots::<f64>(family, a, b).ok()?;
        let z = z_phase::<f64>(family, a, b, phase).ok()?;
        let idx =
            r.z.iter()
                .take(r.count)
                .position(|c| c.to_bits() == z.to_bits())?;
        let id = u32::try_from(idx * 4 + r.count).ok()?;
        Some((id, z, root_grad(family, a, b, z)))
    };
    let exact = inp.u.iter().all(|u| *u == 0.0);
    let Some((_, _, Some(g))) = eval(inp.x[0], inp.x[1]) else {
        if exact && !strict {
            return Ok(Propagated {
                output: Uncertain {
                    value: v,
                    std_dev: T::ZERO,
                    warning: None,
                },
                gradient: [T::ZERO; 2],
            });
        }
        return Err(UncertainError::Unavailable(NO_SLOPE));
    };
    let seam = find_seam(inp.x, inp.u, &eval);
    assemble(v, &inp, g, lims_ab(), seam)
}

/// `z_phase` with standard deviations; the inputs and the gradient are `[a, b]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// A change of the selected root within 2 standard deviations (the root count, or the
/// stable root switch) gives a corner with the `near_limit` warning when the step is at most
/// 1 percent of the `std_dev`, else the error [`UncertainError::Unavailable`].
///
/// Valid range: `a` finite and at least 0, `b` finite and positive. Units: dimensionless.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`], and [`UncertainError::Unavailable`] at a jump or a double root.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Phase, roots::z_phase_propagate};
/// let x = [0.0_f64, 0.125];
/// let p = z_phase_propagate(Family::Pr, x, [0.0, 0.001], None, Phase::Stable).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// The plain function [`z_phase`] and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `z_phase`; no separate source.
pub fn z_phase_propagate<T: Float>(
    family: Family,
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    phase: Phase,
) -> Result<Propagated<T, 2>, UncertainError> {
    phase_core(family, x, std_dev, corr, phase, true)
}

/// `z_phase` for a measured `a` and a measured `b`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function; `phase` stays plain.
///
/// Valid range: as [`z_phase_propagate`].
///
/// # Errors
///
/// As [`z_phase_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Phase, roots::z_phase_u, uncertain::Measured};
/// let (a, b) = (Measured::exact(0.0_f64), Measured::exact(0.125));
/// let z = z_phase_u(Family::Pr, a, b, Phase::Stable).unwrap();
/// assert_eq!(z.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function [`z_phase`] and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `z_phase`; no separate source.
pub fn z_phase_u<T: Float>(
    family: Family,
    a: Measured<T>,
    b: Measured<T>,
    phase: Phase,
) -> Result<Uncertain<T>, UncertainError> {
    phase_core(
        family,
        [a.value(), b.value()],
        [a.std_dev(), b.std_dev()],
        None,
        phase,
        false,
    )
    .map(|p| p.output)
}

#[rustfmt::skip]
#[path = "generated/roots.rs"]
mod forms;
pub use forms::*;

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
