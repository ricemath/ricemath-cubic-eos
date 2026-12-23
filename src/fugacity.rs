//! The fugacity coefficients of the components of a mixture at a given root `Z`.
//!
//! Status: implemented. Row `FUGACITY-COEFFICIENTS` writes this module and its test file
//! `tests/fugacity.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). `x` mole fractions (used as `x_i / sum(x)`), `t` in
//! K, `p` in Pa, `z` the compressibility factor of the phase (a root from
//! `crate::roots::z_phase`, or any `z > B`). `work` needs `crate::MIX_WORK * n` entries, `out`
//! at least `n`; `out[i] = ln phi_i`.
//!
//! ```text
//! pub fn ln_phi<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T, z: T, work: &mut [T], out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/fugacity.yaml` | `ln_phi` | `ln_phi (family, case, t, p, z, i)`: `out[i]` |
//!
//! Input rules (checked first, in the order of the signature): `x` by
//! `crate::error::check_fractions("x", x, n)`; `t`, `p`, `z` finite and `> 0`
//! (`check_positive`); `work` and `out` long enough (`check_min_len`, names `work`, `out`).
//! Then `crate::mixing::mixture_params` (its errors pass on); then `z > B` (else
//! `InvalidInput` `z`).
//!
//! Method (the derivative form of `d(n A_res / RT)/dn_i - ln Z`, valid for any `Z > B`; keep
//! it and its order of operations: the tolerance factors of the fixture rows were measured for
//! it with a float mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! params = mixture_params(mix, x, t, work);  r = params.reduced(t, p)   (A = r.a, B = r.b)
//! (d1, d2) = family.deltas();  L = r.log_term(family, z);  lzb = r.ln_z_minus_b(z)
//! q = B / (z - B) - (A z) / ((z + d1 B) (z + d2 B))
//! ab = A / B
//! for each i:  bi = pure_b(family, comp_i) / params.b
//!              out[i] = (bi q - lzb) - ab ((2 work[2n + i]) / params.a - bi) L
//! ```
//!
//! On a root of the cubic `q = Z - 1`, and the form is the classic closed form. The terms
//! `r.ln_z_minus_b` and `r.log_term` keep the relative accuracy near the ideal gas (small
//! `B`); the plain `ln(Z - B)` and `ln((Z + d1 B)/(Z + d2 B))` fail the fixture rows at
//! low pressure.

use crate::eos::pure_b;
use crate::error::{Error, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::mixing::{MIX_WORK, Mixture, mixture_params};

/// Writes the logarithms of the mixture fugacity coefficients at any `z > B`.
///
/// Uses the derivative form with `q` and the stable logarithms defined in the module doc;
/// on a cubic root this equals the classic closed form with `q = Z - 1`.
///
/// # Usage
///
/// Use this for dimensionless `ln phi_i` at a specified phase compressibility `z`;
/// use [`crate::pt_flash`] to solve for equilibrium phases instead.
/// `x` has exactly `n` finite nonnegative amounts with finite positive sum, normalized here.
/// `t` (K), `p` (Pa), and dimensionless `z` are finite and positive; `z > B`.
/// Each component's alpha root factor must be positive. Work needs `MIX_WORK * n`
/// entries and `out` needs `n`; only its first `n` entries receive natural logarithms.
/// Use [`crate::z_phase`] for a root of this same state; do not pass molar volume as `z`.
/// These are log coefficients, not fugacities or their exponentials.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `x` unless it has `n` finite, nonnegative entries with a
/// finite positive sum; for `t`, `p`, `z` unless finite and positive; for short `work` or
/// `out` (checked in that order). Errors from [`mixture_params`] pass through, including
/// an invalid alpha root factor (`t`). Then `z <= B` gives an invalid `z`.
/// [`Error::NoValue`] when a computed mixture parameter or coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, MIX_WORK, Mixture, Phase};
/// use ricemath_cubic_eos::{ln_phi, mixture_params, z_phase};
/// let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
/// let mut work = [0.0; MIX_WORK];
/// let mut out = [0.0_f64];
/// let r = mixture_params(&mix, &[1.0], 300.0, &mut work).unwrap().reduced(300.0, 1e5);
/// let z = z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
/// ln_phi(&mix, &[1.0], 300.0, 1e5, z, &mut work, &mut out).unwrap();
/// assert!(out[0].is_finite() && out[0] < 0.0);
/// ```
///
/// # See also
///
/// [`crate::z_phase`] selects a cubic root at the same state;
/// [`mixture_params`] computes the mixture parameters used here;
/// [`crate::pt_flash`] solves for equilibrium phase compositions;
/// [`crate::ln_phi_shift`] gives the additive volume-translation correction.
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn ln_phi<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
    out: &mut [T],
) -> Result<(), Error> {
    let n = mix.count();
    check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_positive("z", z)?;
    check_min_len("work", work.len(), MIX_WORK * n)?;
    check_min_len("out", out.len(), n)?;
    let params = mixture_params(mix, x, t, work)?;
    let r = params.reduced(t, p);
    if z <= r.b {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be greater than B",
        });
    }
    let family = mix.family();
    let (d1, d2) = family.deltas::<T>();
    let l = r.log_term(family, z);
    let lzb = r.ln_z_minus_b(z);
    let q = r.b / (z - r.b) - (r.a * z) / ((z + d1 * r.b) * (z + d2 * r.b));
    let ab = r.a / r.b;
    let (_, sxa) = work.split_at_mut(2 * n);
    for ((comp, &sxa_i), dest) in mix.components().iter().zip(sxa.iter()).zip(out.iter_mut()) {
        let bi = pure_b(family, comp)? / params.b;
        *dest = value((bi * q - lzb) - ab * ((T::TWO * sxa_i) / params.a - bi) * l)?;
    }
    Ok(())
}

fn stable_phi<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    work: &mut [T],
    out: &mut [T],
) -> Result<(), Error> {
    let r = mixture_params(mix, x, t, work)?.reduced(t, p);
    let root = crate::roots::z_phase(mix.family(), r.a, r.b, crate::eos::Phase::Stable)?;
    ln_phi(mix, x, t, p, root, work, out)
}

fn feed_potential<T: Float>(z: &[T], sum: T, d: &mut [T]) {
    for (&zi, di) in z.iter().zip(d) {
        *di = if zi > T::ZERO {
            (zi / sum).ln() + *di
        } else {
            T::ZERO
        };
    }
}

/// Returns the tangent-plane distance of normalized trial `w` from normalized feed `z`.
///
/// Both phases use the root with least residual Gibbs energy. Zero trial fractions
/// contribute zero; a positive trial fraction absent from the feed gives `NoValue`.
/// Temperature is in K, pressure in Pa. Scratch needs `5 * n` entries.
///
/// # Usage
///
/// Evaluate a chosen trial composition against a feed at fixed temperature and pressure.
/// Supply nonnegative feed and trial amounts; both are normalized internally.
/// Provide at least five scratch entries per component.
///
/// # Errors
/// `InvalidInput` names invalid `z`, `w`, `t`, `p`, or short `work`, in that order.
/// Mixture errors pass through. `NoValue` reports a nonfinite distance or missing root.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::fugacity::tangent_plane_distance;
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let m = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// assert_eq!(tangent_plane_distance(&m, &[1.0], &[2.0], 300.0, 1e5,
///     &mut [0.0; 5]).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`stability_test`] searches Wilson trials; [`ln_phi`] evaluates fugacity coefficients.
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn tangent_plane_distance<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    w: &[T],
    t: T,
    p: T,
    work: &mut [T],
) -> Result<T, Error> {
    let n = mix.count();
    let sz = check_fractions("z", z, n)?;
    let sw = check_fractions("w", w, n)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_min_len("work", work.len(), 5 * n)?;
    let (scratch, rest) = work.split_at_mut(3 * n);
    let (d, phi) = rest.split_at_mut(n);
    stable_phi(mix, z, t, p, scratch, d)?;
    feed_potential(z, sz, d);
    stable_phi(mix, w, t, p, scratch, phi)?;
    let mut distance = T::ZERO;
    for (((&wi, &zi), &di), &lp) in w.iter().zip(z).zip(d.iter()).zip(phi.iter()) {
        if wi > T::ZERO {
            if zi <= T::ZERO {
                return Err(Error::NoValue {
                    reason: "trial outside feed support",
                });
            }
            let x = wi / sw;
            distance = distance + x * (x.ln() + lp - di);
        }
    }
    value(distance)
}

fn stability_trial<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    d: &[T],
    t: T,
    p: T,
    work: &mut [T],
) -> Result<T, Error> {
    let n = mix.count();
    let (scratch, rest) = work.split_at_mut(3 * n);
    let (amount, phi) = rest.split_at_mut(n);
    let tol = T::from_f64(if T::MANTISSA_DIGITS == 53 {
        1e-10
    } else {
        1e-5
    });
    for _ in 0..500 {
        stable_phi(mix, amount, t, p, scratch, phi)?;
        let mut delta = T::ZERO;
        for (((wi, &di), &lp), &zi) in amount.iter_mut().zip(d).zip(phi.iter()).zip(z) {
            if zi > T::ZERO {
                let next = di - lp;
                let change = (next - wi.ln()).abs();
                if change > delta {
                    delta = change;
                }
                *wi = value(next.exp())?;
                if *wi <= T::ZERO {
                    return Err(Error::NoValue {
                        reason: "trial amount underflow",
                    });
                }
            }
        }
        if delta <= tol {
            stable_phi(mix, amount, t, p, scratch, phi)?;
            let sz = z.iter().fold(T::ZERO, |s, &v| s + v);
            let mut trivial = T::ZERO;
            let mut tm = T::ONE;
            for (((&wi, &zi), &di), &lp) in amount.iter().zip(z).zip(d).zip(phi.iter()) {
                if zi > T::ZERO {
                    let ratio = (wi / (zi / sz)).ln();
                    trivial = trivial + ratio * ratio;
                    tm = tm + wi * (wi.ln() + lp - di - T::ONE);
                }
            }
            return if trivial < T::from_f64(1e-6) {
                Ok(T::ZERO)
            } else {
                value(tm)
            };
        }
    }
    Err(Error::NoConvergence {
        reason: "stability trial exceeded 500 steps",
    })
}

/// Returns the smaller modified tangent-plane distance from two Wilson trials.
///
/// Trials start at `z K` and `z / K`; substitution updates `ln W = d - ln phi`.
/// Stops at maximum log change `1e-10` (f64) or `1e-5` (f32), within 500 steps.
/// A feed fixed point has squared log-ratio norm below `1e-6` and returns zero.
/// Negative results indicate instability. `out` receives its normalized trial, or
/// normalized feed for a trivial trial. Scratch needs `6 * n` entries, output `n`.
///
/// # Usage
///
/// Screen a feed at fixed temperature and pressure for a negative trial distance.
/// Supply nonnegative feed amounts, six scratch entries per component, and an
/// output slice with one entry per component for the selected normalized trial.
///
/// # Errors
/// `InvalidInput` names invalid `z`, `t`, `p`, short `work`, or short `out`, in order.
/// Mixture errors pass through; `NoValue` reports nonfinite or underflowed amounts
/// or missing roots; `NoConvergence` reports a trial exceeding 500 steps.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::fugacity::stability_test;
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let m = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// assert_eq!(stability_test(&m, &[1.0], 300.0, 1e5,
///     &mut [0.0; 6], &mut [0.0]).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`tangent_plane_distance`] evaluates a specified trial;
/// [`crate::flash::pt_flash`] computes a phase split.
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn stability_test<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    p: T,
    work: &mut [T],
    out: &mut [T],
) -> Result<T, Error> {
    let n = mix.count();
    let sz = check_fractions("z", z, n)?;
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_min_len("work", work.len(), 6 * n)?;
    check_min_len("out", out.len(), n)?;
    let (d, trial) = work.split_at_mut(n);
    let (scratch, _) = trial.split_at_mut(3 * n);
    stable_phi(mix, z, t, p, scratch, d)?;
    feed_potential(z, sz, d);
    let mut best = T::MAX;
    for vapor in [true, false] {
        let (_, rest) = trial.split_at_mut(3 * n);
        let (amount, _) = rest.split_at_mut(n);
        for ((wi, &zi), comp) in amount.iter_mut().zip(z).zip(mix.components()) {
            let k = crate::wilson::wilson_k(comp, t, p)?;
            *wi = value(if vapor { (zi / sz) * k } else { (zi / sz) / k })?;
        }
        let tm = stability_trial(mix, z, d, t, p, trial)?;
        if tm < best {
            best = tm;
            let (_, rest) = trial.split_at_mut(3 * n);
            let (amount, _) = rest.split_at_mut(n);
            let sum = amount.iter().fold(T::ZERO, |s, &v| s + v);
            for ((dest, &wi), &zi) in out.iter_mut().zip(amount.iter()).zip(z) {
                *dest = if tm == T::ZERO { zi / sz } else { wi / sum };
            }
        }
    }
    Ok(best)
}

/// Returns pure-component saturation pressure in Pa from equal liquid and vapor fugacities.
///
/// # Usage
/// Supply a component and a finite positive subcritical temperature in K.
/// Newton steps in ln pressure use derivative `Z_L - Z_V`, with a bisection guard.
/// # Errors
/// `InvalidInput` names invalid `tc`, `pc`, `omega`, then `t`.
/// `NoValue` reports `t >= tc` or unrepresentable parameters; `NoConvergence`
/// reports failure to find distinct phases and converge within 100 steps.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, fugacity::saturation_pressure};
/// let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
/// assert!(saturation_pressure(Family::Pr, &c, 140.0).unwrap() < c.pc);
/// ```
/// # See also
/// [`saturation_temperature`] inverts pressure; [`saturation_z`] gives both phase roots.
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn saturation_pressure<T: Float>(
    family: crate::eos::Family,
    comp: &crate::eos::Component<T>,
    t: T,
) -> Result<T, Error> {
    use crate::eos::{Reduced, gas, omega_b, pure_a};
    crate::eos::check_component(comp)?;
    check_positive("t", t)?;
    if t >= comp.tc {
        return Err(Error::NoValue {
            reason: "saturation requires t < tc",
        });
    }
    let a = pure_a(family, comp, t)?;
    let b = pure_b(family, comp)?;
    let rt = gas::<T>() * t;
    let ob = omega_b::<T>(family);
    let (d1, d2) = family.deltas::<T>();
    let xc = (T::ONE - (d1 + d2 - T::ONE) * ob) / (T::from_f64(3.0) * ob);
    let mut hi = comp.pc.ln();
    let mut lo = hi - T::MAX.ln() * T::HALF;
    let mut lp = crate::wilson::wilson_pressure(comp, t)?.ln();
    if !lp.is_finite() || lp <= lo || lp >= hi {
        lp = (lo + hi) * T::HALF;
    }
    for _ in 0..100 {
        let p = lp.exp();
        let r = Reduced {
            a: a * p / (rt * rt),
            b: b * p / rt,
        };
        if !(r.a.is_finite() && r.b.is_finite() && r.b > T::ZERO) {
            return Err(Error::NoValue {
                reason: "saturation parameters not representable",
            });
        }
        let roots = crate::roots::z_roots(family, r.a, r.b)?;
        let zl = roots.z.first().copied().ok_or(Error::NoValue {
            reason: "missing liquid root",
        })?;
        let zv = roots
            .z
            .iter()
            .take(roots.count)
            .next_back()
            .copied()
            .unwrap_or(zl);
        if roots.count > 1 && zv > zl {
            let phi = |z| ((z - T::ONE) - r.ln_z_minus_b(z)) - (r.a / r.b) * r.log_term(family, z);
            let g = value(phi(zl) - phi(zv))?;
            let step = g / (zl - zv);
            let next = lp - step;
            if step.abs() <= T::from_f64(4.0) * T::EPSILON || next == lp {
                return Ok(p);
            }
            if g > T::ZERO {
                lo = lp;
            } else {
                hi = lp;
            }
            let guarded = if next > lo && next < hi {
                next
            } else {
                (lo + hi) * T::HALF
            };
            if guarded == lp {
                return Ok(p);
            }
            lp = guarded;
        } else {
            if zl / r.b > xc {
                lo = lp;
            } else {
                hi = lp;
            }
            lp = (lo + hi) * T::HALF;
        }
    }
    Err(Error::NoConvergence {
        reason: "saturation pressure exceeded 100 steps",
    })
}

/// Returns `[Z_L, Z_V]` at the pure-component saturation pressure for temperature `t` in K.
///
/// # Usage
/// Supply a finite positive subcritical temperature and component data in SI units.
/// # Errors
/// `InvalidInput`, `NoValue` and `NoConvergence` are as for [`saturation_pressure`].
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, fugacity::saturation_z};
/// let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
/// let [liquid, vapor] = saturation_z(Family::Pr, &c, 140.0).unwrap();
/// assert!(liquid < vapor);
/// ```
/// # See also
/// [`saturation_pressure`] returns the corresponding pressure.
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn saturation_z<T: Float>(
    family: crate::eos::Family,
    comp: &crate::eos::Component<T>,
    t: T,
) -> Result<[T; 2], Error> {
    use crate::eos::{gas, pure_a};
    let p = saturation_pressure(family, comp, t)?;
    let rt = gas::<T>() * t;
    let roots = crate::roots::z_roots(
        family,
        pure_a(family, comp, t)? * p / (rt * rt),
        pure_b(family, comp)? * p / rt,
    )?;
    let mut phases = roots.z.iter().take(roots.count).copied();
    let liquid = phases.next().ok_or(Error::NoValue {
        reason: "missing liquid root",
    })?;
    Ok([liquid, phases.next_back().unwrap_or(liquid)])
}

/// Returns pure-component saturation temperature in K at pressure `p` in Pa.
///
/// # Usage
/// Supply finite positive pressure below the component critical pressure.
/// Bracketed Newton uses the Clapeyron derivative of ln saturation pressure.
/// # Errors
/// `InvalidInput` names invalid `tc`, `pc`, `omega`, then `p`.
/// `NoValue` reports `p >= pc` or unrepresentable parameters. Pressure-solver
/// errors pass through; `NoConvergence` reports failure within 100 temperature steps.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, fugacity::saturation_temperature};
/// let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
/// assert!(saturation_temperature(Family::Pr, &c, 1e5).unwrap() < c.tc);
/// ```
/// # See also
/// [`saturation_pressure`] is the forward calculation; [`saturation_z`] gives phase roots.
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn saturation_temperature<T: Float>(
    family: crate::eos::Family,
    comp: &crate::eos::Component<T>,
    p: T,
) -> Result<T, Error> {
    use crate::eos::{Reduced, gas, pure_a, pure_da_dt};
    crate::eos::check_component(comp)?;
    check_positive("p", p)?;
    if p >= comp.pc {
        return Err(Error::NoValue {
            reason: "saturation requires p < pc",
        });
    }
    let target = p.ln();
    let mut lo = T::ZERO;
    let mut hi = comp.tc;
    let mut t =
        comp.tc / (T::ONE - (target - comp.pc.ln()) / (T::from_f64(5.373) * (T::ONE + comp.omega)));
    if !(t > lo && t < hi) {
        t = hi * T::HALF;
    }
    for _ in 0..100 {
        let ps = saturation_pressure(family, comp, t)?;
        let b = pure_b(family, comp)?;
        let rt = gas::<T>() * t;
        let r = Reduced {
            a: pure_a(family, comp, t)? * ps / (rt * rt),
            b: b * ps / rt,
        };
        let roots = crate::roots::z_roots(family, r.a, r.b)?;
        let mut phases = roots.z.iter().take(roots.count).copied();
        let zl = phases.next().ok_or(Error::NoValue {
            reason: "missing liquid root",
        })?;
        let zv = phases.next_back().unwrap_or(zl);
        let attraction = (t * pure_da_dt(family, comp, t)? - pure_a(family, comp, t)?) / b;
        let dh = rt * (zv - zl) + attraction * (r.log_term(family, zv) - r.log_term(family, zl));
        let residual = ps.ln() - target;
        let step = residual * rt * t * (zv - zl) / dh;
        let next = t - step;
        if step.abs() <= T::from_f64(4.0) * T::EPSILON * t || next == t {
            return value(t);
        }
        if residual > T::ZERO {
            hi = t;
        } else {
            lo = t;
        }
        t = if next > lo && next < hi {
            next
        } else {
            (lo + hi) * T::HALF
        };
    }
    Err(Error::NoConvergence {
        reason: "saturation temperature exceeded 100 steps",
    })
}

/// Scratch entries per component for mixture saturation pressures.
pub const SATURATION_WORK: usize = MIX_WORK + 3;

/// Returns bubble pressure in Pa and writes the normalized incipient vapor into `y`.
/// # Usage
/// Supply liquid amounts `x`, temperature `t` in K, `SATURATION_WORK * n` scratch
/// entries and `n` output entries. Wilson starts 500 substitutions; sum and ln K
/// residuals stop at 64 eps, with an additional equal-fugacity check.
/// # Errors
/// `InvalidInput` names invalid `x`, `t`, short `work`, or short `y`, in that order.
/// Mixture errors pass through. `NoValue` reports nonfinite results, trivial K
/// for mixtures, or `t >= tc` for one component; `NoConvergence` reports failure after 500 steps.
/// # Examples
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::fugacity::{bubble_pressure, SATURATION_WORK};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let m = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// assert!(bubble_pressure(&m, &[1.0], 140.0,
///     &mut [0.0; SATURATION_WORK], &mut [0.0]).unwrap() > 0.0);
/// ```
/// # See also
/// [`dew_pressure`], [`ln_phi`] and [`saturation_pressure`].
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn bubble_pressure<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
    y: &mut [T],
) -> Result<T, Error> {
    mix_pressure(mix, x, t, work, y, false)
}

/// Returns dew pressure in Pa and writes the normalized incipient liquid into `x`.
/// # Usage
/// Supply vapor amounts `y`, temperature `t` in K, `SATURATION_WORK * n` scratch
/// entries and at least `n` output entries. Mirrors [`bubble_pressure`] using 1/K.
/// # Errors
/// `InvalidInput` names invalid `y`, `t`, short `work`, or short `x`, in that order.
/// Mixture errors pass through. `NoValue` reports nonfinite results, trivial K
/// for mixtures, or `t >= tc` for one component; `NoConvergence` reports failure after 500 steps.
/// # Examples
/// Use the [`bubble_pressure`] example with `dew_pressure` for a vapor feed.
/// # See also
/// [`bubble_pressure`], [`ln_phi`] and [`saturation_pressure`].
///
/// Further reading: [Fugacity](https://en.wikipedia.org/wiki/Fugacity).
pub fn dew_pressure<T: Float>(
    mix: &Mixture<'_, T>,
    y: &[T],
    t: T,
    work: &mut [T],
    x: &mut [T],
) -> Result<T, Error> {
    mix_pressure(mix, y, t, work, x, true)
}

fn mix_pressure<T: Float>(
    mix: &Mixture<'_, T>,
    feed: &[T],
    t: T,
    work: &mut [T],
    out: &mut [T],
    dew: bool,
) -> Result<T, Error> {
    let n = mix.count();
    let total = check_fractions(if dew { "y" } else { "x" }, feed, n)?;
    check_positive("t", t)?;
    check_min_len("work", work.len(), SATURATION_WORK * n)?;
    check_min_len(if dew { "x" } else { "y" }, out.len(), n)?;
    if let [only] = mix.components() {
        if t >= only.tc {
            return Err(Error::NoValue {
                reason: "saturation requires t < tc",
            });
        }
    }
    let (scratch, rest) = work.split_at_mut(MIX_WORK * n);
    let (ks, rest) = rest.split_at_mut(n);
    let (fl, rest) = rest.split_at_mut(n);
    let (fv, _) = rest.split_at_mut(n);
    let (out, _) = out.split_at_mut(n);
    let comps = mix.components();
    let mut p = if dew {
        crate::wilson::wilson_dew_pressure(comps, feed, t)?
    } else {
        crate::wilson::wilson_bubble_pressure(comps, feed, t)?
    };
    for (k, c) in ks.iter_mut().zip(comps) {
        *k = crate::wilson::wilson_k(c, t, p)?;
    }
    let tol = T::from_f64(64.0) * T::EPSILON;
    for _ in 0..500 {
        let mut sum = T::ZERO;
        for ((dest, &f), &k) in out.iter_mut().zip(feed).zip(ks.iter()) {
            let weight = f / total;
            *dest = if dew { weight / k } else { weight * k };
            sum = sum + *dest;
        }
        for dest in out.iter_mut() {
            *dest = value(*dest / sum)?;
        }
        let (x, y) = if dew { (&*out, feed) } else { (feed, &*out) };
        for (fractions, phase, phi) in [
            (x, crate::eos::Phase::Liquid, &mut *fl),
            (y, crate::eos::Phase::Vapor, &mut *fv),
        ] {
            let r = mixture_params(mix, fractions, t, scratch)?.reduced(t, p);
            let z = crate::roots::z_phase(mix.family(), r.a, r.b, phase)?;
            ln_phi(mix, fractions, t, p, z, scratch, phi)?;
        }
        let norm = if dew { -sum.ln() } else { sum.ln() };
        let mut residual = T::ZERO;
        let (mut sum, mut change, mut trivial) = (T::ZERO, T::ZERO, true);
        for (((k, &l), &v), &f) in ks.iter_mut().zip(fl.iter()).zip(fv.iter()).zip(feed) {
            let log = value(l - v)?;
            let difference = log - k.ln();
            let delta = difference.abs();
            if (difference + norm).abs() > residual {
                residual = (difference + norm).abs();
            }
            if delta > change {
                change = delta;
            }
            trivial &= log.abs() < T::from_f64(1e-4);
            *k = value(log.exp())?;
            let weight = f / total;
            sum = sum + if dew { weight / *k } else { weight * *k };
        }
        if n >= 2 && trivial {
            return Err(Error::NoValue {
                reason: "trivial saturation solution",
            });
        }
        if (sum - T::ONE).abs() <= tol && change <= tol && residual <= tol {
            return value(p);
        }
        p = value(if dew { p / sum } else { p * sum })?;
    }
    Err(Error::NoConvergence {
        reason: "mixture saturation pressure exceeded 500 steps",
    })
}

#[cfg(test)]
mod tests {
    use super::{stability_trial, stable_phi};
    use crate::eos::{Component, Family};
    use crate::float::Float;
    use crate::mixing::Mixture;

    /// Given a converged trial whose squared log-ratio norm is exactly `1e-6`, when it is
    /// judged, then it is not trivial: only a norm below `1e-6` is.
    #[test]
    fn trivial_limit_is_exclusive() {
        let comp = Component {
            tc: 190.6_f64,
            pc: 4.6e6,
            omega: 0.011,
        };
        let comps = [comp, comp];
        let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
        let (t, p, half) = (300.0, 1e5, 0.5_f64);
        let mut phi = [0.0; 2];
        stable_phi(&mix, &[half, half], t, p, &mut [0.0; 6], &mut phi).unwrap();
        // Two identical components: `ln phi` does not depend on the composition, so the
        // trial settles at `exp(d - ln phi)`, and `d` steers the norm one bit at a time.
        let limit = 1e-6_f64.to_bits();
        let square = |w: f64| {
            let r = Float::ln(w / half);
            r * r
        };
        for i in 0..400 {
            let r0 = Float::sqrt(1e-6 - 1e-10);
            let d0 = phi[0] + Float::ln(half) + r0 + (f64::from(i) - 200.0) * f64::EPSILON;
            for j in 0..2000 {
                let d1 = phi[1] + Float::ln(half) + 1e-5 + f64::from(j) * f64::EPSILON;
                let guess = square(Float::exp(d0 - phi[0])) + square(Float::exp(d1 - phi[1]));
                if guess.to_bits() != limit {
                    continue;
                }
                let mut work = [0.0; 10];
                work[6] = half;
                work[7] = half;
                let tm = stability_trial(&mix, &[half, half], &[d0, d1], t, p, &mut work).unwrap();
                if (square(work[6]) + square(work[7])).to_bits() == limit {
                    assert!(tm < 0.0, "{tm}");
                    return;
                }
            }
        }
        panic!("no trial with a norm of exactly 1e-6");
    }
}
