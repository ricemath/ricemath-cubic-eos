//! Redlich-Kwong (1949), Twu and Mathias-Copeman alpha functions, and the pressure,
//! compressibility factor and fugacity coefficient of a pure fluid and of a mixture that use them.
//!
//! Status: implemented. Spec: `spec/alpha.yaml`. The caller gives the alpha form and its
//! parameters; the crate has no parameter table. The [`Family`] gives only `Omega_a`, `Omega_b`
//! and `(d1, d2)`; its own alpha is not used, so the existing `Family` results do not change.
//!
//! The cubic is `P = R T / (v - b) - a(T) / ((v + d1 b)(v + d2 b))` with
//! `a(T) = Omega_a (R Tc)^2 / Pc alpha(T / Tc)` and `b = Omega_b R Tc / Pc`.
//!
//! # Derivations (`u = T / Tc`; derivatives with respect to `T` divide by `Tc` once or twice)
//!
//! * **Redlich-Kwong 1949**: `alpha = u^(-1/2)`, so `a(T) = a(Tc) / sqrt(u)`. Then
//!   `d alpha / du = -u^(-3/2) / 2` and `d2 alpha / du2 = 3 u^(-5/2) / 4`. The constants are the
//!   critical-point constants of `Family::Srk` (`d1 = 1`, `d2 = 0`), so use that family.
//! * **Twu**: `alpha = u^(N (M - 1)) exp(L (1 - u^(N M)))`. With `g = d ln alpha / du =
//!   (N (M - 1) - L N M u^(N M)) / u` and `g' = (-N (M - 1) - L N M (N M - 1) u^(N M)) / u^2`:
//!   `alpha' = alpha g` and `alpha'' = alpha (g^2 + g')`. `alpha(1) = 1` for any `L, M, N`.
//! * **Mathias-Copeman**: with `w = 1 - sqrt(u)`, `alpha = f^2`,
//!   `f = 1 + c1 w + c2 w^2 + c3 w^3` for `u < 1` and `f = 1 + c1 w` for `u >= 1`. With
//!   `s = sqrt(u)` and `q = c1 + 2 c2 w + 3 c3 w^2`: `f' = -q / (2 s)`,
//!   `f'' = (2 c2 + 6 c3 w) / (4 u) + q / (4 s u)`, `alpha' = 2 f f'`,
//!   `alpha'' = 2 f'^2 + 2 f f''`. With `c2 = c3 = 0` this is the Soave form with `m = c1`.
//!   The first derivative is continuous at `u = 1`; the second can jump when `c2` is not 0.
//!
//! No constant of a form is fitted here: `L, M, N` and `c1, c2, c3` come from the caller.
//! Powers use `exp(e ln u)`. Mixing: van der Waals one-fluid rules,
//! `a = sum_ij x_i x_j (1 - kij) sqrt(a_i a_j)`, `b = sum_i x_i b_i`.
//!
//! Units: SI. `T`, `Tc` in K, `P`, `Pc` in Pa, `v` and `b` in m^3/mol, `a` in Pa m^6/mol^2,
//! `da/dT` in Pa m^6/(mol^2 K), `d2a/dT2` in Pa m^6/(mol^2 K^2); `alpha` is dimensionless.
//!
//! Citations: Redlich-Kwong 1949, Twu and Mathias-Copeman alpha forms: `read: none`,
//! `locator: missing` (see `spec/alpha.yaml`).

use crate::dual::D;
use crate::eos::{Component, Family, LIM_OMEGA, Phase, Reduced, gas, omega_a, omega_b};
use crate::error::{Error, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::mixing::Mixture;
use crate::roots::z_phase;
use crate::uncertain::{
    Field, Inputs, Lim, Measured, Propagated, Seam, Unavailable, Uncertain, UncertainError,
    assemble, prepare,
};

/// Caller work length per component for the mixture functions of this module.
pub const ALPHA_WORK: usize = 2;

/// The temperature function `alpha` and the parameters it needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AlphaForm<T> {
    /// Redlich-Kwong 1949: `alpha = (T / Tc)^(-1/2)`.
    Rk1949,
    /// Twu: `alpha = u^(N (M - 1)) exp(L (1 - u^(N M)))`, `u = T / Tc`.
    Twu {
        /// `L`.
        l: T,
        /// `M`.
        m: T,
        /// `N`.
        n: T,
    },
    /// Mathias-Copeman: `(1 + c1 w + c2 w^2 + c3 w^3)^2`, `w = 1 - sqrt(T / Tc)` (`c2`, `c3`
    /// are used for `T < Tc` only).
    MathiasCopeman {
        /// `c1`.
        c1: T,
        /// `c2`.
        c2: T,
        /// `c3`.
        c3: T,
    },
}

/// A value and its first and second derivatives with respect to `T`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlphaDerivs<T> {
    /// The value.
    pub value: T,
    /// The first derivative with respect to `T`.
    pub d1: T,
    /// The second derivative with respect to `T`.
    pub d2: T,
}

/// Temperature, pressure and phase of a mixture fugacity call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conditions<T> {
    /// Temperature in K.
    pub t: T,
    /// Pressure in Pa.
    pub p: T,
    /// The phase whose root of `Z` is used.
    pub phase: Phase,
}

fn pow<T: Float>(u: T, e: T) -> T {
    (e * u.ln()).exp()
}

/// `alpha(T / Tc)` and its first and second derivatives with respect to `T`.
///
/// # Usage
///
/// Plain call: `alpha_derivs(AlphaForm::Rk1949, tc, t)`. Options: the Twu and Mathias-Copeman
/// forms carry the caller parameters. `tc` and `t` in K, finite and `> 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `tc`, `t`, or a parameter (`l`, `m`, `n`, `c1`, `c2`, `c3`) that
/// is not finite; `t` also when the Mathias-Copeman base `f` is not `> 0`. [`Error::NoValue`] on
/// overflow.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{AlphaForm, alpha_derivs};
/// let d = alpha_derivs(AlphaForm::Rk1949, 190.0_f64, 190.0).unwrap();
/// assert_eq!(d.value, 1.0);
/// assert!((d.d1 + 0.5 / 190.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`AlphaForm`], [`pure_a_derivs`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#alpha_derivs`.
/// - Redlich, O. (1949), On the Thermodynamics of Solutions. V. An Equation of State. Fugacities of Gaseous Solutions.; formula; locator: missing; not read; the citation is as recalled.
/// - Mathias, P. M. (1983), Extension of the Peng-Robinson equation of state to complex mixtures: Evaluation of the various forms of the local composition concept; formula; locator: missing; not read; the citation is as recalled.
pub fn alpha_derivs<T: Float>(form: AlphaForm<T>, tc: T, t: T) -> Result<AlphaDerivs<T>, Error> {
    check_positive("tc", tc)?;
    check_positive("t", t)?;
    let u = t / tc;
    let half = T::from_f64(0.5);
    let (v, d1, d2) = match form {
        AlphaForm::Rk1949 => {
            let r = T::ONE / u.sqrt();
            (r, -half * r / u, T::from_f64(0.75) * r / (u * u))
        }
        AlphaForm::Twu { l, m, n } => {
            for (name, p) in [("l", l), ("m", m), ("n", n)] {
                check_param(name, p)?;
            }
            let e1 = n * (m - T::ONE);
            let e2 = n * m;
            let pe = pow(u, e2);
            let al = pow(u, e1) * (l * (T::ONE - pe)).exp();
            let g = (e1 - l * e2 * pe) / u;
            let gp = (-e1 - l * e2 * (e2 - T::ONE) * pe) / (u * u);
            (al, al * g, al * (g * g + gp))
        }
        AlphaForm::MathiasCopeman { c1, c2, c3 } => {
            for (name, p) in [("c1", c1), ("c2", c2), ("c3", c3)] {
                check_param(name, p)?;
            }
            let (c2, c3) = if u < T::ONE {
                (c2, c3)
            } else {
                (T::ZERO, T::ZERO)
            };
            let s = u.sqrt();
            let w = T::ONE - s;
            let f = T::ONE + w * (c1 + w * (c2 + w * c3));
            if f <= T::ZERO || !f.is_finite() {
                return Err(Error::InvalidInput {
                    name: "t",
                    reason: "the Mathias-Copeman base must be > 0",
                });
            }
            let q = c1 + w * (T::TWO * c2 + w * T::from_f64(3.0) * c3);
            let fp = -q / (T::TWO * s);
            let fpp = (T::TWO * c2 + T::from_f64(6.0) * c3 * w) / (T::from_f64(4.0) * u)
                + q / (T::from_f64(4.0) * s * u);
            (f * f, T::TWO * f * fp, T::TWO * (fp * fp + f * fpp))
        }
    };
    Ok(AlphaDerivs {
        value: value(v)?,
        d1: value(d1 / tc)?,
        d2: value(d2 / (tc * tc))?,
    })
}

fn check_param<T: Float>(name: &'static str, p: T) -> Result<(), Error> {
    if p.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// `a(T)`, `da/dT` and `d2a/dT2` of a pure component with the given alpha form.
///
/// # Usage
///
/// Plain call: `pure_a_derivs(Family::Srk, AlphaForm::Rk1949, &comp, t)`. `t` in K, `> 0`.
/// Results in Pa m^6/mol^2 and its `T` derivatives.
///
/// # Errors
///
/// The errors of [`alpha_derivs`], and `tc`, `pc`, `omega` of the component.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{AlphaForm, pure_a_derivs};
/// use ricemath_cubic_eos::{Component, Family, pure_a};
/// let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
/// let d = pure_a_derivs(Family::Srk, AlphaForm::Rk1949, &c, c.tc).unwrap();
/// let a = pure_a(Family::Srk, &c, c.tc).unwrap();
/// assert!((d.value - a).abs() <= 1e-12 * a);
/// ```
///
/// # See also
///
/// [`alpha_derivs`], [`pressure_alpha`], [`z_alpha`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#pure_a_derivs`.
/// - This crate derives the method; see the method page.
pub fn pure_a_derivs<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    comp: &Component<T>,
    t: T,
) -> Result<AlphaDerivs<T>, Error> {
    crate::eos::check_component(comp)?;
    let al = alpha_derivs(form, comp.tc, t)?;
    let rtc = gas::<T>() * comp.tc;
    let ac = omega_a::<T>(family) * rtc * rtc / comp.pc;
    Ok(AlphaDerivs {
        value: value(ac * al.value)?,
        d1: value(ac * al.d1)?,
        d2: value(ac * al.d2)?,
    })
}

fn pure_b_of<T: Float>(family: Family, comp: &Component<T>) -> T {
    omega_b::<T>(family) * gas::<T>() * comp.tc / comp.pc
}

fn pressure_from<T: Float>(family: Family, a: T, b: T, t: T, v: T) -> Result<T, Error> {
    check_positive("v", v)?;
    if v <= b {
        return Err(Error::InvalidInput {
            name: "v",
            reason: "must be greater than b",
        });
    }
    let (d1, d2) = family.deltas::<T>();
    value(gas::<T>() * t / (v - b) - a / ((v + d1 * b) * (v + d2 * b)))
}

/// Pressure of a pure fluid in Pa from `T` in K and molar volume `v` in m^3/mol.
///
/// # Usage
///
/// Plain call: `pressure_alpha(Family::Srk, AlphaForm::Rk1949, &comp, t, v)`.
/// The component requires finite positive `tc` in K and `pc` in Pa and finite `omega` in [-1, 3].
/// Temperature must be finite and positive; volume must be finite and greater than `b`.
/// Choose Twu or Mathias-Copeman by supplying the corresponding parameterized form.
///
/// # Errors
///
/// [`alpha_derivs`] errors, and `v` not finite, not `> 0`, or not `> b`.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{AlphaForm, pressure_alpha};
/// use ricemath_cubic_eos::{Component, Family};
/// let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
/// let p = pressure_alpha(Family::Srk, AlphaForm::Rk1949, &c, 250.0, 1e-3).unwrap();
/// assert!(p > 0.0);
/// ```
///
/// # See also
///
/// [`pure_a_derivs`], [`mixture_pressure_alpha`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#pressure_alpha`.
/// - This crate defines the method; see the method page.
pub fn pressure_alpha<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    comp: &Component<T>,
    t: T,
    v: T,
) -> Result<T, Error> {
    let a = pure_a_derivs(family, form, comp, t)?.value;
    pressure_from(family, a, pure_b_of(family, comp), t, v)
}

fn reduced_pure<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    comp: &Component<T>,
    t: T,
    p: T,
) -> Result<Reduced<T>, Error> {
    check_positive("p", p)?;
    let a = pure_a_derivs(family, form, comp, t)?.value;
    let rt = gas::<T>() * t;
    Ok(Reduced {
        a: a * p / (rt * rt),
        b: pure_b_of(family, comp) * p / rt,
    })
}

/// Compressibility factor `Z` of a pure fluid at `T` in K and `P` in Pa for the chosen phase.
///
/// # Usage
///
/// Plain call: `z_alpha(Family::Srk, AlphaForm::Rk1949, &comp, t, p, Phase::Vapor)`.
/// Component limits are those of [`pure_a_derivs`]; `t` in K and `p` in Pa must be finite
/// and positive. The dimensionless result uses the chosen liquid, vapor or stable root.
///
/// # Errors
///
/// [`alpha_derivs`] errors, `p` not `> 0`, and the errors of [`crate::z_phase`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{AlphaForm, z_alpha};
/// use ricemath_cubic_eos::{Component, Family, Phase};
/// let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
/// let z = z_alpha(Family::Srk, AlphaForm::Rk1949, &c, 300.0, 1e5, Phase::Vapor).unwrap();
/// assert!(z > 0.9 && z < 1.0);
/// ```
///
/// # See also
///
/// [`pressure_alpha`], [`ln_phi_alpha`], [`mixture_z_alpha`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#z_alpha`.
/// - This crate derives the method; see the method page.
pub fn z_alpha<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    comp: &Component<T>,
    t: T,
    p: T,
    phase: Phase,
) -> Result<T, Error> {
    let r = reduced_pure(family, form, comp, t, p)?;
    z_phase(family, r.a, r.b, phase)
}

fn ln_phi_core<T: Float>(
    family: Family,
    r: &Reduced<T>,
    z: T,
    bi: T,
    two_sxa_over_a: T,
) -> Result<T, Error> {
    let (d1, d2) = family.deltas::<T>();
    let l = r.log_term(family, z);
    let lzb = r.ln_z_minus_b(z);
    let q = r.b / (z - r.b) - (r.a * z) / ((z + d1 * r.b) * (z + d2 * r.b));
    let ab = r.a / r.b;
    value((bi * q - lzb) - ab * (two_sxa_over_a - bi) * l)
}

/// `ln phi` of a pure fluid at `T` in K and `P` in Pa for the chosen phase; also returns `Z`.
///
/// # Usage
///
/// Plain call: `ln_phi_alpha(Family::Srk, AlphaForm::Rk1949, &comp, t, p, Phase::Vapor)`.
/// Inputs have the ranges and units of [`z_alpha`]. Both returned values are dimensionless;
/// the pair is `(ln_phi, z)`. Choose a different form or phase through its argument.
///
/// # Errors
///
/// As [`z_alpha`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{AlphaForm, ln_phi_alpha};
/// use ricemath_cubic_eos::{Component, Family, Phase};
/// let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
/// let (lp, z) = ln_phi_alpha(Family::Srk, AlphaForm::Rk1949, &c, 300.0, 1e5, Phase::Vapor).unwrap();
/// assert!(lp < 0.0 && lp > -0.1 && z < 1.0);
/// ```
///
/// # See also
///
/// [`z_alpha`], [`mixture_ln_phi_alpha`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#ln_phi_alpha`.
/// - This crate derives the method; see the method page.
pub fn ln_phi_alpha<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    comp: &Component<T>,
    t: T,
    p: T,
    phase: Phase,
) -> Result<(T, T), Error> {
    let r = reduced_pure(family, form, comp, t, p)?;
    let z = z_phase(family, r.a, r.b, phase)?;
    Ok((ln_phi_core(family, &r, z, T::ONE, T::TWO)?, z))
}

/// Fills `work[..n]` with `a_i` and `work[n..2n]` with `sum_j xn_j (1 - kij) sqrt(a_i a_j)`;
/// returns `(a, b)` of the mixture with `xn = x / sum(x)`.
fn mixture_terms<T: Float>(
    mix: &Mixture<'_, T>,
    forms: &[AlphaForm<T>],
    x: &[T],
    t: T,
    work: &mut [T],
) -> Result<(T, T), Error> {
    let n = mix.count();
    let sum = check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_min_len("forms", forms.len(), n)?;
    check_min_len("work", work.len(), ALPHA_WORK * n)?;
    let family = mix.family();
    let (ai, sxa) = work.split_at_mut(n);
    for ((dest, comp), form) in ai.iter_mut().zip(mix.components()).zip(forms) {
        *dest = pure_a_derivs(family, *form, comp, t)?.value;
    }
    let mut a = T::ZERO;
    let mut b = T::ZERO;
    for (i, ((s, &xi), (&a_i, comp))) in sxa
        .iter_mut()
        .zip(x)
        .zip(ai.iter().zip(mix.components()))
        .enumerate()
    {
        let mut acc = T::ZERO;
        for (j, (&xj, &a_j)) in x.iter().zip(ai.iter()).enumerate() {
            acc = acc + (xj / sum) * (T::ONE - mix.kij(i, j)) * (a_i * a_j).sqrt();
        }
        *s = acc;
        a = a + (xi / sum) * acc;
        b = b + (xi / sum) * pure_b_of(family, comp);
    }
    Ok((value(a)?, b))
}

/// Pressure in Pa of a mixture at `T` in K and molar volume `v` in m^3/mol.
/// `forms` holds one alpha form per component; `work` has at least `ALPHA_WORK * n` entries.
///
/// # Usage
///
/// Plain call: `mixture_pressure_alpha(&mix, &forms, &x, t, v, &mut work)`.
/// `x` has exactly `n` finite nonnegative entries with finite positive sum; amounts are normalized.
/// Each form has finite caller parameters and a positive Mathias-Copeman root factor.
/// `t` in K must be finite and positive; `v` in m^3/mol must be finite and greater than mixture `b`.
///
/// # Errors
///
/// `x`, `t`, `forms`, `work`, the component errors, and `v` not `> b`.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm, mixture_pressure_alpha};
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// let comps = [
///     Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
///     Component { tc: 425.1, pc: 3.8e6, omega: 0.2 },
/// ];
/// let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
/// let forms = [AlphaForm::Rk1949; 2];
/// let mut work = [0.0; 2 * ALPHA_WORK];
/// let p = mixture_pressure_alpha(&mix, &forms, &[0.4, 0.6], 300.0, 1e-3, &mut work).unwrap();
/// assert!(p > 0.0);
/// ```
///
/// # See also
///
/// [`pressure_alpha`], [`mixture_z_alpha`], [`ALPHA_WORK`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#mixture_pressure_alpha`.
/// - This crate derives the method; see the method page.
pub fn mixture_pressure_alpha<T: Float>(
    mix: &Mixture<'_, T>,
    forms: &[AlphaForm<T>],
    x: &[T],
    t: T,
    v: T,
    work: &mut [T],
) -> Result<T, Error> {
    let (a, b) = mixture_terms(mix, forms, x, t, work)?;
    pressure_from(mix.family(), a, b, t, v)
}

fn mixture_reduced<T: Float>(
    mix: &Mixture<'_, T>,
    forms: &[AlphaForm<T>],
    x: &[T],
    cond: &Conditions<T>,
    work: &mut [T],
) -> Result<(Reduced<T>, T), Error> {
    check_positive("p", cond.p)?;
    let (a, b) = mixture_terms(mix, forms, x, cond.t, work)?;
    let rt = gas::<T>() * cond.t;
    Ok((
        Reduced {
            a: a * cond.p / (rt * rt),
            b: b * cond.p / rt,
        },
        a,
    ))
}

/// Compressibility factor of a mixture at the given conditions.
///
/// # Usage
///
/// Plain call: `mixture_z_alpha(&mix, &forms, &x, &cond, &mut work)`.
/// Amounts, forms and scratch follow [`mixture_pressure_alpha`]. `cond.t` in K and
/// `cond.p` in Pa must be finite and positive; `cond.phase` selects the root. The result
/// is dimensionless. Use at least `ALPHA_WORK * n` scratch entries.
///
/// # Errors
///
/// As [`mixture_pressure_alpha`], `p` not `> 0`, and the errors of [`crate::z_phase`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm, Conditions, mixture_z_alpha};
/// use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
/// let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
/// let mut work = [0.0; ALPHA_WORK];
/// let cond = Conditions { t: 300.0, p: 1e5, phase: Phase::Vapor };
/// let z = mixture_z_alpha(&mix, &[AlphaForm::Rk1949], &[1.0], &cond, &mut work).unwrap();
/// assert!(z > 0.9 && z < 1.0);
/// ```
///
/// # See also
///
/// [`z_alpha`], [`mixture_ln_phi_alpha`], [`Conditions`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#mixture_z_alpha`.
/// - This crate derives the method; see the method page.
pub fn mixture_z_alpha<T: Float>(
    mix: &Mixture<'_, T>,
    forms: &[AlphaForm<T>],
    x: &[T],
    cond: &Conditions<T>,
    work: &mut [T],
) -> Result<T, Error> {
    let (r, _) = mixture_reduced(mix, forms, x, cond, work)?;
    z_phase(mix.family(), r.a, r.b, cond.phase)
}

/// `ln phi_i` of each component of a mixture; `out` has at least `n` entries; returns `Z`.
///
/// # Usage
///
/// Plain call: `mixture_ln_phi_alpha(&mix, &forms, &x, &cond, &mut work, &mut out)`.
/// Inputs follow [`mixture_z_alpha`]; temperature is in K, pressure in Pa and both
/// must be finite and positive. Returns dimensionless `Z` and writes dimensionless
/// `ln phi_i` into `out`. Scratch needs at least `ALPHA_WORK * n` entries.
///
/// # Errors
///
/// As [`mixture_z_alpha`], and `out` shorter than `n`.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm, Conditions, mixture_ln_phi_alpha};
/// use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
/// let comps = [
///     Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
///     Component { tc: 425.1, pc: 3.8e6, omega: 0.2 },
/// ];
/// let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
/// let forms = [AlphaForm::Rk1949; 2];
/// let (mut work, mut out) = ([0.0; 2 * ALPHA_WORK], [0.0; 2]);
/// let cond = Conditions { t: 300.0, p: 1e5, phase: Phase::Vapor };
/// let z = mixture_ln_phi_alpha(&mix, &forms, &[0.4, 0.6], &cond, &mut work, &mut out).unwrap();
/// assert!(z > 0.0 && out.iter().all(|lp| lp.is_finite()));
/// ```
///
/// # See also
///
/// [`ln_phi_alpha`], [`mixture_z_alpha`], [`ALPHA_WORK`].
///
/// Further reading: [Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).
///
/// # References
///
/// Method: `docs/methods/alpha.md#mixture_ln_phi_alpha`.
/// - This crate derives the method; see the method page.
pub fn mixture_ln_phi_alpha<T: Float>(
    mix: &Mixture<'_, T>,
    forms: &[AlphaForm<T>],
    x: &[T],
    cond: &Conditions<T>,
    work: &mut [T],
    out: &mut [T],
) -> Result<T, Error> {
    let n = mix.count();
    check_min_len("out", out.len(), n)?;
    let (r, a) = mixture_reduced(mix, forms, x, cond, work)?;
    let family = mix.family();
    let z = z_phase(family, r.a, r.b, cond.phase)?;
    let b = r.b * gas::<T>() * cond.t / cond.p;
    let (_, sxa) = work.split_at(n);
    for ((dest, comp), &s) in out.iter_mut().zip(mix.components()).zip(sxa) {
        let bi = pure_b_of(family, comp) / b;
        *dest = ln_phi_core(family, &r, z, bi, (T::TWO * s) / a)?;
    }
    Ok(z)
}

// ---- Uncertain forms (`_u`, `_propagate`) ----------------------------------------------
//
// Derivatives are exact (forward mode, `crate::dual`) and computed in `f64`. The only seam
// is the Mathias-Copeman switch at `T = Tc`: `alpha` is continuous there, its first and
// second derivatives in `T` can step. A root `Z` uses the implicit derivative of the cubic.

type D5 = D<5>;
type Prop<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

/// The form with `f64` coefficients.
fn form64<T: Float>(form: AlphaForm<T>) -> AlphaForm<f64> {
    match form {
        AlphaForm::Rk1949 => AlphaForm::Rk1949,
        AlphaForm::Twu { l, m, n } => AlphaForm::Twu {
            l: l.to_f64(),
            m: m.to_f64(),
            n: n.to_f64(),
        },
        AlphaForm::MathiasCopeman { c1, c2, c3 } => AlphaForm::MathiasCopeman {
            c1: c1.to_f64(),
            c2: c2.to_f64(),
            c3: c3.to_f64(),
        },
    }
}

/// `alpha`, `d alpha / dT` and `d2 alpha / dT2` with derivatives; `hi` forces the side of the
/// Mathias-Copeman switch (`None`: the side of the nominal point). `u >= 1` drops `c2`, `c3`.
fn alpha_d<const N: usize>(form: AlphaForm<f64>, tc: D<N>, t: D<N>, hi: Option<bool>) -> [D<N>; 3] {
    let c = D::<N>::c;
    let u = t / tc;
    let (v, d1, d2) = match form {
        AlphaForm::Rk1949 => {
            let r = c(1.0) / u.sqrt();
            (r, c(-0.5) * r / u, c(0.75) * r / (u * u))
        }
        AlphaForm::Twu { l, m, n } => {
            let (e1, e2) = (n * (m - 1.0), n * m);
            let pe = u.pow(c(e2));
            let al = u.pow(c(e1)) * (c(l) * (c(1.0) - pe)).exp();
            let g = (c(e1) - c(l * e2) * pe) / u;
            let gp = (c(-e1) - c(l * e2 * (e2 - 1.0)) * pe) / (u * u);
            (al, al * g, al * (g * g + gp))
        }
        AlphaForm::MathiasCopeman { c1, c2, c3 } => {
            let drop = hi.unwrap_or(u.v >= 1.0);
            let (c2, c3) = if drop { (0.0, 0.0) } else { (c2, c3) };
            let s = u.sqrt();
            let w = c(1.0) - s;
            let f = c(1.0) + w * (c(c1) + w * (c(c2) + w * c(c3)));
            let q = c(c1) + w * (c(2.0 * c2) + w * c(3.0 * c3));
            let fp = -q / (c(2.0) * s);
            let fpp = (c(2.0 * c2) + c(6.0 * c3) * w) / (c(4.0) * u) + q / (c(4.0) * s * u);
            (f * f, c(2.0) * f * fp, c(2.0) * (fp * fp + f * fpp))
        }
    };
    [v, d1 / tc, d2 / (tc * tc)]
}

fn is_mc<T>(form: &AlphaForm<T>) -> bool {
    matches!(form, AlphaForm::MathiasCopeman { .. })
}

/// The seam of the Mathias-Copeman switch: the nominal `T` is within 2 standard deviations
/// of `Tc` (the standard deviation of `T - Tc`). Gives, for each output, the gradient of each
/// side and the step across the switch.
fn tc_seam<const N: usize, const K: usize>(
    on: bool,
    inp: &Inputs<N>,
    idx: (usize, usize),
    eval: &dyn Fn([f64; N], Option<bool>) -> [D<N>; K],
) -> [Option<Seam<N>>; K] {
    let (ti, ci) = idx;
    let at = |a: &[f64; N], i: usize| a.get(i).copied().unwrap_or(0.0);
    let (ut, uc) = (at(&inp.u, ti), at(&inp.u, ci));
    let r = inp.r.get(ti).map_or(0.0, |row| at(row, ci));
    let var = ut * ut + uc * uc - 2.0 * r * ut * uc;
    let gap = at(&inp.x, ti) - at(&inp.x, ci);
    let near = on && var > 0.0 && gap.abs() <= 2.0 * libm::sqrt(var);
    let mut x_seam = inp.x;
    if let Some(s) = x_seam.get_mut(ti) {
        *s = at(&inp.x, ci);
    }
    core::array::from_fn(|k| {
        near.then(|| {
            let side =
                |hi: bool, x: [f64; N]| eval(x, Some(hi)).get(k).copied().unwrap_or(D::c(f64::NAN));
            Seam {
                input: "t",
                grads: [side(false, inp.x).d, side(true, inp.x).d],
                step: (side(true, x_seam).v - side(false, x_seam).v).abs(),
            }
        })
    })
}

/// The outputs `value`, `d1` and `d2` of `alpha_derivs` or `pure_a_derivs`, each with its
/// own standard deviation or the reason why it is unavailable.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct AlphaDerivsU<T> {
    /// `alpha` or `a`.
    pub value: Field<T>,
    /// The first derivative with respect to `T`.
    pub d1: Field<T>,
    /// The second derivative with respect to `T`.
    pub d2: Field<T>,
}

/// The outputs of an `_propagate` form with three outputs, each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct AlphaDerivsPropagated<T, const N: usize> {
    /// `alpha` or `a`.
    pub value: Prop<T, N>,
    /// The first derivative with respect to `T`.
    pub d1: Prop<T, N>,
    /// The second derivative with respect to `T`.
    pub d2: Prop<T, N>,
}

/// One output: a jump of the seam makes it unavailable, any other error stays an error.
fn field_of<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> Result<Prop<T, N>, UncertainError> {
    match r {
        Ok(p) => Ok(Ok(p)),
        Err(UncertainError::Unavailable(u)) => Ok(Err(u)),
        Err(e) => Err(e),
    }
}

fn none_left() -> UncertainError {
    UncertainError::Unavailable(Unavailable {
        reason: "no output is available",
    })
}

fn to_u<T: Float, const N: usize>(p: Prop<T, N>) -> Field<T> {
    p.map(|p| p.output)
}

type Eval3<'a, const N: usize> = &'a dyn Fn([f64; N], Option<bool>) -> [D<N>; 3];

/// Three outputs of one formula with a possible seam.
fn three<T: Float, const N: usize>(
    prep: (&Inputs<N>, [Lim; N]),
    plain: AlphaDerivs<T>,
    idx: (usize, usize),
    mc: bool,
    eval: Eval3<'_, N>,
) -> Result<AlphaDerivsPropagated<T, N>, UncertainError> {
    let (inp, lims) = prep;
    let [g0, g1, g2] = eval(inp.x, None).map(|d| d.d);
    let [s0, s1, s2] = tc_seam(mc, inp, idx, eval);
    let value = field_of(assemble(plain.value, inp, g0, lims, s0))?;
    let d1 = field_of(assemble(plain.d1, inp, g1, lims, s1))?;
    let d2 = field_of(assemble(plain.d2, inp, g2, lims, s2))?;
    if value.is_err() && d1.is_err() && d2.is_err() {
        return Err(none_left());
    }
    Ok(AlphaDerivsPropagated { value, d1, d2 })
}

fn to_derivs_u<T: Float, const N: usize>(p: AlphaDerivsPropagated<T, N>) -> AlphaDerivsU<T> {
    AlphaDerivsU {
        value: to_u(p.value),
        d1: to_u(p.d1),
        d2: to_u(p.d2),
    }
}

/// `alpha_derivs` with standard deviations; the inputs and the gradients are `[tc, t]`.
/// `form` stays plain: its coefficients are exact.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`]; [`UncertainError::Unavailable`] when no output is available.
/// An output at a jump of the Mathias-Copeman switch is `Err` in its own field.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::alpha::{AlphaForm, alpha_derivs_propagate};
/// let p = alpha_derivs_propagate(AlphaForm::Rk1949, [190.0_f64, 150.0], [1.0, 1.0], None).unwrap();
/// assert!(p.value.unwrap().gradient[1] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `alpha_derivs` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `alpha_derivs`; no separate source.
pub fn alpha_derivs_propagate<T: Float>(
    form: AlphaForm<T>,
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<AlphaDerivsPropagated<T, 2>, UncertainError> {
    let inp = prepare(["tc", "t"], &x, &std_dev, corr)?;
    let plain = alpha_derivs(form, x[0], x[1])?;
    let f = form64(form);
    let eval = move |x: [f64; 2], hi: Option<bool>| {
        let [tc, t] = D::vars(x);
        alpha_d(f, tc, t, hi)
    };
    let lims = [Lim::positive("tc"), Lim::positive("t")];
    three((&inp, lims), plain, (1, 0), is_mc(&form), &eval)
}

/// `alpha_derivs` for a measured critical temperature and temperature.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`alpha_derivs_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{alpha::{AlphaForm, alpha_derivs_u}, uncertain::Measured};
/// let e = Measured::exact;
/// let a = alpha_derivs_u(AlphaForm::Rk1949, e(190.0_f64), e(150.0)).unwrap();
/// assert_eq!(a.value.unwrap().std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `alpha_derivs` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `alpha_derivs`; no separate source.
pub fn alpha_derivs_u<T: Float>(
    form: AlphaForm<T>,
    tc: Measured<T>,
    t: Measured<T>,
) -> Result<AlphaDerivsU<T>, UncertainError> {
    let x = [tc.value(), t.value()];
    let u = [tc.std_dev(), t.std_dev()];
    alpha_derivs_propagate(form, x, u, None).map(to_derivs_u)
}

const NAMES_P: [&str; 4] = ["tc", "pc", "omega", "t"];

fn lims_p() -> [Lim; 4] {
    [
        Lim::positive("tc"),
        Lim::positive("pc"),
        LIM_OMEGA,
        Lim::positive("t"),
    ]
}

fn comp_of<T: Float>(x: &[T]) -> Component<T> {
    Component {
        tc: x.first().copied().unwrap_or(T::ZERO),
        pc: x.get(1).copied().unwrap_or(T::ZERO),
        omega: x.get(2).copied().unwrap_or(T::ZERO),
    }
}

/// `ac = omega_a (R tc)^2 / pc`.
fn ac_d<const N: usize>(family: Family, tc: D<N>, pc: D<N>) -> D<N> {
    let rtc = D::c(gas::<f64>()) * tc;
    D::c(omega_a::<f64>(family)) * rtc * rtc / pc
}

/// `pure_a_derivs` with standard deviations; the inputs and the gradients are
/// `[tc, pc, omega, t]`. `form` stays plain: its coefficients are exact.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`alpha_derivs_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, alpha::{AlphaForm, pure_a_derivs_propagate}};
/// let x = [190.0_f64, 4.6e6, 0.011, 150.0];
/// let p = pure_a_derivs_propagate(Family::Srk, AlphaForm::Rk1949, x, [1.0, 1e4, 0.0, 1.0], None).unwrap();
/// assert!(p.value.unwrap().gradient[1] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_a_derivs` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `pure_a_derivs`; no separate source.
pub fn pure_a_derivs_propagate<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<AlphaDerivsPropagated<T, 4>, UncertainError> {
    let inp = prepare(NAMES_P, &x, &std_dev, corr)?;
    let plain = pure_a_derivs(family, form, &comp_of(&x), x[3])?;
    let f = form64(form);
    let eval = move |x: [f64; 4], hi: Option<bool>| {
        let [tc, pc, _, t] = D::vars(x);
        let ac = ac_d(family, tc, pc);
        alpha_d(f, tc, t, hi).map(|a| ac * a)
    };
    three((&inp, lims_p()), plain, (3, 0), is_mc(&form), &eval)
}

/// `pure_a_derivs` for a measured critical temperature, critical pressure, acentric factor
/// and temperature.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`alpha_derivs_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, alpha::{AlphaForm, pure_a_derivs_u}, uncertain::Measured};
/// let e = Measured::exact;
/// let a = pure_a_derivs_u(Family::Srk, AlphaForm::Rk1949, e(190.0_f64), e(4.6e6), e(0.011), e(150.0)).unwrap();
/// assert_eq!(a.d1.unwrap().std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_a_derivs` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `pure_a_derivs`; no separate source.
pub fn pure_a_derivs_u<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<AlphaDerivsU<T>, UncertainError> {
    let x = [tc.value(), pc.value(), omega.value(), t.value()];
    let u = [tc.std_dev(), pc.std_dev(), omega.std_dev(), t.std_dev()];
    pure_a_derivs_propagate(family, form, x, u, None).map(to_derivs_u)
}

/// `a` and `b` of the state with derivatives in the five inputs `[tc, pc, omega, t, last]`.
fn ab_d(family: Family, form: AlphaForm<f64>, v: &[D5; 5], hi: Option<bool>) -> (D5, D5) {
    let ac = ac_d(family, v[0], v[1]);
    let a = ac * alpha_d(form, v[0], v[3], hi)[0];
    let b = D::c(omega_b::<f64>(family) * gas::<f64>()) * v[0] / v[1];
    (a, b)
}

fn lims_5(last: &'static str) -> [Lim; 5] {
    let [a, b, c, d] = lims_p();
    [a, b, c, d, Lim::positive(last)]
}

/// An output of the five inputs with one value: the seam `T = Tc` gives a corner (`alpha`
/// is continuous there, so is the output).
fn single_5<T: Float>(
    prep: (&Inputs<5>, &'static str),
    value: T,
    mc: bool,
    eval: &dyn Fn([f64; 5], Option<bool>) -> [D5; 1],
) -> Result<Propagated<T, 5>, UncertainError> {
    let (inp, last) = prep;
    let [g] = eval(inp.x, None);
    let [seam] = tc_seam(mc, inp, (3, 0), eval);
    assemble(value, inp, g.d, lims_5(last), seam)
}

/// `pressure_alpha` with standard deviations; the inputs and the gradient are
/// `[tc, pc, omega, t, v]`. `form` stays plain: its coefficients are exact.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`alpha_derivs_propagate`], with the plain error for `v <= b`.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, alpha::{AlphaForm, pressure_alpha_propagate}};
/// let x = [190.0_f64, 4.6e6, 0.011, 250.0, 1e-3];
/// let p = pressure_alpha_propagate(Family::Srk, AlphaForm::Rk1949, x, [1.0, 1e4, 0.0, 1.0, 1e-5], None).unwrap();
/// assert!(p.gradient[4] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `pressure_alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `pressure_alpha`; no separate source.
pub fn pressure_alpha_propagate<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    x: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let inp = prepare(["tc", "pc", "omega", "t", "v"], &x, &std_dev, corr)?;
    let value = pressure_alpha(family, form, &comp_of(&x), x[3], x[4])?;
    let f64form = form64(form);
    let eval = move |x: [f64; 5], hi: Option<bool>| {
        let v = D5::vars(x);
        let (a, b) = ab_d(family, f64form, &v, hi);
        let (d1, d2) = family.deltas::<f64>();
        let c = D5::c;
        let rep = D::c(gas::<f64>()) * v[3] / (v[4] - b);
        [rep - a / ((v[4] + c(d1) * b) * (v[4] + c(d2) * b))]
    };
    single_5((&inp, "v"), value, is_mc(&form), &eval)
}

/// `pressure_alpha` for a measured critical temperature, critical pressure, acentric factor,
/// temperature and molar volume.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`pressure_alpha_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, alpha::{AlphaForm, pressure_alpha_u}, uncertain::Measured};
/// let e = Measured::exact;
/// let p = pressure_alpha_u(Family::Srk, AlphaForm::Rk1949, e(190.0_f64), e(4.6e6), e(0.011), e(250.0), e(1e-3)).unwrap();
/// assert_eq!(p.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `pressure_alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `pressure_alpha`; no separate source.
pub fn pressure_alpha_u<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
    v: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [tc.value(), pc.value(), omega.value(), t.value(), v.value()];
    let u = [
        tc.std_dev(),
        pc.std_dev(),
        omega.std_dev(),
        t.std_dev(),
        v.std_dev(),
    ];
    pressure_alpha_propagate(family, form, x, u, None).map(|p| p.output)
}

fn fold() -> UncertainError {
    UncertainError::Unavailable(Unavailable {
        reason: "the root of Z has no single slope at a fold",
    })
}

/// `Z` with its derivatives from the implicit derivative of the cubic
/// `F = Z - Z / (Z - B) + A Z / ((Z + d1 B) (Z + d2 B)) = 0`.
fn z_root_d(family: Family, z: f64, a: D5, b: D5) -> Result<D5, UncertainError> {
    let (d1, d2) = family.deltas::<f64>();
    let c = D::<3>::c;
    let (zz, aa, bb) = (D::<3>::var(z, 0), D::<3>::var(a.v, 1), D::<3>::var(b.v, 2));
    let f = zz - zz / (zz - bb) + aa * zz / ((zz + c(d1) * bb) * (zz + c(d2) * bb));
    let [fz, fa, fb] = f.d;
    if !(fz.is_finite() && fz != 0.0) {
        return Err(fold());
    }
    let mut d = [0.0; 5];
    for ((o, da), db) in d.iter_mut().zip(a.d).zip(b.d) {
        *o = -(fa * da + fb * db) / fz;
    }
    Ok(D5 { v: z, d })
}

/// `A = a P / (R T)^2` and `B = b P / (R T)` with derivatives; the input 4 is `p`.
fn reduced_d(family: Family, form: AlphaForm<f64>, v: &[D5; 5], hi: Option<bool>) -> (D5, D5) {
    let (a, b) = ab_d(family, form, v, hi);
    let rt = D::c(gas::<f64>()) * v[3];
    (a * v[4] / (rt * rt), b * v[4] / rt)
}

/// `z_alpha` with standard deviations; the inputs and the gradient are
/// `[tc, pc, omega, t, p]`. `form` and `phase` stay plain. The slope of the root is the
/// implicit derivative of the cubic; it is unavailable at a fold, where it is not finite.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`alpha_derivs_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Phase, alpha::{AlphaForm, z_alpha_propagate}};
/// let x = [190.0_f64, 4.6e6, 0.011, 250.0, 1e6];
/// let p = z_alpha_propagate(Family::Srk, AlphaForm::Rk1949, x, [1.0, 1e4, 0.0, 1.0, 1e3], Phase::Vapor, None).unwrap();
/// assert!(p.output.value < 1.0);
/// ```
///
/// # See also
///
/// The plain function `z_alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `z_alpha`; no separate source.
pub fn z_alpha_propagate<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    x: [T; 5],
    std_dev: [T; 5],
    phase: Phase,
    corr: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let inp = prepare(["tc", "pc", "omega", "t", "p"], &x, &std_dev, corr)?;
    let z = z_alpha(family, form, &comp_of(&x), x[3], x[4], phase)?;
    let f64form = form64(form);
    let eval = move |x: [f64; 5], hi: Option<bool>| {
        let (a, b) = reduced_d(family, f64form, &D5::vars(x), hi);
        [z_root_d(family, z.to_f64(), a, b).unwrap_or(D5::c(f64::NAN))]
    };
    if eval(inp.x, None)
        .iter()
        .any(|d| !d.d.iter().all(|g| g.is_finite()))
    {
        return Err(fold());
    }
    single_5((&inp, "p"), z, is_mc(&form), &eval)
}

/// `z_alpha` for a measured critical temperature, critical pressure, acentric factor,
/// temperature and pressure.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`z_alpha_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Phase, alpha::{AlphaForm, z_alpha_u}, uncertain::Measured};
/// let e = Measured::exact;
/// let z = z_alpha_u(Family::Srk, AlphaForm::Rk1949, e(190.0_f64), e(4.6e6), e(0.011), e(250.0), e(1e6), Phase::Vapor).unwrap();
/// assert_eq!(z.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `z_alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `z_alpha`; no separate source.
pub fn z_alpha_u<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
    phase: Phase,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [tc.value(), pc.value(), omega.value(), t.value(), p.value()];
    let u = [
        tc.std_dev(),
        pc.std_dev(),
        omega.std_dev(),
        t.std_dev(),
        p.std_dev(),
    ];
    z_alpha_propagate(family, form, x, u, phase, None).map(|p| p.output)
}

/// `ln_phi` of a pure component from `Z`, `A` and `B` with derivatives.
fn ln_phi_d(family: Family, z: D5, a: D5, b: D5) -> D5 {
    let (d1, d2) = family.deltas::<f64>();
    let c = D5::c;
    let l = if d1 - d2 == 0.0 {
        b / z
    } else {
        ((z + c(d1) * b) / (z + c(d2) * b)).ln() / c(d1 - d2)
    };
    let q = b / (z - b) - (a * z) / ((z + c(d1) * b) * (z + c(d2) * b));
    q - (z - b).ln() - (a / b) * l
}

/// The outputs of `ln_phi_alpha`: `ln_phi` and `z`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct LnPhiAlphaU<T> {
    /// The natural logarithm of the fugacity coefficient.
    pub ln_phi: Field<T>,
    /// The compressibility factor of the root.
    pub z: Field<T>,
}

/// The outputs of `ln_phi_alpha_propagate`, each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct LnPhiAlphaPropagated<T> {
    /// The natural logarithm of the fugacity coefficient.
    pub ln_phi: Prop<T, 5>,
    /// The compressibility factor of the root.
    pub z: Prop<T, 5>,
}

/// `ln_phi_alpha` with standard deviations; the inputs and the gradients are
/// `[tc, pc, omega, t, p]`. `form` and `phase` stay plain. `ln_phi` is the implicit
/// function of the root `Z`; the call fails at a fold.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`alpha_derivs_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Phase, alpha::{AlphaForm, ln_phi_alpha_propagate}};
/// let x = [190.0_f64, 4.6e6, 0.011, 250.0, 1e6];
/// let p = ln_phi_alpha_propagate(Family::Srk, AlphaForm::Rk1949, x, [1.0, 1e4, 0.0, 1.0, 1e3], Phase::Vapor, None).unwrap();
/// assert!(p.z.unwrap().output.value < 1.0);
/// ```
///
/// # See also
///
/// The plain function `ln_phi_alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `ln_phi_alpha`; no separate source.
pub fn ln_phi_alpha_propagate<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    x: [T; 5],
    std_dev: [T; 5],
    phase: Phase,
    corr: Option<&[[T; 5]; 5]>,
) -> Result<LnPhiAlphaPropagated<T>, UncertainError> {
    let inp = prepare(["tc", "pc", "omega", "t", "p"], &x, &std_dev, corr)?;
    let (lp, z) = ln_phi_alpha(family, form, &comp_of(&x), x[3], x[4], phase)?;
    let f64form = form64(form);
    let eval = |x: [f64; 5], hi: Option<bool>| {
        let (a, b) = reduced_d(family, f64form, &D5::vars(x), hi);
        match z_root_d(family, z.to_f64(), a, b) {
            Ok(zd) => [ln_phi_d(family, zd, a, b), zd],
            Err(_) => [D5::c(f64::NAN), D5::c(f64::NAN)],
        }
    };
    let [gl, gz] = eval(inp.x, None);
    if !gz.d.iter().all(|d| d.is_finite()) {
        return Err(fold());
    }
    let [sl, sz] = tc_seam(is_mc(&form), &inp, (3, 0), &eval);
    let lims = lims_5("p");
    let ln_phi = field_of(assemble(lp, &inp, gl.d, lims, sl))?;
    let zf = field_of(assemble(z, &inp, gz.d, lims, sz))?;
    if ln_phi.is_err() && zf.is_err() {
        return Err(none_left());
    }
    Ok(LnPhiAlphaPropagated { ln_phi, z: zf })
}

/// `ln_phi_alpha` for a measured critical temperature, critical pressure, acentric factor,
/// temperature and pressure.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`ln_phi_alpha_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, Phase, alpha::{AlphaForm, ln_phi_alpha_u}, uncertain::Measured};
/// let e = Measured::exact;
/// let r = ln_phi_alpha_u(Family::Srk, AlphaForm::Rk1949, e(190.0_f64), e(4.6e6), e(0.011), e(250.0), e(1e6), Phase::Vapor).unwrap();
/// assert_eq!(r.ln_phi.unwrap().std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `ln_phi_alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `ln_phi_alpha`; no separate source.
pub fn ln_phi_alpha_u<T: Float>(
    family: Family,
    form: AlphaForm<T>,
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
    phase: Phase,
) -> Result<LnPhiAlphaU<T>, UncertainError> {
    let x = [tc.value(), pc.value(), omega.value(), t.value(), p.value()];
    let u = [
        tc.std_dev(),
        pc.std_dev(),
        omega.std_dev(),
        t.std_dev(),
        p.std_dev(),
    ];
    ln_phi_alpha_propagate(family, form, x, u, phase, None).map(|r| LnPhiAlphaU {
        ln_phi: to_u(r.ln_phi),
        z: to_u(r.z),
    })
}

#[rustfmt::skip]
#[path = "generated/alpha.rs"]
mod forms;
pub use forms::*;
