//! Pressure/enthalpy and pressure/entropy flashes with caller ideal-gas heat capacities.
//!
//! Derivation (no source text read): integrate `Cp_i(T) = sum a_k T^k` to obtain
//! `h_i = h_ref + sum a_k (T^(k+1)-Tr^(k+1))/(k+1)` and
//! `s_i = s_ref + a_0 ln(T/Tr) + sum_(k>=1) a_k (T^k-Tr^k)/k`.
//! An ideal mixture has `h = sum q_i h_i` and
//! `s = sum q_i [s_i - R ln(q_i P/Pr_i)]`; zero fractions contribute zero.
//! Add the existing residual property at each phase root. The total property is
//! `(1-v) property_liquid + v property_vapor`. Bisection in temperature inverts
//! this equation. For a single active component at saturation, temperature is fixed
//! and `v = (target-property_liquid)/(property_vapor-property_liquid)` instead.
//!
//! The method introduces no fitted constants. Factors in stop rules count machine
//! epsilons, not physical parameters. Mixtures inherit the phase selection and
//! convergence limits of `pt_flash`; no additional stability search is performed.

use crate::eos::gas;
use crate::error::{check_finite, check_fractions, check_min_len, check_positive, value};
use crate::fugacity::saturation_temperature;
use crate::{
    Error, FLASH_WORK, Flash, FlashPhase, Float, Mixture, Phase, mixture_params, pt_flash,
    residual_enthalpy, residual_entropy, z_phase,
};

/// One component's caller-supplied ideal-gas caloric reference.
#[derive(Clone, Copy, Debug)]
pub struct IdealGasCp<'a, T> {
    /// Nonempty finite coefficients: `Cp(T) = sum coefficients[k] T^k`,
    /// in J/(mol K^(k+1)). The caller ensures physical validity over the range.
    pub coefficients: &'a [T],
    /// Positive finite reference temperature in K.
    pub t_ref: T,
    /// Positive finite reference pressure in Pa.
    pub p_ref: T,
    /// Finite reference molar enthalpy in J/mol.
    pub h_ref: T,
    /// Finite reference molar entropy in J/(mol K).
    pub s_ref: T,
}

/// Pressure, caloric target and closed temperature search interval.
#[derive(Clone, Copy, Debug)]
pub struct EnergyFlashInput<T> {
    /// Finite positive pressure in Pa.
    pub p: T,
    /// Finite molar enthalpy in J/mol (PH) or entropy in J/(mol K) (PS).
    pub target: T,
    /// Finite positive lower temperature in K.
    pub t_min: T,
    /// Finite upper temperature in K, strictly greater than `t_min`.
    pub t_max: T,
}

/// Temperature and equilibrium phase result; compositions are written to caller slices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnergyFlash<T> {
    /// Temperature in K.
    pub t: T,
    /// Phase split and compressibility factors at `(t, p)`.
    pub flash: Flash<T>,
}

#[derive(Clone, Copy)]
enum Property {
    Enthalpy,
    Entropy,
}

impl<T: Float> IdealGasCp<'_, T> {
    fn check(&self) -> Result<(), Error> {
        if self.coefficients.is_empty() || self.coefficients.iter().any(|a| !a.is_finite()) {
            return Err(Error::InvalidInput {
                name: "coefficients",
                reason: "need nonempty finite coefficients",
            });
        }
        check_positive("t_ref", self.t_ref)?;
        check_positive("p_ref", self.p_ref)?;
        check_finite("h_ref", self.h_ref)?;
        check_finite("s_ref", self.s_ref)
    }

    fn caloric(&self, t: T, property: Property) -> Result<T, Error> {
        let mut h = self.h_ref;
        let mut s = self.s_ref;
        let mut tp = T::ONE;
        let mut rp = T::ONE;
        let mut order = T::ZERO;
        for &a in self.coefficients {
            let next_t = tp * t;
            let next_r = rp * self.t_ref;
            h = h + a * (next_t - next_r) / (order + T::ONE);
            s = s + a * if order == T::ZERO {
                t.ln() - self.t_ref.ln()
            } else {
                (tp - rp) / order
            };
            tp = next_t;
            rp = next_r;
            order = order + T::ONE;
        }
        value(match property {
            Property::Enthalpy => h,
            Property::Entropy => s,
        })
    }
}

struct Solver<'a, 'b, T> {
    mix: &'a Mixture<'b, T>,
    z: &'a [T],
    ideal: &'a [IdealGasCp<'a, T>],
    input: EnergyFlashInput<T>,
    property: Property,
}

impl<T: Float> Solver<'_, '_, T> {
    fn phase_property(&self, q: &[T], t: T, root: T, work: &mut [T]) -> Result<T, Error> {
        let sum = q.iter().copied().fold(T::ZERO, |a, b| a + b);
        let mut total = match self.property {
            Property::Enthalpy => residual_enthalpy(self.mix, q, t, self.input.p, root, work)?,
            Property::Entropy => residual_entropy(self.mix, q, t, self.input.p, root, work)?,
        };
        for (&amount, cp) in q.iter().zip(self.ideal) {
            if amount > T::ZERO {
                let fraction = amount / sum;
                let mut term = cp.caloric(t, self.property)?;
                if matches!(self.property, Property::Entropy) {
                    term = term - gas::<T>() * (fraction.ln() + self.input.p.ln() - cp.p_ref.ln());
                }
                total = total + fraction * term;
            }
        }
        value(total)
    }

    fn state(
        &self,
        t: T,
        work: &mut [T],
        x: &mut [T],
        y: &mut [T],
    ) -> Result<(T, Flash<T>), Error> {
        let flash = pt_flash(self.mix, self.z, t, self.input.p, work, x, y)?;
        let liquid = self.phase_property(x, t, flash.z_liquid, work)?;
        let total = if flash.phase == FlashPhase::TwoPhase {
            let vapor = self.phase_property(y, t, flash.z_vapor, work)?;
            (T::ONE - flash.v) * liquid + flash.v * vapor
        } else {
            liquid
        };
        Ok((value(total)?, flash))
    }

    fn dome(
        &self,
        work: &mut [T],
        x: &mut [T],
        y: &mut [T],
    ) -> Result<Option<EnergyFlash<T>>, Error> {
        let mut active = self
            .z
            .iter()
            .zip(self.mix.components())
            .filter(|(zi, _)| **zi > T::ZERO);
        let Some((_, comp)) = active.next() else {
            return Ok(None);
        };
        if active.next().is_some() || self.input.p >= comp.pc {
            return Ok(None);
        }
        let t = saturation_temperature(self.mix.family(), comp, self.input.p)?;
        if t < self.input.t_min || t > self.input.t_max {
            return Ok(None);
        }
        let reduced = mixture_params(self.mix, self.z, t, work)?.reduced(t, self.input.p);
        let zl = z_phase(self.mix.family(), reduced.a, reduced.b, Phase::Liquid)?;
        let zv = z_phase(self.mix.family(), reduced.a, reduced.b, Phase::Vapor)?;
        let sum = check_fractions("z", self.z, self.mix.count())?;
        for ((xi, yi), &zi) in x.iter_mut().zip(y.iter_mut()).zip(self.z) {
            *xi = zi / sum;
            *yi = *xi;
        }
        let liquid = self.phase_property(x, t, zl, work)?;
        let vapor = self.phase_property(y, t, zv, work)?;
        let fraction = (self.input.target - liquid) / (vapor - liquid);
        let tolerance =
            T::from_f64(64.0) * T::EPSILON * (self.input.target.abs() + liquid.abs() + vapor.abs())
                / (vapor - liquid).abs();
        if !(fraction >= -tolerance && fraction <= T::ONE + tolerance) {
            return Ok(None);
        }
        let v = if fraction < T::ZERO {
            T::ZERO
        } else if fraction > T::ONE {
            T::ONE
        } else {
            fraction
        };
        Ok(Some(EnergyFlash {
            t,
            flash: Flash {
                phase: FlashPhase::TwoPhase,
                v,
                z_liquid: zl,
                z_vapor: zv,
                iterations: 0,
            },
        }))
    }

    fn solve(&self, work: &mut [T], x: &mut [T], y: &mut [T]) -> Result<EnergyFlash<T>, Error> {
        if let Some(result) = self.dome(work, x, y)? {
            return Ok(result);
        }
        let mut lo = self.input.t_min;
        let mut hi = self.input.t_max;
        let (left, fl) = self.state(lo, work, x, y)?;
        let mut rlo = left - self.input.target;
        if rlo == T::ZERO {
            return Ok(EnergyFlash { t: lo, flash: fl });
        }
        let (right, fr) = self.state(hi, work, x, y)?;
        let rhi = right - self.input.target;
        if rhi == T::ZERO {
            return Ok(EnergyFlash { t: hi, flash: fr });
        }
        if (rlo > T::ZERO) == (rhi > T::ZERO) {
            return Err(Error::NoValue {
                reason: "caloric target is not bracketed in the temperature range",
            });
        }
        for _ in 0..128 {
            let t = lo + (hi - lo) * T::HALF;
            let (total, flash) = self.state(t, work, x, y)?;
            let residual = total - self.input.target;
            let reference = match self.property {
                Property::Enthalpy => gas::<T>() * t,
                Property::Entropy => gas::<T>(),
            };
            let scale = self.input.target.abs() + reference;
            if residual.abs() <= T::from_f64(64.0) * T::EPSILON * scale {
                return Ok(EnergyFlash { t, flash });
            }
            if t == lo || t == hi {
                break;
            }
            if (residual > T::ZERO) == (rlo > T::ZERO) {
                lo = t;
                rlo = residual;
            } else {
                hi = t;
            }
        }
        Err(Error::NoConvergence {
            reason: "caloric flash exceeded temperature resolution or 128 steps",
        })
    }
}

fn run<T: Float>(
    solver: &Solver<'_, '_, T>,
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<EnergyFlash<T>, Error> {
    let n = solver.mix.count();
    check_fractions("z", solver.z, n)?;
    if solver.ideal.len() != n {
        return Err(Error::InvalidInput {
            name: "ideal",
            reason: "need one caloric model per component",
        });
    }
    for cp in solver.ideal {
        cp.check()?;
    }
    check_positive("p", solver.input.p)?;
    check_finite("target", solver.input.target)?;
    check_positive("t_min", solver.input.t_min)?;
    check_positive("t_max", solver.input.t_max)?;
    if solver.input.t_max <= solver.input.t_min {
        return Err(Error::InvalidInput {
            name: "t_max",
            reason: "must exceed t_min",
        });
    }
    check_min_len("work", work.len(), FLASH_WORK * n)?;
    check_min_len("x", x.len(), n)?;
    check_min_len("y", y.len(), n)?;
    let (x, _) = x.split_at_mut(n);
    let (y, _) = y.split_at_mut(n);
    mixture_params(solver.mix, solver.z, solver.input.t_min, work)?;
    mixture_params(solver.mix, solver.z, solver.input.t_max, work)?;
    solver.solve(work, x, y)
}

/// Finds temperature in K and phase split at pressure and molar enthalpy in J/mol.
/// # Usage
/// Supply normalized or unnormalized feed amounts, one ideal-gas model per component,
/// a finite target, positive pressure (Pa), and `0 < t_min < t_max` (K).
/// `work` needs `FLASH_WORK * n` entries; `x` and `y` need `n` entries each.
/// The caller ensures the heat-capacity model is valid over the entire interval.
/// # Errors
/// `InvalidInput` names invalid feed, caloric model fields, pressure, target, bounds
/// or short slices. EOS errors pass through. `NoValue` means an unbracketed target
/// or overflow. `NoConvergence` means temperature resolution or iteration limits
/// were reached. Nonmonotonic caloric models can have unbracketed or multiple roots;
/// the method returns one bracketed root, without a uniqueness guarantee.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::flash_energy::{ph_flash, EnergyFlashInput, IdealGasCp};
/// let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &comps, &[])?;
/// let cp = [IdealGasCp { coefficients: &[30.0], t_ref: 300.0, p_ref: 1e5,
///     h_ref: 0.0, s_ref: 0.0 }];
/// let input = EnergyFlashInput { p: 1e5, target: 0.0, t_min: 250.0, t_max: 400.0 };
/// let result = ph_flash(&mix, &[1.0], &cp, input,
///     &mut [0.0; 6], &mut [0.0], &mut [0.0])?;
/// assert!(result.t > 300.0);
/// # Ok::<(), ricemath_cubic_eos::Error>(())
/// ```
/// # See also
/// [`ps_flash`] uses entropy; [`pt_flash`] uses temperature directly.
///
/// Further reading: [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy).
///
/// # References
///
/// Method: `docs/methods/flash_energy.md#ph_flash`.
/// - This crate derives the method; see the method page.
pub fn ph_flash<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    ideal: &[IdealGasCp<'_, T>],
    input: EnergyFlashInput<T>,
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<EnergyFlash<T>, Error> {
    run(
        &Solver {
            mix,
            z,
            ideal,
            input,
            property: Property::Enthalpy,
        },
        work,
        x,
        y,
    )
}

/// Finds temperature in K and phase split at pressure and molar entropy in J/(mol K).
/// # Usage
/// Call with the same inputs and scratch sizes as [`ph_flash`], but put the entropy
/// target in `input.target`. Ideal mixture entropy includes `-R sum q_i ln q_i`.
/// # Errors
/// The same validation, bracketing, overflow and convergence errors as [`ph_flash`].
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::flash_energy::{ps_flash, EnergyFlashInput, IdealGasCp};
/// let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &comps, &[])?;
/// let cp = [IdealGasCp { coefficients: &[30.0], t_ref: 300.0, p_ref: 1e5,
///     h_ref: 0.0, s_ref: 0.0 }];
/// let result = ps_flash(&mix, &[1.0], &cp,
///     EnergyFlashInput { p: 1e5, target: 0.0, t_min: 250.0, t_max: 400.0 },
///     &mut [0.0; 6], &mut [0.0], &mut [0.0])?;
/// assert!(result.t > 300.0);
/// # Ok::<(), ricemath_cubic_eos::Error>(())
/// ```
/// # See also
/// [`ph_flash`] uses enthalpy; [`residual_entropy`] is the EOS departure alone.
///
/// Further reading: [Enthalpy](https://en.wikipedia.org/wiki/Enthalpy).
///
/// # References
///
/// Method: `docs/methods/flash_energy.md#ps_flash`.
/// - This crate derives the method; see the method page.
pub fn ps_flash<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    ideal: &[IdealGasCp<'_, T>],
    input: EnergyFlashInput<T>,
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<EnergyFlash<T>, Error> {
    run(
        &Solver {
            mix,
            z,
            ideal,
            input,
            property: Property::Entropy,
        },
        work,
        x,
        y,
    )
}

#[rustfmt::skip]
#[path = "generated/flash_energy.rs"]
mod forms;
pub use forms::*;
