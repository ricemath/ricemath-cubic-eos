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

use crate::error::{Error, check_positive, value};
use crate::float::Float;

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
