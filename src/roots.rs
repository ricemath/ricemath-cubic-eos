//! The roots of the cubic in the compressibility factor `Z`, and the choice of the root of a
//! phase.
//!
//! Status: planned. Row `CUBIC-ROOTS-AND-PHASE-SELECTION` writes this module and its test
//! file `tests/roots.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
