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

use crate::eos::{Component, Family, Phase, Reduced, gas, omega_a, omega_b};
use crate::error::{Error, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::mixing::Mixture;
use crate::roots::z_phase;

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
