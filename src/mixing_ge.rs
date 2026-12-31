//! Mixing rules with an asymmetric, temperature-dependent interaction matrix, and the
//! Huron-Vidal and Wong-Sandler excess-Gibbs-energy rules.
//!
//! Status: implemented. Spec: `spec/mixing_ge.yaml`. The present [`crate::Mixture`] is not
//! changed; this module has its own mixture type, [`MixtureGe`].
//!
//! # Method (derived here; no paper was read; citation `read: none`, `locator: missing`)
//!
//! The cubic is `P = R T / (v - b) - a / ((v + e b) (v + s b))` with `(s, e)` the pair of
//! [`Family::deltas`] (`s = d1`, `e = d2`). Write `L = ln((1 + s) / (1 + e)) / (s - e)`
//! (`L = 1` for van der Waals). The residual Helmholtz energy per mole is
//! `A_res = -R T ln((v - b) / v) - (a / b) (1 / (s - e)) ln((v + s b) / (v + e b))`.
//!
//! **Interaction matrix.** `k_ij(T) = A_ij + B_ij T + C_ij / T` (`T` in K, all dimensionless
//! after the products: `A` dimensionless, `B` in 1/K, `C` in K). `k_ij` need not equal `k_ji`;
//! the diagonal is zero. The van der Waals rule uses `a_ij = (1 - k_ij) sqrt(a_i a_j)`,
//! `a = sum_ij x_i x_j a_ij`, `b = sum_i x_i b_i`, so the partial term of the fugacity is
//! `abar_i = sum_j x_j (a_ij + a_ji)`.
//!
//! **Huron-Vidal.** At `v = b` the residual energy is `-(a / b) L`. Taking the excess residual
//! energy at that state equal to the molar excess Gibbs energy `gE`, with `b = sum x_i b_i`:
//! `a / b = sum_i x_i a_i / b_i - gE / L`. With `d(n gE)/d n_i = R T ln gamma_i`:
//! `abar_i = b_i (a / b) + b (a_i / b_i - R T ln gamma_i / L)`, `bbar_i = b_i`.
//!
//! **Wong-Sandler.** Same equality of excess energies, with `b` not linear. Let
//! `D = a / (b R T) = sum_i x_i a_i / (b_i R T) - gE / (L R T)`,
//! `E_ij = (1/2) ((b_i - a_i / R T) + (b_j - a_j / R T)) (1 - k_ij)`, `Q = sum_ij x_i x_j E_ij`,
//! then `b = Q / (1 - D)` and `a = D b R T`. With `D_i = a_i / (b_i R T) - ln gamma_i / L` and
//! `Q_i = sum_j x_j (E_ij + E_ji) - Q`: `bbar_i = b + (Q_i - b (1 - D_i)) / (1 - D)` and
//! `abar_i = R T (D_i b + D bbar_i)`.
//!
//! **Fugacity coefficient.** For any rule, with `abar_i = d(n^2 a)/d n_i / n` and
//! `bbar_i = d(n b)/d n_i`, differentiating `n A_res` at fixed `T` and total volume gives
//! `ln phi_i = (bbar_i / b) q - ln(Z - B) - (A / B) (abar_i / a - bbar_i / b) L'`,
//! `q = B / (Z - B) - A Z / ((Z + s B) (Z + e B))`, `L' = ln((Z + s B) / (Z + e B)) / (s - e)`,
//! `A = a P / (R T)^2`, `B = b P / (R T)`.
//!
//! The excess Gibbs energy is taken as the excess Helmholtz energy (zero excess volume, as the
//! rules assume). Left out: a volume-shift correlation (its constants need a document).
//!
//! # Work
//!
//! Each rule needs a `work` slice of at least [`GE_WORK`] `* n` entries. After a rule it holds
//! `abar_i` in `work[0..n]` and `bbar_i` in `work[n..2n]`; pass the same slice to [`ln_phi_ge`].

use crate::eos::{Component, Family, Reduced, check_component, gas, pure_a, pure_b};
use crate::error::{Error, check_finite, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;

/// The work entries per component that the rules of this module need.
pub const GE_WORK: usize = 4;

/// An interaction matrix `k_ij(T) = A_ij + B_ij T + C_ij / T`, not necessarily symmetric.
#[derive(Clone, Copy, Debug)]
pub struct KijModel<'a, T> {
    n: usize,
    a: &'a [T],
    b: &'a [T],
    c: &'a [T],
}

fn at<T: Float>(s: &[T], idx: usize) -> T {
    s.get(idx).copied().unwrap_or(T::ZERO)
}

impl<'a, T: Float> KijModel<'a, T> {
    /// Checks and makes an interaction model for `n` components.
    ///
    /// # Usage
    ///
    /// `a` (dimensionless), `b` (1/K) and `c` (K) are each empty (all zeros) or row-major
    /// `n * n` with finite entries and a zero diagonal. No symmetry is needed.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with name `kij_a`, `kij_b` or `kij_c` when a length is not 0
    /// or `n * n`, an entry is not finite, or a diagonal entry is not zero; `n` when 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::mixing_ge::KijModel;
    /// let k = KijModel::new(2, &[0.0_f64, 0.02, -0.01, 0.0], &[], &[]).unwrap();
    /// assert_eq!(k.value(0, 1, 300.0), 0.02);
    /// assert_eq!(k.value(1, 0, 300.0), -0.01);
    /// ```
    ///
    /// # See also
    ///
    /// [`vdw_asym_params`] and [`ln_phi_ge`].
    ///
    /// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing_ge.md#kijmodelnew`.
    /// - This crate defines the method; see the method page.
    pub fn new(n: usize, a: &'a [T], b: &'a [T], c: &'a [T]) -> Result<Self, Error> {
        if n == 0 {
            return Err(Error::InvalidInput {
                name: "n",
                reason: "needs at least one component",
            });
        }
        for (name, s) in [("kij_a", a), ("kij_b", b), ("kij_c", c)] {
            if !s.is_empty() && s.len() != n * n {
                return Err(Error::InvalidInput {
                    name,
                    reason: "needs 0 or n * n entries",
                });
            }
            for (idx, &v) in s.iter().enumerate() {
                check_finite(name, v)?;
                if idx / n == idx % n && v != T::ZERO {
                    return Err(Error::InvalidInput {
                        name,
                        reason: "the diagonal must be 0",
                    });
                }
            }
        }
        Ok(Self { n, a, b, c })
    }

    /// The value `k_ij` at `t` (K). Returns 0 for an index outside the matrix.
    ///
    /// # Usage
    ///
    /// `t` must be greater than 0; the value is `A_ij + B_ij t + C_ij / t`, unchecked.
    ///
    /// # Errors
    ///
    /// None; a nonpositive `t` gives a nonfinite value that the rules reject.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::mixing_ge::KijModel;
    /// let k = KijModel::new(2, &[0.0_f64, 0.1, 0.1, 0.0], &[0.0, 1e-4, 1e-4, 0.0], &[]).unwrap();
    /// assert!((k.value(0, 1, 300.0) - 0.13).abs() < 1e-15);
    /// ```
    ///
    /// # See also
    ///
    /// [`KijModel::new`] and [`vdw_asym_params`].
    ///
    /// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing_ge.md#kijmodelvalue`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn value(&self, i: usize, j: usize, t: T) -> T {
        if i >= self.n || j >= self.n {
            return T::ZERO;
        }
        let idx = i * self.n + j;
        let c = at(self.c, idx);
        let cterm = if c == T::ZERO { T::ZERO } else { c / t };
        at(self.a, idx) + at(self.b, idx) * t + cterm
    }
}

/// A checked mixture with a [`KijModel`].
#[derive(Clone, Copy, Debug)]
pub struct MixtureGe<'a, T> {
    family: Family,
    comps: &'a [Component<T>],
    kij: KijModel<'a, T>,
}

impl<'a, T: Float> MixtureGe<'a, T> {
    /// Checks and makes a mixture for the rules of this module.
    ///
    /// # Usage
    ///
    /// Components as for [`crate::Mixture::new`] (`tc` K, `pc` Pa, `omega` in `[-1, 3]`);
    /// `kij` must be made for the same number of components.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `comps` when empty or when `kij` was made for another count;
    /// a component field as in [`crate::Mixture::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::mixing_ge::{KijModel, MixtureGe};
    /// use ricemath_cubic_eos::{Component, Family};
    /// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
    /// let k = KijModel::new(1, &[], &[], &[]).unwrap();
    /// assert_eq!(MixtureGe::new(Family::Pr, &c, k).unwrap().count(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`vdw_asym_params`] and [`ln_phi_ge`].
    ///
    /// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing_ge.md#mixturegenew`.
    /// - This crate defines the method; see the method page.
    pub fn new(
        family: Family,
        comps: &'a [Component<T>],
        kij: KijModel<'a, T>,
    ) -> Result<Self, Error> {
        if comps.is_empty() || comps.len() != kij.n {
            return Err(Error::InvalidInput {
                name: "comps",
                reason: "needs at least one component, as many as the kij model",
            });
        }
        for c in comps {
            check_component(c)?;
        }
        Ok(Self { family, comps, kij })
    }

    /// The number of components.
    ///
    /// # Usage
    ///
    /// Returns the dimensionless number of components supplied to the constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::mixing_ge::{KijModel, MixtureGe};
    /// use ricemath_cubic_eos::{Component, Family};
    /// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
    /// let k = KijModel::new(1, &[], &[], &[]).unwrap();
    /// let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
    /// assert_eq!(mix.count(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`MixtureGe::new`] and [`MixtureGe::family`].
    ///
    /// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing_ge.md#mixturege-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn count(&self) -> usize {
        self.comps.len()
    }

    /// The family of the equation of state.
    ///
    /// # Usage
    ///
    /// Returns the equation-of-state family supplied to the constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::mixing_ge::{KijModel, MixtureGe};
    /// use ricemath_cubic_eos::{Component, Family};
    /// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
    /// let k = KijModel::new(1, &[], &[], &[]).unwrap();
    /// let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
    /// assert_eq!(mix.family(), Family::Pr);
    /// ```
    ///
    /// # See also
    ///
    /// [`MixtureGe::new`] and [`MixtureGe::count`].
    ///
    /// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing_ge.md#mixturege-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn family(&self) -> Family {
        self.family
    }
}

/// The parameters `a` (Pa m^6/mol^2) and `b` (m^3/mol) of a mixing rule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeParams<T> {
    /// The energy parameter, Pa m^6/mol^2.
    pub a: T,
    /// The covolume, m^3/mol.
    pub b: T,
}

impl<T: Float> GeParams<T> {
    /// `A = a P / (R T)^2` and `B = b P / (R T)` for the cubic in `Z`.
    ///
    /// # Usage
    ///
    /// Supply finite positive temperature `t` in K and pressure `p` in Pa.
    /// The returned A and B are dimensionless. This conversion does not validate inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::mixing_ge::GeParams;
    /// let params = GeParams { a: 0.5_f64, b: 3e-5 };
    /// let reduced = params.reduced(300.0, 1e6);
    /// assert!(reduced.a > 0.0 && reduced.b > 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::z_phase`] and [`ln_phi_ge`].
    ///
    /// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing_ge.md#geparamsreduced`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn reduced(&self, t: T, p: T) -> Reduced<T> {
        let rt = gas::<T>() * t;
        Reduced {
            a: self.a * p / (rt * rt),
            b: self.b * p / rt,
        }
    }
}

/// The four parts of the work slice: `abar`, `bbar`, `a_i`, `b_i`.
type Parts<'w, T> = (&'w mut [T], &'w mut [T], &'w mut [T], &'w mut [T]);

/// Splits the work slice and fills `a_i`, `b_i` in the two scratch parts.
fn split_pure<'w, T: Float>(
    mix: &MixtureGe<'_, T>,
    t: T,
    work: &'w mut [T],
) -> Result<Parts<'w, T>, Error> {
    let n = mix.count();
    check_min_len("work", work.len(), GE_WORK * n)?;
    let (abar, rest) = work.split_at_mut(n);
    let (bbar, rest) = rest.split_at_mut(n);
    let (ai, rest) = rest.split_at_mut(n);
    let (bi, _) = rest.split_at_mut(n);
    for ((a_s, b_s), c) in ai.iter_mut().zip(bi.iter_mut()).zip(mix.comps) {
        *a_s = pure_a(mix.family, c, t)?;
        *b_s = pure_b(mix.family, c)?;
    }
    Ok((abar, bbar, ai, bi))
}

fn kij_checked<T: Float>(mix: &MixtureGe<'_, T>, i: usize, j: usize, t: T) -> Result<T, Error> {
    let k = mix.kij.value(i, j, t);
    if k.is_finite() && k < T::ONE {
        Ok(k)
    } else {
        Err(Error::InvalidInput {
            name: "kij",
            reason: "k_ij(t) must be finite and < 1",
        })
    }
}

fn check_ge<T: Float>(n: usize, ge: T, ln_gamma: &[T]) -> Result<(), Error> {
    check_finite("ge", ge)?;
    if ln_gamma.len() != n {
        return Err(Error::InvalidInput {
            name: "ln_gamma",
            reason: "needs one entry for each component",
        });
    }
    ln_gamma
        .iter()
        .try_for_each(|&v| check_finite("ln_gamma", v))
}

fn l_const<T: Float>(family: Family) -> T {
    let (s, e) = family.deltas::<T>();
    let d = s - e;
    if d == T::ZERO {
        T::ONE
    } else {
        (d / (T::ONE + e)).ln_1p() / d
    }
}

/// The van der Waals one-fluid rule with the asymmetric, temperature-dependent `k_ij`.
///
/// # Usage
///
/// `x` are mole fractions (normalized inside), `t` in K. Call it first; it makes the plain
/// result `a`, `b` and fills `work[0..2n]` for [`ln_phi_ge`]. `work` needs [`GE_WORK`] `* n`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x` (length, sign, sum), `t` (not positive), `work` (too short),
/// `kij` (a value `k_ij(t)` not finite or `>= 1`), or a pure-component error.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::mixing_ge::{GE_WORK, KijModel, MixtureGe, vdw_asym_params};
/// use ricemath_cubic_eos::{Component, Family};
/// let c = [
///     Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
///     Component { tc: 369.8, pc: 4.25e6, omega: 0.152 },
/// ];
/// let k = KijModel::new(2, &[0.0, 0.03, 0.01, 0.0], &[], &[]).unwrap();
/// let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
/// let mut work = [0.0; 2 * GE_WORK];
/// let p = vdw_asym_params(&mix, &[0.5, 0.5], 300.0, &mut work).unwrap();
/// assert!(p.a > 0.0 && p.b > 0.0);
/// ```
///
/// # See also
///
/// [`huron_vidal_params`], [`wong_sandler_params`] and [`ln_phi_ge`].
///
/// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
///
/// # References
///
/// Method: `docs/methods/mixing_ge.md#vdw_asym_params`.
/// - This crate defines the method; see the method page.
pub fn vdw_asym_params<T: Float>(
    mix: &MixtureGe<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
) -> Result<GeParams<T>, Error> {
    let n = mix.count();
    let total = check_fractions("x", x, n)?;
    check_positive("t", t)?;
    let (abar, bbar, ai, bi) = split_pure(mix, t, work)?;
    let mut a = T::ZERO;
    let mut b = T::ZERO;
    for (i, (((&xi, ab), bb), (&aii, &bii))) in x
        .iter()
        .zip(abar.iter_mut())
        .zip(bbar.iter_mut())
        .zip(ai.iter().zip(bi.iter()))
        .enumerate()
    {
        let xi = xi / total;
        let mut sum_ij = T::ZERO;
        let mut sum_ji = T::ZERO;
        for (j, (&xj, &ajj)) in x.iter().zip(ai.iter()).enumerate() {
            let xj = xj / total;
            let root = (aii * ajj).sqrt();
            sum_ij = sum_ij + xj * (T::ONE - kij_checked(mix, i, j, t)?) * root;
            sum_ji = sum_ji + xj * (T::ONE - kij_checked(mix, j, i, t)?) * root;
        }
        a = a + xi * sum_ij;
        b = b + xi * bii;
        *ab = sum_ij + sum_ji;
        *bb = bii;
    }
    Ok(GeParams {
        a: value(a)?,
        b: value(b)?,
    })
}

/// The Huron-Vidal rule from a molar excess Gibbs energy and `ln gamma` at the state.
///
/// # Usage
///
/// `ge` is the molar excess Gibbs energy in J/mol, `ln_gamma` the `n` values of `ln gamma_i`
/// (dimensionless) at the same `T` and `x`; the caller makes them from an activity model.
/// `kij` of the mixture is not used. `work` as for [`vdw_asym_params`].
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x`, `t`, `ge` (not finite), `ln_gamma` (length, not finite),
/// `work`. [`Error::NoValue`]: the result `a` is not finite and greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::mixing_ge::{GE_WORK, KijModel, MixtureGe, huron_vidal_params};
/// use ricemath_cubic_eos::{Component, Family};
/// let c = [
///     Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
///     Component { tc: 369.8, pc: 4.25e6, omega: 0.152 },
/// ];
/// let k = KijModel::new(2, &[], &[], &[]).unwrap();
/// let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
/// let mut work = [0.0; 2 * GE_WORK];
/// let p = huron_vidal_params(&mix, &[0.5, 0.5], 300.0, 100.0, &[0.05, 0.04], &mut work).unwrap();
/// assert!(p.a > 0.0 && p.b > 0.0);
/// ```
///
/// # See also
///
/// [`wong_sandler_params`] and [`ln_phi_ge`].
///
/// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
///
/// # References
///
/// Method: `docs/methods/mixing_ge.md#huron_vidal_params`.
/// - This crate derives the method; see the method page.
pub fn huron_vidal_params<T: Float>(
    mix: &MixtureGe<'_, T>,
    x: &[T],
    t: T,
    ge: T,
    ln_gamma: &[T],
    work: &mut [T],
) -> Result<GeParams<T>, Error> {
    let n = mix.count();
    let total = check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_ge(n, ge, ln_gamma)?;
    let (abar, bbar, ai, bi) = split_pure(mix, t, work)?;
    let l = l_const::<T>(mix.family);
    let rt = gas::<T>() * t;
    let mut b = T::ZERO;
    let mut alpha = -ge / l;
    for ((&xi, &aii), &bii) in x.iter().zip(ai.iter()).zip(bi.iter()) {
        let xi = xi / total;
        b = b + xi * bii;
        alpha = alpha + xi * aii / bii;
    }
    let a = value(b * alpha)?;
    if a <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the Huron-Vidal a is not greater than 0",
        });
    }
    for ((((ab, bb), &aii), &bii), &lg) in abar
        .iter_mut()
        .zip(bbar.iter_mut())
        .zip(ai.iter())
        .zip(bi.iter())
        .zip(ln_gamma.iter())
    {
        *ab = value(bii * alpha + b * (aii / bii - rt * lg / l))?;
        *bb = bii;
    }
    Ok(GeParams { a, b })
}

/// The Wong-Sandler rule from a molar excess Gibbs energy and `ln gamma` at the state.
///
/// # Usage
///
/// Inputs as for [`huron_vidal_params`]; the interaction model `k_ij(T)` (asymmetric allowed)
/// is used for the cross covolume term.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x`, `t`, `ge`, `ln_gamma`, `work`, `kij` (`k_ij(t)` not finite or
/// `>= 1`). [`Error::NoValue`]: `D` not finite or equal to 1, or `b` or `a` not finite and greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::mixing_ge::{GE_WORK, KijModel, MixtureGe, wong_sandler_params};
/// use ricemath_cubic_eos::{Component, Family};
/// let c = [
///     Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
///     Component { tc: 369.8, pc: 4.25e6, omega: 0.152 },
/// ];
/// let k = KijModel::new(2, &[0.0, 0.1, 0.1, 0.0], &[], &[]).unwrap();
/// let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
/// let mut work = [0.0; 2 * GE_WORK];
/// let p = wong_sandler_params(&mix, &[0.5, 0.5], 300.0, 100.0, &[0.05, 0.04], &mut work).unwrap();
/// assert!(p.a > 0.0 && p.b > 0.0);
/// ```
///
/// # See also
///
/// [`huron_vidal_params`] and [`ln_phi_ge`].
///
/// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
///
/// # References
///
/// Method: `docs/methods/mixing_ge.md#wong_sandler_params`.
pub fn wong_sandler_params<T: Float>(
    mix: &MixtureGe<'_, T>,
    x: &[T],
    t: T,
    ge: T,
    ln_gamma: &[T],
    work: &mut [T],
) -> Result<GeParams<T>, Error> {
    let n = mix.count();
    let total = check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_ge(n, ge, ln_gamma)?;
    let (abar, bbar, ai, bi) = split_pure(mix, t, work)?;
    let l = l_const::<T>(mix.family);
    let rt = gas::<T>() * t;
    let e_ij = |i: usize, j: usize| -> Result<T, Error> {
        let ei = at(bi, i) - at(ai, i) / rt;
        let ej = at(bi, j) - at(ai, j) / rt;
        Ok(T::HALF * (ei + ej) * (T::ONE - kij_checked(mix, i, j, t)?))
    };
    let mut d = -ge / (l * rt);
    let mut q = T::ZERO;
    for (i, ((&xi, &aii), &bii)) in x.iter().zip(ai.iter()).zip(bi.iter()).enumerate() {
        let xi = xi / total;
        d = d + xi * aii / (bii * rt);
        for (j, &xj) in x.iter().enumerate() {
            q = q + xi * (xj / total) * e_ij(i, j)?;
        }
    }
    if !d.is_finite() || d == T::ONE {
        return Err(Error::NoValue {
            reason: "Wong-Sandler D must be finite and not 1",
        });
    }
    let b = value(q / (T::ONE - d))?;
    let a = value(d * b * rt)?;
    if b <= T::ZERO || a <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the Wong-Sandler a and b must be greater than 0",
        });
    }
    for (i, (((ab, bb), (&aii, &bii)), &lg)) in abar
        .iter_mut()
        .zip(bbar.iter_mut())
        .zip(ai.iter().zip(bi.iter()))
        .zip(ln_gamma.iter())
        .enumerate()
    {
        let mut qi = -q;
        for (j, &xj) in x.iter().enumerate() {
            qi = qi + (xj / total) * (e_ij(i, j)? + e_ij(j, i)?);
        }
        let di = aii / (bii * rt) - lg / l;
        let bbar_i = b + (qi - b * (T::ONE - di)) / (T::ONE - d);
        *bb = value(bbar_i)?;
        *ab = value(rt * (di * b + d * bbar_i))?;
    }
    Ok(GeParams { a, b })
}

/// The fugacity coefficients `ln phi_i` of any rule of this module.
///
/// # Usage
///
/// Call a rule first with the same `mix`, `x`-state and `t`, keep its `work` slice (only
/// `work[0..2n]` is read) and its [`GeParams`]. `z` is a root of the cubic from
/// [`crate::z_phase`] with `params.reduced(t, p)`. `t` in K, `p` in Pa, `out` has `n` entries.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `t`, `p`, `z` (not positive, or not greater than `B`), `params`
/// (`a` or `b` not positive), `work`, `out` (too short). [`Error::NoValue`]: nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::mixing_ge::{GE_WORK, KijModel, MixtureGe, huron_vidal_params, ln_phi_ge};
/// use ricemath_cubic_eos::{Component, Family, Phase, z_phase};
/// let c = [
///     Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
///     Component { tc: 369.8, pc: 4.25e6, omega: 0.152 },
/// ];
/// let k = KijModel::new(2, &[], &[], &[]).unwrap();
/// let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
/// let mut work = [0.0; 2 * GE_WORK];
/// let p = huron_vidal_params(&mix, &[0.5, 0.5], 300.0, 100.0, &[0.05, 0.04], &mut work).unwrap();
/// let r = p.reduced(300.0, 1e6);
/// let z = z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
/// let mut out = [0.0; 2];
/// ln_phi_ge(&mix, &p, 300.0, 1e6, z, &work, &mut out).unwrap();
/// assert!(out[0].is_finite() && out[1].is_finite());
/// ```
///
/// # See also
///
/// [`vdw_asym_params`], [`huron_vidal_params`] and [`wong_sandler_params`].
///
/// Further reading: [Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient).
///
/// # References
///
/// Method: `docs/methods/mixing_ge.md#ln_phi_ge`.
/// - This crate derives the method; see the method page.
pub fn ln_phi_ge<T: Float>(
    mix: &MixtureGe<'_, T>,
    params: &GeParams<T>,
    t: T,
    p: T,
    z: T,
    work: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    let n = mix.count();
    check_positive("t", t)?;
    check_positive("p", p)?;
    check_positive("z", z)?;
    check_positive("params", params.a)?;
    check_positive("params", params.b)?;
    check_min_len("work", work.len(), 2 * n)?;
    check_min_len("out", out.len(), n)?;
    let r = params.reduced(t, p);
    if z <= r.b {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must be greater than B",
        });
    }
    let family = mix.family;
    let (d1, d2) = family.deltas::<T>();
    let l = r.log_term(family, z);
    let lzb = r.ln_z_minus_b(z);
    let q = r.b / (z - r.b) - (r.a * z) / ((z + d1 * r.b) * (z + d2 * r.b));
    let ab = r.a / r.b;
    let (abar, rest) = work.split_at(n);
    for ((&abar_i, &bbar_i), dest) in abar.iter().zip(rest.iter()).zip(out.iter_mut()) {
        let bi = bbar_i / params.b;
        *dest = value((bi * q - lzb) - ab * (abar_i / params.a - bi) * l)?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/mixing_ge.rs"]
mod forms;
pub use forms::*;
