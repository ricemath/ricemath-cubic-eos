//! The four cubic equations of state and the parameters of a pure component.
//!
//! Status: implemented (seed). Spec: `spec/eos.yaml`. Design points G1, G4 and G5 of
//! `PLAN.md`.
//!
//! Every family has the generic form
//!
//! ```text
//! P = R T / (v - b) - a(T) / ((v + d1 b)(v + d2 b))
//! a(T) = Omega_a (R Tc)^2 / Pc * alpha(T),   b = Omega_b R Tc / Pc
//! alpha = (1 + m (1 - sqrt(T / Tc)))^2
//! ```
//!
//! | Family | `d1`, `d2` | `m(omega)` |
//! |---|---|---|
//! | van der Waals | 0, 0 | 0 (`alpha = 1`) |
//! | SRK (Soave 1972) | 1, 0 | `0.480 + 1.574 w - 0.176 w^2` |
//! | PR (Peng-Robinson 1976) | `1 + sqrt(2)`, `1 - sqrt(2)` | `0.37464 + 1.54226 w - 0.26992 w^2` |
//! | PR78 | as PR | as PR for `w <= 0.491`, else `0.379642 + 1.48503 w - 0.164423 w^2 + 0.016666 w^3` |
//!
//! `Omega_a` and `Omega_b` follow from the triple root of the cubic at the critical point;
//! the constants below are those values rounded to `f64` (the fixtures check them against
//! the critical conditions at 80 digits). Units: SI (`T` in K, `P` in Pa, `v` in m^3/mol,
//! `a` in Pa m^6/mol^2, `b` in m^3/mol); the gas constant is [`GAS_CONSTANT`].
//!
//! Precision rule (owner decision D45): a published coefficient formula (the `m(omega)`
//! polynomials of the table, used by [`m_factor`], [`alpha`], [`pure_a`] and
//! [`pure_da_dt`]) is computed in `f64` and rounded once to `T`. The constants
//! [`omega_a`], [`omega_b`] and [`Family::deltas`] are `f64` values rounded once to `T`.
//! Every other step (the critical parameters, the square root, the products and
//! quotients) uses the caller precision `T`.

use crate::dual::D;
use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::uncertain::{
    Lim, Measured, Propagated, Seam, Uncertain, UncertainError, assemble, prepare, smooth,
};

/// The molar gas constant in J/(mol K): `N_A k`, exact since the SI of 2019.
pub const GAS_CONSTANT: f64 = 8.314_462_618_153_24;

/// The gas constant in the type `T`.
pub(crate) fn gas<T: Float>() -> T {
    T::from_f64(GAS_CONSTANT)
}

/// A family of cubic equations of state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Family {
    /// van der Waals (1873): `d1 = d2 = 0`, `alpha = 1`.
    VanDerWaals,
    /// Soave-Redlich-Kwong (Soave 1972): `d1 = 1`, `d2 = 0`.
    Srk,
    /// Peng-Robinson (1976): `d1 = 1 + sqrt(2)`, `d2 = 1 - sqrt(2)`.
    Pr,
    /// Peng-Robinson with the 1978 `m(omega)` for `omega > 0.491`.
    Pr78,
}

impl Family {
    /// `(d1, d2)` of the denominator `(v + d1 b)(v + d2 b)`.
    ///
    /// # Usage
    ///
    /// Use these dimensionless constants to form a family's pressure denominator.
    /// Use [`omega_a`] or [`omega_b`] for critical parameter constants instead.
    /// The only input is the family; the return type selects `f32` or `f64`.
    /// PR and PR78 share these constants but have different alpha correlations.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::Family;
    /// assert_eq!(Family::Srk.deltas::<f64>(), (1.0, 0.0));
    /// ```
    ///
    /// # See also
    ///
    /// [`omega_a`] gives the attraction constant; [`omega_b`] gives the co-volume constant.
    /// [`Reduced::log_term`] evaluates the logarithm using these denominator constants.
    ///
    /// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
    ///
    /// # References
    ///
    /// Method: `docs/methods/eos.md#familydeltas`.
    /// - Soave, G. (1972), Equilibrium constants from a modified Redlich-Kwong equation of state; constants; locator: missing; not read; the citation is as recalled.
    /// - Peng, D. Y. (1976), A New Two-Constant Equation of State; constants; locator: missing; not read; the citation is as recalled.
    #[must_use]
    pub fn deltas<T: Float>(self) -> (T, T) {
        match self {
            Self::VanDerWaals => (T::ZERO, T::ZERO),
            Self::Srk => (T::ONE, T::ZERO),
            Self::Pr | Self::Pr78 => (
                T::from_f64(2.414_213_562_373_095),
                T::from_f64(-0.414_213_562_373_095_05),
            ),
        }
    }

    /// `d1 - d2` (0, 1 or `2 sqrt(2)`), as a constant.
    fn delta_diff<T: Float>(self) -> T {
        match self {
            Self::VanDerWaals => T::ZERO,
            Self::Srk => T::ONE,
            Self::Pr | Self::Pr78 => T::from_f64(2.828_427_124_746_19),
        }
    }
}

/// The phase whose root of the cubic a function takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Phase {
    /// The smallest root greater than `B`.
    Liquid,
    /// The largest root.
    Vapor,
    /// The root with the least residual Gibbs energy (the stable one of the roots).
    Stable,
}

/// The critical constants and the acentric factor of one component.
///
/// `tc` in K and `pc` in Pa, each finite and greater than 0; `omega` finite and in
/// `[-1, 3]`. The functions check the fields and name a bad one (`"tc"`, `"pc"`,
/// `"omega"`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Component<T> {
    /// The critical temperature in K.
    pub tc: T,
    /// The critical pressure in Pa.
    pub pc: T,
    /// The acentric factor.
    pub omega: T,
}

/// Checks the fields of a component.
pub(crate) fn check_component<T: Float>(comp: &Component<T>) -> Result<(), Error> {
    check_positive("tc", comp.tc)?;
    check_positive("pc", comp.pc)?;
    check_omega(comp.omega)
}

fn check_omega<T: Float>(omega: T) -> Result<(), Error> {
    if omega.is_finite() && omega >= -T::ONE && omega <= T::from_f64(3.0) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "omega",
            reason: "must be finite and in [-1, 3]",
        })
    }
}

/// `Omega_a` of the family: `a(Tc) = Omega_a (R Tc)^2 / Pc`.
///
/// # Usage
///
/// Use this dimensionless constant when forming the attraction parameter yourself.
/// Use [`pure_a`] to include component data and return a value in Pa m^6/mol^2.
/// The only input is the family; select `f32` or `f64` with the type parameter.
/// Do not use the constant itself as a dimensional parameter.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, omega_a};
/// assert_eq!(omega_a::<f64>(Family::VanDerWaals), 27.0 / 64.0);
/// ```
///
/// # See also
///
/// [`pure_a`] computes the dimensional attraction parameter; [`omega_b`] gives the other
/// critical parameter constant; [`Family::deltas`] gives the denominator constants.
///
/// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
///
/// # References
///
/// Method: `docs/methods/eos.md#omega_a`.
/// - Soave, G. (1972), Equilibrium constants from a modified Redlich-Kwong equation of state; constants; locator: missing; not read; the citation is as recalled.
/// - Peng, D. Y. (1976), A New Two-Constant Equation of State; constants; locator: missing; not read; the citation is as recalled.
#[must_use]
pub fn omega_a<T: Float>(family: Family) -> T {
    T::from_f64(match family {
        Family::VanDerWaals => 0.421_875,
        Family::Srk => 0.427_480_233_540_341_4,
        Family::Pr | Family::Pr78 => 0.457_235_528_921_382_2,
    })
}

/// `Omega_b` of the family: `b = Omega_b R Tc / Pc`.
///
/// # Usage
///
/// Use this dimensionless constant when forming the co-volume yourself.
/// Use [`pure_b`] to include component data and return a value in m^3/mol.
/// The only input is the family; select `f32` or `f64` with the type parameter.
/// Do not use the constant itself as a dimensional parameter.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, omega_b};
/// assert_eq!(omega_b::<f32>(Family::VanDerWaals), 0.125);
/// ```
///
/// # See also
///
/// [`pure_b`] computes the dimensional co-volume; [`omega_a`] gives the other
/// critical parameter constant; [`Family::deltas`] gives the denominator constants.
///
/// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
///
/// # References
///
/// Method: `docs/methods/eos.md#omega_b`.
/// - Soave, G. (1972), Equilibrium constants from a modified Redlich-Kwong equation of state; constants; locator: missing; not read; the citation is as recalled.
/// - Peng, D. Y. (1976), A New Two-Constant Equation of State; constants; locator: missing; not read; the citation is as recalled.
#[must_use]
pub fn omega_b<T: Float>(family: Family) -> T {
    T::from_f64(match family {
        Family::VanDerWaals => 0.125,
        Family::Srk => 0.086_640_349_964_957_72,
        Family::Pr | Family::Pr78 => 0.077_796_073_903_888_46,
    })
}

/// The factor `m(omega)` of the alpha function (0 for van der Waals).
///
/// Method: the polynomial of the table in the module doc, by Horner. PR78 takes the cubic
/// polynomial when `omega > 0.491`.
///
/// Precision rule: a published coefficient formula. `omega` is widened to `f64`, the
/// polynomial is evaluated in `f64`, and the result is rounded once to `T`. For `f32` the
/// result is the `f64` polynomial value rounded once, not an `f32` Horner evaluation:
///
/// ```
/// use ricemath_cubic_eos::{Family, Float, m_factor};
/// let v = f64::from(-0.3_f32);
/// let once = <f32 as Float>::from_f64((-0.176 * v + 1.574) * v + 0.480);
/// assert_eq!(m_factor(Family::Srk, -0.3_f32), Ok(once));
/// ```
///
/// # Usage
///
/// Use this dimensionless factor to inspect the family's alpha correlation.
/// Use [`alpha`] for its temperature-dependent multiplier instead.
/// The dimensionless acentric factor `omega` must be finite and in `[-1, 3]`.
/// PR78 switches polynomials only above `omega = 0.491`; do not assume PR and PR78
/// agree for heavier components. The range is checked even for van der Waals.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`omega`) when `omega` is not finite or not in `[-1, 3]`.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, m_factor};
/// assert_eq!(m_factor(Family::Pr, 0.0_f64), Ok(0.37464));
/// assert_eq!(m_factor(Family::VanDerWaals, 0.3_f32), Ok(0.0));
/// ```
///
/// # See also
///
/// [`alpha`] applies temperature scaling; [`pure_a`] includes critical constants.
///
/// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
///
/// # References
///
/// Method: `docs/methods/eos.md#m_factor`.
/// - Soave, G. (1972), Equilibrium constants from a modified Redlich-Kwong equation of state; formula; locator: missing; not read; the citation is as recalled.
/// - Peng, D. Y. (1976), A New Two-Constant Equation of State; formula; locator: missing; not read; the citation is as recalled.
pub fn m_factor<T: Float>(family: Family, omega: T) -> Result<T, Error> {
    check_omega(omega)?;
    Ok(m_of(family, omega))
}

/// Published coefficient polynomial: evaluated in `f64` (Horner) and rounded once to `T`.
fn m_of<T: Float>(family: Family, w: T) -> T {
    let v = w.to_f64();
    T::from_f64(match family {
        Family::VanDerWaals => 0.0,
        Family::Srk => (-0.176 * v + 1.574) * v + 0.480,
        Family::Pr78 if v > 0.491 => ((0.016_666 * v + -0.164_423) * v + 1.485_03) * v + 0.379_642,
        Family::Pr | Family::Pr78 => (-0.269_92 * v + 1.542_26) * v + 0.374_64,
    })
}

/// `s = 1 + m (1 - sqrt(tr))`, the square root of alpha; an error (named `name`) when
/// `s <= 0`. Also gives `sqrt(tr)` and `m`.
fn root_factor<T: Float>(
    name: &'static str,
    family: Family,
    omega: T,
    tr: T,
) -> Result<(T, T, T), Error> {
    let m = m_of(family, omega);
    let st = tr.sqrt();
    let s = T::ONE + m * (T::ONE - st);
    if s > T::ZERO {
        Ok((s, st, m))
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "1 + m (1 - sqrt(T / Tc)) must be > 0 (far above the critical temperature)",
        })
    }
}

/// The alpha function `(1 + m (1 - sqrt(tr)))^2` at the reduced temperature `tr = T / Tc`.
///
/// # Usage
///
/// Use this dimensionless multiplier for temperature scaling of attraction.
/// Use [`pure_a`] when you need the dimensional attraction parameter instead.
/// `omega` is finite in `[-1, 3]`; `tr = T / Tc` is finite and positive.
/// Supply a temperature ratio, not kelvin. The root factor
/// `1 + m (1 - sqrt(tr))` must stay positive, even far above the critical point.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`omega`, then `tr`) when `omega` is not finite or not in
/// `[-1, 3]`, when `tr` is not finite or not greater than 0, and (`tr`) when
/// `1 + m (1 - sqrt(tr)) <= 0`.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, alpha};
/// assert_eq!(alpha(Family::Pr, 0.2_f64, 1.0), Ok(1.0));
/// assert_eq!(alpha(Family::VanDerWaals, 0.2_f64, 3.0), Ok(1.0));
/// ```
///
/// # See also
///
/// [`m_factor`] gives the correlation factor; [`pure_a`] gives dimensional attraction.
///
/// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
///
/// # References
///
/// Method: `docs/methods/eos.md#alpha`.
/// - Soave, G. (1972), Equilibrium constants from a modified Redlich-Kwong equation of state; formula; locator: missing; not read; the citation is as recalled.
/// - Peng, D. Y. (1976), A New Two-Constant Equation of State; formula; locator: missing; not read; the citation is as recalled.
pub fn alpha<T: Float>(family: Family, omega: T, tr: T) -> Result<T, Error> {
    check_omega(omega)?;
    check_positive("tr", tr)?;
    let (s, _, _) = root_factor("tr", family, omega, tr)?;
    Ok(s * s)
}

/// The attraction parameter `a(T)` of a pure component, in Pa m^6/mol^2.
///
/// Method: `ac = Omega_a (R Tc)(R Tc) / Pc` (in this order), `a = ac (s s)` with
/// `s = 1 + m (1 - sqrt(T / Tc))`.
///
/// # Usage
///
/// Use this for a pure component's attraction parameter; use
/// [`crate::mixture_params`] for a mixture, or [`alpha`] for just the multiplier.
/// `comp.tc` and `t` are finite positive kelvin, `comp.pc` finite positive pascals,
/// and dimensionless `comp.omega` finite in `[-1, 3]`.
/// The root factor `1 + m (1 - sqrt(t / tc))` must be positive.
/// Use kelvin and pascals, not Celsius and bar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `tc`, `pc`, or `t`, for
/// nonfinite `omega` or `omega` outside `[-1, 3]`, or for a nonpositive alpha root
/// factor (`t`). Checks run in the order `tc`, `pc`, `omega`, `t`, then the root factor.
/// [`Error::NoValue`] when the computed attraction parameter is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, omega_a, pure_a, GAS_CONSTANT};
/// let c = Component { tc: 300.0_f64, pc: 5e6, omega: 0.1 };
/// let a = pure_a(Family::Pr, &c, 300.0).unwrap();
/// let ac = omega_a::<f64>(Family::Pr) * (GAS_CONSTANT * 300.0).powi(2) / 5e6;
/// assert!((a - ac).abs() <= 16.0 * f64::EPSILON * ac);
/// ```
///
/// # See also
///
/// [`pure_da_dt`] gives its temperature derivative; [`pure_b`] gives the co-volume.
/// [`crate::mixture_params`] combines components at a composition.
///
/// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
///
/// # References
///
/// Method: `docs/methods/eos.md#pure_a`.
/// - This crate defines the method; see the method page.
pub fn pure_a<T: Float>(family: Family, comp: &Component<T>, t: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    let (s, _, _) = root_factor("t", family, comp.omega, t / comp.tc)?;
    value(critical_a(family, comp) * (s * s))
}

/// `Omega_a (R Tc)(R Tc) / Pc`.
fn critical_a<T: Float>(family: Family, comp: &Component<T>) -> T {
    let rtc = gas::<T>() * comp.tc;
    omega_a::<T>(family) * rtc * rtc / comp.pc
}

/// The temperature derivative `da/dT` of a pure component, in Pa m^6/(mol^2 K).
///
/// Method: `da/dT = -(ac m s) / (Tc sqrt(T / Tc))` (in this order), with `ac`, `s` as in
/// [`pure_a`]. It is 0 for van der Waals.
///
/// # Usage
///
/// Use this derivative for temperature-dependent residual properties; use
/// [`pure_a`] for attraction itself or [`crate::mixture_params`] for a mixture.
/// `comp.tc` and `t` are finite positive kelvin, `comp.pc` finite positive pascals,
/// and dimensionless `comp.omega` finite in `[-1, 3]`.
/// The root factor `1 + m (1 - sqrt(t / tc))` must be positive.
/// The result is per kelvin; supply absolute temperature, not Celsius.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `tc`, `pc`, or `t`, for
/// nonfinite `omega` or `omega` outside `[-1, 3]`, or for a nonpositive alpha root
/// factor (`t`). Checks run in the order `tc`, `pc`, `omega`, `t`, then the root factor.
/// [`Error::NoValue`] when the computed derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, pure_da_dt};
/// let c = Component { tc: 300.0_f64, pc: 5e6, omega: 0.1 };
/// assert!(pure_da_dt(Family::Srk, &c, 250.0).unwrap() < 0.0);
/// assert_eq!(pure_da_dt(Family::VanDerWaals, &c, 250.0).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`pure_a`] gives attraction itself; [`crate::residual_enthalpy`] uses its derivative.
///
/// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
///
/// # References
///
/// Method: `docs/methods/eos.md#pure_da_dt`.
/// - This crate derives the method; see the method page.
pub fn pure_da_dt<T: Float>(family: Family, comp: &Component<T>, t: T) -> Result<T, Error> {
    check_component(comp)?;
    check_positive("t", t)?;
    let (s, st, m) = root_factor("t", family, comp.omega, t / comp.tc)?;
    value(-(critical_a(family, comp) * m * s) / (comp.tc * st))
}

/// The co-volume `b = Omega_b R Tc / Pc` of a pure component, in m^3/mol.
///
/// # Usage
///
/// Use this temperature-independent pure co-volume; use
/// [`crate::mixture_params`] for a mixture or [`pure_a`] for attraction.
/// `comp.tc` is finite positive kelvin, `comp.pc` finite positive pascals,
/// and dimensionless `comp.omega` finite in `[-1, 3]`.
/// The acentric factor is validated even though the formula does not use it.
/// Supply pascals, not bar; the result is a molar volume, not a mass-specific volume.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive `tc` or `pc`, or for nonfinite
/// `omega` or `omega` outside `[-1, 3]`, checked in that order.
/// [`Error::NoValue`] when the computed co-volume is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, pure_b, GAS_CONSTANT};
/// let c = Component { tc: 400.0_f64, pc: 4e6, omega: 0.2 };
/// assert_eq!(pure_b(Family::VanDerWaals, &c), Ok(0.125 * GAS_CONSTANT * 400.0 / 4e6));
/// ```
///
/// # See also
///
/// [`pure_a`] gives attraction; [`omega_b`] gives just the dimensionless constant.
/// [`crate::mixture_params`] computes the mixture co-volume.
///
/// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
///
/// # References
///
/// Method: `docs/methods/eos.md#pure_b`.
/// - This crate defines the method; see the method page.
pub fn pure_b<T: Float>(family: Family, comp: &Component<T>) -> Result<T, Error> {
    check_component(comp)?;
    value(omega_b::<T>(family) * gas::<T>() * comp.tc / comp.pc)
}

/// The reduced parameters `A = a P / (R T)^2` and `B = b P / (R T)` of a state, and the two
/// stable terms that the fugacity, the residual properties and the roots use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reduced<T> {
    /// `A = a P / (R T)^2`.
    pub a: T,
    /// `B = b P / (R T)`.
    pub b: T,
}

impl<T: Float> Reduced<T> {
    /// `L = ln((Z + d1 B) / (Z + d2 B)) / (d1 - d2)`, the limit `B / Z` for van der Waals.
    ///
    /// Method: `ln_1p(((d1 - d2) B) / (Z + d2 B)) / (d1 - d2)` (in this order), so that `L`
    /// keeps its relative accuracy when `B / Z` is small (low pressure). `Z > B >= 0`.
    ///
    /// # Usage
    ///
    /// Use this stable, dimensionless attraction logarithm for residual properties.
    /// Use [`Self::ln_z_minus_b`] for the repulsive logarithm instead.
    /// Supply finite dimensionless `z > self.b >= 0` and the matching family;
    /// `self.a` is unused. Inputs are unchecked: do not pass molar volume as `z`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::{Family, Reduced};
    /// let r = Reduced { a: 0.0_f64, b: 0.25 };
    /// assert_eq!(r.log_term(Family::VanDerWaals, 0.5), 0.5);
    /// assert_eq!(r.log_term(Family::Srk, 0.5), libm::log1p(0.5));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::ln_z_minus_b`] evaluates the other stable logarithm;
    /// [`crate::ln_phi`] combines both for fugacity coefficients.
    ///
    /// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
    ///
    /// # References
    ///
    /// Method: `docs/methods/eos.md#reducedlog_term`.
    /// - This crate derives the method; see the method page.
    #[must_use]
    pub fn log_term(&self, family: Family, z: T) -> T {
        if family == Family::VanDerWaals {
            return self.b / z;
        }
        let d = family.delta_diff::<T>();
        let (_, d2) = family.deltas::<T>();
        (d * self.b / (z + d2 * self.b)).ln_1p() / d
    }

    /// `ln(Z - B)`: `ln_1p((Z - 1) - B)` when `|(Z - 1) - B| < 1/2`, else `ln(Z - B)`.
    ///
    /// Near the ideal gas (`Z` near 1, `B` small) the first form keeps the relative accuracy
    /// of the small result. `Z > B`.
    ///
    /// # Usage
    ///
    /// Use this stable, dimensionless repulsive logarithm near the ideal-gas limit.
    /// Use [`Self::log_term`] for the attraction logarithm instead.
    /// Supply finite dimensionless `z > self.b >= 0`; `self.a` is unused.
    /// Inputs are unchecked: `z == self.b` is a logarithmic singularity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::Reduced;
    /// let r = Reduced { a: 0.0_f64, b: 0.5 };
    /// assert_eq!(r.ln_z_minus_b(1.5), 0.0);
    /// assert_eq!(r.ln_z_minus_b(3.5), libm::log(3.0));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::log_term`] evaluates the attraction logarithm;
    /// [`crate::ln_phi`] combines both for fugacity coefficients.
    ///
    /// Further reading: [Cubic equations of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state).
    ///
    /// # References
    ///
    /// Method: `docs/methods/eos.md#reducedln_z_minus_b`.
    /// - This crate derives the method; see the method page.
    #[must_use]
    pub fn ln_z_minus_b(&self, z: T) -> T {
        let w = (z - T::ONE) - self.b;
        if w.abs() < T::HALF {
            w.ln_1p()
        } else {
            (z - self.b).ln()
        }
    }
}

// ---- Uncertain forms (`_u`, `_propagate`) ----------------------------------------------
//
// Derivatives are exact and computed in `f64`; the value is the value of the plain call.
// The only formula switch is the PR78 polynomial of `m_of` at omega = 0.491 (seam P).

/// The omega of the PR78 switch.
pub(crate) const PR78_SWITCH: f64 = 0.491;

pub(crate) const LIM_OMEGA: Lim = Lim {
    name: "omega",
    lo: -1.0,
    lo_open: false,
    hi: 3.0,
};

/// `m` and `dm/domega` in `f64`; `hi` selects the PR78 polynomial above the switch.
pub(crate) fn m_poly(family: Family, w: f64, hi: bool) -> (f64, f64) {
    match family {
        Family::VanDerWaals => (0.0, 0.0),
        Family::Srk => ((-0.176 * w + 1.574) * w + 0.480, -0.352 * w + 1.574),
        Family::Pr78 if hi => (
            ((0.016_666 * w + -0.164_423) * w + 1.485_03) * w + 0.379_642,
            (3.0 * 0.016_666 * w + 2.0 * -0.164_423) * w + 1.485_03,
        ),
        Family::Pr | Family::Pr78 => (
            (-0.269_92 * w + 1.542_26) * w + 0.374_64,
            -0.539_84 * w + 1.542_26,
        ),
    }
}

/// The seam of the PR78 switch when `omega` is within 2 standard deviations of it.
pub(crate) fn omega_seam<const N: usize>(
    family: Family,
    w: f64,
    uw: f64,
    f: &dyn Fn(bool, f64) -> (f64, [f64; N]),
) -> Option<Seam<N>> {
    if family != Family::Pr78 || uw <= 0.0 || (w - PR78_SWITCH).abs() > 2.0 * uw {
        return None;
    }
    let lo = f(false, PR78_SWITCH).0;
    let hi = f(true, PR78_SWITCH).0;
    Some(Seam {
        input: "omega",
        grads: [f(false, w).1, f(true, w).1],
        step: (hi - lo).abs(),
    })
}

/// `m_factor` with the standard deviation of `omega` and the gradient `[dm/domega]`.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
///
/// `omega`, `std_dev` and the optional correlation matrix are in the order of the inputs.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`], and [`UncertainError::Unavailable`] at a jump of the PR78 switch.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::m_factor_propagate};
/// let p = m_factor_propagate(Family::Srk, [0.2_f64], [0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// The plain function `m_factor` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`m_factor`]; no separate source.
pub fn m_factor_propagate<T: Float>(
    family: Family,
    omega: [T; 1],
    std_dev: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let inp = prepare(["omega"], &omega, &std_dev, corr)?;
    let v = m_factor(family, omega[0])?;
    let w = inp.x[0];
    let f = |hi: bool, w: f64| {
        let (m, dm) = m_poly(family, w, hi);
        (m, [dm])
    };
    let seam = omega_seam(family, w, inp.u[0], &f);
    assemble(v, &inp, f(w > PR78_SWITCH, w).1, [LIM_OMEGA], seam)
}

/// `m_factor` for a measured `omega`.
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
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::m_factor_u, uncertain::Measured};
/// let m = m_factor_u(Family::Pr, Measured::new(0.2_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(m.value, ricemath_cubic_eos::m_factor(Family::Pr, 0.2_f64).unwrap());
/// ```
///
/// # See also
///
/// The plain function `m_factor` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`m_factor`]; no separate source.
pub fn m_factor_u<T: Float>(
    family: Family,
    omega: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    m_factor_propagate(family, [omega.value()], [omega.std_dev()], None).map(|p| p.output)
}

fn alpha_g(family: Family, w: f64, tr: f64, hi: bool) -> (f64, [f64; 2]) {
    let (m, dm) = m_poly(family, w, hi);
    let st = libm::sqrt(tr);
    let s = 1.0 + m * (1.0 - st);
    (s * s, [2.0 * s * (1.0 - st) * dm, -s * m / st])
}

/// `alpha` with standard deviations; the inputs are `[omega, tr]`, the gradient is
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
/// `[d/domega, d/dtr]`.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::alpha_propagate};
/// let p = alpha_propagate(Family::Pr, [0.2_f64, 0.8], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient[1] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`alpha`]; no separate source.
pub fn alpha_propagate<T: Float>(
    family: Family,
    x: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let inp = prepare(["omega", "tr"], &x, &std_dev, corr)?;
    let v = alpha(family, x[0], x[1])?;
    let (w, tr) = (inp.x[0], inp.x[1]);
    let f = |hi: bool, w: f64| alpha_g(family, w, tr, hi);
    let seam = omega_seam(family, w, inp.u[0], &f);
    assemble(
        v,
        &inp,
        f(w > PR78_SWITCH, w).1,
        [LIM_OMEGA, Lim::positive("tr")],
        seam,
    )
}

/// `alpha` for a measured `omega` and a measured `tr`.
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
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::alpha_u, uncertain::Measured};
/// let a = alpha_u(Family::Pr, Measured::exact(0.2_f64), Measured::exact(1.0)).unwrap();
/// assert_eq!((a.value, a.std_dev), (1.0, 0.0));
/// ```
///
/// # See also
///
/// The plain function `alpha` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`alpha`]; no separate source.
pub fn alpha_u<T: Float>(
    family: Family,
    omega: Measured<T>,
    tr: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    alpha_propagate(
        family,
        [omega.value(), tr.value()],
        [omega.std_dev(), tr.std_dev()],
        None,
    )
    .map(|p| p.output)
}

const NAMES_A: [&str; 4] = ["tc", "pc", "omega", "t"];

fn comp_lims() -> [Lim; 4] {
    [
        Lim::positive("tc"),
        Lim::positive("pc"),
        LIM_OMEGA,
        Lim::positive("t"),
    ]
}

fn pure_a_g(family: Family, x: [f64; 4], hi: bool) -> (f64, [f64; 4]) {
    let [tc, pc, w, t] = x;
    let rtc = gas::<f64>() * tc;
    let ac = omega_a::<f64>(family) * rtc * rtc / pc;
    let tr = t / tc;
    let st = libm::sqrt(tr);
    let (m, dm) = m_poly(family, w, hi);
    let s = 1.0 + m * (1.0 - st);
    let val = ac * s * s;
    let ds = -m / (2.0 * st);
    (
        val,
        [
            2.0 * ac / tc * s * s + ac * 2.0 * s * ds * (-tr / tc),
            -val / pc,
            ac * 2.0 * s * (1.0 - st) * dm,
            ac * 2.0 * s * ds / tc,
        ],
    )
}

fn pure_da_dt_g(family: Family, x: [f64; 4], hi: bool) -> (f64, [f64; 4]) {
    let [tc, pc, w, t] = x;
    let rtc = gas::<f64>() * tc;
    let ac = omega_a::<f64>(family) * rtc * rtc / pc;
    let st = libm::sqrt(t / tc);
    let rt = libm::sqrt(tc * t);
    let (m, dm) = m_poly(family, w, hi);
    let s = 1.0 + m * (1.0 - st);
    let d = -ac * m * s / rt;
    let s_tc = m * t / (2.0 * st * tc * tc);
    (
        d,
        [
            1.5 * d / tc + (-ac * m / rt) * s_tc,
            -d / pc,
            -ac / rt * (dm * s + m * dm * (1.0 - st)),
            -d / (2.0 * t) + ac * m * m / (2.0 * tc * t),
        ],
    )
}

type PureGrad = fn(Family, [f64; 4], bool) -> (f64, [f64; 4]);

fn pure_prop<T: Float>(
    family: Family,
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
    plain: fn(Family, &Component<T>, T) -> Result<T, Error>,
    g: PureGrad,
) -> Result<Propagated<T, 4>, UncertainError> {
    let inp = prepare(NAMES_A, &x, &std_dev, corr)?;
    let comp = Component {
        tc: x[0],
        pc: x[1],
        omega: x[2],
    };
    let v = plain(family, &comp, x[3])?;
    let xs = inp.x;
    let f = |hi: bool, w: f64| g(family, [xs[0], xs[1], w, xs[3]], hi);
    let seam = omega_seam(family, xs[2], inp.u[2], &f);
    assemble(v, &inp, f(xs[2] > PR78_SWITCH, xs[2]).1, comp_lims(), seam)
}

/// `pure_a` with standard deviations; the inputs and the gradient are `[tc, pc, omega, t]`.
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
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::pure_a_propagate};
/// let p = pure_a_propagate(Family::Pr, [300.0_f64, 5e6, 0.1, 250.0], [1.0, 1e4, 0.01, 1.0], None);
/// assert!(p.unwrap().gradient[1] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_a` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`pure_a`]; no separate source.
pub fn pure_a_propagate<T: Float>(
    family: Family,
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    pure_prop(family, x, std_dev, corr, pure_a::<T>, pure_a_g)
}

/// `pure_da_dt` with standard deviations; the inputs and the gradient are
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
/// `[tc, pc, omega, t]`.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::pure_da_dt_propagate};
/// let p = pure_da_dt_propagate(Family::Srk, [300.0_f64, 5e6, 0.1, 250.0], [1.0; 4], None);
/// assert!(p.unwrap().output.value < 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_da_dt` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`pure_da_dt`]; no separate source.
pub fn pure_da_dt_propagate<T: Float>(
    family: Family,
    x: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    pure_prop(family, x, std_dev, corr, pure_da_dt::<T>, pure_da_dt_g)
}

/// `pure_a` for a measured critical temperature, critical pressure, acentric factor and
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
/// temperature.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::pure_a_u, uncertain::Measured};
/// let e = Measured::exact;
/// let a = pure_a_u(Family::Pr, e(300.0_f64), e(5e6), e(0.1), e(300.0)).unwrap();
/// assert_eq!(a.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_a` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`pure_a`]; no separate source.
pub fn pure_a_u<T: Float>(
    family: Family,
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, u) = split4(tc, pc, omega, t);
    pure_a_propagate(family, x, u, None).map(|p| p.output)
}

/// `pure_da_dt` for a measured critical temperature, critical pressure, acentric factor and
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
/// Pass measured numbers in the order of the plain function.
/// temperature.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::pure_da_dt_u, uncertain::Measured};
/// let e = Measured::exact;
/// let d = pure_da_dt_u(Family::Srk, e(300.0_f64), e(5e6), e(0.1), e(250.0)).unwrap();
/// assert_eq!(d.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_da_dt` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`pure_da_dt`]; no separate source.
pub fn pure_da_dt_u<T: Float>(
    family: Family,
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, u) = split4(tc, pc, omega, t);
    pure_da_dt_propagate(family, x, u, None).map(|p| p.output)
}

fn split4<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    d: Measured<T>,
) -> ([T; 4], [T; 4]) {
    (
        [a.value(), b.value(), c.value(), d.value()],
        [a.std_dev(), b.std_dev(), c.std_dev(), d.std_dev()],
    )
}

/// `pure_b` with standard deviations; the inputs are `[tc, pc, omega]`, the gradient is
/// `[db/dtc, db/dpc, 0]` (the co-volume does not depend on `omega`, which is only checked).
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
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::pure_b_propagate};
/// let p = pure_b_propagate(Family::Pr, [300.0_f64, 5e6, 0.1], [1.0, 1e4, 0.0], None).unwrap();
/// assert!(p.gradient[1] < 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_b` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`pure_b`]; no separate source.
pub fn pure_b_propagate<T: Float>(
    family: Family,
    x: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = || {
        pure_b(
            family,
            &Component {
                tc: x[0],
                pc: x[1],
                omega: x[2],
            },
        )
    };
    smooth(
        ["tc", "pc", "omega"],
        [Lim::positive("tc"), Lim::positive("pc"), LIM_OMEGA],
        &x,
        &std_dev,
        corr,
        plain,
        |[tc, pc, _]| D::c(omega_b::<f64>(family) * gas::<f64>()) * tc / pc,
    )
}

/// `pure_b` for a measured critical temperature, critical pressure and acentric factor.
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
/// As [`m_factor_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Family, eos::pure_b_u, uncertain::Measured};
/// let e = Measured::exact;
/// let b = pure_b_u(Family::Pr, e(300.0_f64), e(5e6), e(0.1)).unwrap();
/// assert_eq!(b.std_dev, 0.0);
/// ```
///
/// # See also
///
/// The plain function `pure_b` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as [`pure_b`]; no separate source.
pub fn pure_b_u<T: Float>(
    family: Family,
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let x = [tc.value(), pc.value(), omega.value()];
    let u = [tc.std_dev(), pc.std_dev(), omega.std_dev()];
    pure_b_propagate(family, x, u, None).map(|p| p.output)
}

#[cfg(test)]
mod tests {
    use super::{Family, Reduced, m_of};
    use crate::float::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn deltas_and_their_difference() {
        for f in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
            let (d1, d2) = f.deltas::<f64>();
            assert!(((d1 - d2) - f.delta_diff::<f64>()).abs() <= 4.0 * f64::EPSILON);
        }
        let (d1, d2) = Family::Pr.deltas::<f64>();
        assert!((d1 * d2 + 1.0).abs() <= 4.0 * f64::EPSILON);
    }

    #[test]
    fn pr78_switches_above_0_491() {
        assert!(same(
            m_of(Family::Pr78, 0.491_f64),
            m_of(Family::Pr, 0.491_f64)
        ));
        let w = 0.8_f64;
        assert!(m_of(Family::Pr78, w) > m_of(Family::Pr, w));
    }

    #[test]
    fn reduced_terms() {
        let r = Reduced {
            a: 0.4_f32,
            b: 0.01,
        };
        let z = 0.9_f32;
        let plain = Float::ln(z - 0.01);
        assert!((r.ln_z_minus_b(z) - plain).abs() <= 4.0 * f32::EPSILON);
        let l = r.log_term(Family::Pr, z);
        let (d1, d2) = Family::Pr.deltas::<f32>();
        let want = Float::ln((z + d1 * 0.01) / (z + d2 * 0.01)) / (d1 - d2);
        assert!((l - want).abs() <= 512.0 * f32::EPSILON * want);
    }
}
