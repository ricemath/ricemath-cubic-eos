//! Mixtures: the van der Waals one-fluid mixing rules with binary interaction parameters.
//!
//! Status: implemented (seed). Spec: `spec/mixing.yaml`. Design points G2 and G6 of
//! `PLAN.md`.
//!
//! ```text
//! a = sum_i sum_j x_i x_j a_ij,   a_ij = (1 - k_ij) sqrt(a_i) sqrt(a_j)
//! b = sum_i x_i b_i
//! da/dT = 2 sum_i x_i (d sqrt(a_i)/dT) sum_j x_j (1 - k_ij) sqrt(a_j)
//! ```
//!
//! No allocation: the caller gives a work slice of at least [`MIX_WORK`] `* n` entries. After
//! [`mixture_params`] it holds `sqrt(a_i)` in `work[0..n]`, `d sqrt(a_i)/dT` in
//! `work[n..2n]` and `sum_j x_j a_ij` (the term of the fugacity coefficient) in
//! `work[2n..3n]`.

use crate::eos::{Component, Family, Reduced, check_component, gas, omega_a, omega_b};
use crate::error::{Error, check_finite, check_fractions, check_min_len, check_positive, value};
use crate::float::Float;
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// The work entries per component that [`mixture_params`] needs.
pub const MIX_WORK: usize = 3;

/// A checked mixture: the family, the components and the binary interaction parameters.
#[derive(Clone, Copy, Debug)]
pub struct Mixture<'a, T> {
    family: Family,
    comps: &'a [Component<T>],
    kij: &'a [T],
}

impl<'a, T: Float> Mixture<'a, T> {
    /// Checks and makes a mixture.
    ///
    /// # Usage
    ///
    /// Use this constructor before calculating mixture properties with [`mixture_params`].
    /// Supply at least one component: finite `tc > 0` in K, `pc > 0` in Pa, and dimensionless
    /// `omega` in `[-1, 3]`. `kij` is dimensionless, empty for all zeros or row-major `n * n`,
    /// with finite entries `< 1`, exact symmetry, and a zero diagonal.
    /// Supply critical pressure in Pa, and do not pass an asymmetric interaction table.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `comps` when empty; `tc` or `pc` when nonfinite or nonpositive;
    /// `omega` when nonfinite or outside `[-1, 3]`; `kij` when its length or entries violate
    /// the rules above. Component fields are checked in component order.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::{Component, Family, Mixture};
    /// let c = [
    ///     Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
    ///     Component { tc: 369.8, pc: 4.25e6, omega: 0.152 },
    /// ];
    /// let mix = Mixture::new(Family::Pr, &c, &[0.0, 0.02, 0.02, 0.0]).unwrap();
    /// assert_eq!(mix.count(), 2);
    /// assert_eq!(mix.kij(0, 1), 0.02);
    /// ```
    ///
    /// # See also
    ///
    /// [`mixture_params`] calculates temperature-dependent parameters;
    /// [`Self::components`] exposes the checked component inputs.
    ///
    /// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing.md#mixturenew`.
    /// - This crate defines the method; see the method page.
    pub fn new(family: Family, comps: &'a [Component<T>], kij: &'a [T]) -> Result<Self, Error> {
        if comps.is_empty() {
            return Err(Error::InvalidInput {
                name: "comps",
                reason: "needs at least one component",
            });
        }
        for c in comps {
            check_component(c)?;
        }
        let n = comps.len();
        let bad = Error::InvalidInput {
            name: "kij",
            reason: "needs n * n finite entries < 1, symmetric, 0 on the diagonal (or none)",
        };
        if !kij.is_empty() && kij.len() != n * n {
            return Err(bad);
        }
        for (idx, &k) in kij.iter().enumerate() {
            let (i, j) = (idx / n, idx % n);
            let mirror = kij.get(j * n + i).copied().unwrap_or(k);
            check_finite("kij", k)?;
            let asymmetric = k != mirror;
            if k >= T::ONE || asymmetric || (i == j && k != T::ZERO) {
                return Err(bad);
            }
        }
        Ok(Self { family, comps, kij })
    }

    /// The family of the equation of state.
    ///
    /// # Usage
    ///
    /// Use this to pass the mixture's EOS family to [`crate::z_phase`] or [`crate::z_roots`].
    /// It takes no additional inputs and returns the family selected at construction.
    /// Use [`Self::components`] to inspect component data instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::{Component, Family, Mixture};
    /// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
    /// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    /// assert_eq!(mix.family(), Family::Pr);
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::z_phase`] selects a phase root; [`Self::components`] returns component data.
    ///
    /// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing.md#mixture-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn family(&self) -> Family {
        self.family
    }

    /// The components.
    ///
    /// # Usage
    ///
    /// Use this to borrow the original component data, in their input order.
    /// The checked fields are `tc > 0` in K, `pc > 0` in Pa, and dimensionless `omega` in
    /// `[-1, 3]`, all finite. Use [`Self::count`] when only the number of components is needed.
    /// The returned slice contains critical properties, not mixture parameters at a temperature.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::{Component, Family, Mixture};
    /// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
    /// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    /// assert_eq!(mix.components()[0].tc, 190.6);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::count`] returns the slice length; [`mixture_params`] computes mixture parameters.
    ///
    /// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing.md#mixture-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn components(&self) -> &'a [Component<T>] {
        self.comps
    }

    /// The number of components `n` (at least 1).
    ///
    /// # Usage
    ///
    /// Use this to size composition and output slices, or a work slice of [`MIX_WORK`] `* n`.
    /// It takes no additional inputs and returns a dimensionless count of at least one.
    /// Use [`Self::components`] when the component data are also needed.
    /// Do not confuse the component count with the number of entries in a `kij` table (`n * n`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::{Component, Family, Mixture};
    /// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
    /// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    /// assert_eq!(mix.count(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::components`] returns the component slice; [`mixture_params`] uses `n` fractions.
    ///
    /// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing.md#mixture-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn count(&self) -> usize {
        self.comps.len()
    }

    /// `k_ij` (0 when the table is empty or an index is out of range).
    ///
    /// # Usage
    ///
    /// Use this to inspect a dimensionless binary interaction parameter by zero-based indices.
    /// For component pairs use `i < n` and `j < n`; an empty table gives zero interactions.
    /// Use [`Self::components`] to inspect critical properties instead.
    /// Keep indices within the component count: lookup uses the flattened row-major offset,
    /// so an oversized column can address another row. This accessor does not validate indices.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::{Component, Family, Mixture};
    /// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
    /// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    /// assert_eq!(mix.kij(0, 0), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] validates the interaction table; [`Self::count`] gives its dimension.
    ///
    /// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing.md#mixture-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn kij(&self, i: usize, j: usize) -> T {
        self.kij
            .get(i * self.comps.len() + j)
            .copied()
            .unwrap_or(T::ZERO)
    }
}

/// The mixture parameters at one temperature and composition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixParams<T> {
    /// `a` of the mixture, in Pa m^6/mol^2.
    pub a: T,
    /// `b` of the mixture, in m^3/mol.
    pub b: T,
    /// `da/dT` of the mixture at constant composition, in Pa m^6/(mol^2 K).
    pub da_dt: T,
}

impl<T: Float> MixParams<T> {
    /// The reduced parameters at `(t, p)`: `rt = R t`, `A = (a p) / (rt rt)`,
    /// `B = (b p) / rt`. The caller gives a valid `t` and `p` (finite, `> 0`).
    ///
    /// # Usage
    ///
    /// Use this to convert mixture `a` (Pa m^6/mol^2) and `b` (m^3/mol) to dimensionless
    /// `A` and `B` for [`crate::z_roots`] or [`crate::z_phase`]. Supply finite positive `t` in K
    /// and `p` in Pa, using the temperature at which [`mixture_params`] computed `self`.
    /// This conversion performs no validation; invalid inputs or overflow can give nonfinite values.
    /// Do not pass dimensional `a` and `b` directly to the root solvers.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::{MixParams, GAS_CONSTANT};
    /// let m = MixParams { a: 0.5_f64, b: 3e-5, da_dt: 0.0 };
    /// let r = m.reduced(300.0, 1e5);
    /// assert_eq!(r.b, 3e-5 * 1e5 / (GAS_CONSTANT * 300.0));
    /// ```
    ///
    /// # See also
    ///
    /// [`mixture_params`] computes dimensional parameters; [`crate::z_phase`] selects a root
    /// from the reduced parameters.
    ///
    /// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
    ///
    /// # References
    ///
    /// Method: `docs/methods/mixing.md#mixparamsreduced`.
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

/// The parameters `a`, `b` and `da/dT` of a mixture at the temperature `t` (K) and the
/// composition `x` (mole fractions or amounts; the function uses `x_i / sum(x)`).
///
/// `work` needs at least [`MIX_WORK`] `* n` entries; on return it holds `sqrt(a_i)`,
/// `d sqrt(a_i)/dT` and `sum_j x_j a_ij` (module doc).
///
/// Method, in this order of operations (the fixtures were measured for it): for each
/// component `i`: `rtc = R tc`, `r = sqrt(Omega_a rtc rtc / pc)`, `st = sqrt(t / tc)`,
/// `sqrt(a_i) = r (1 + m (1 - st))`, `d sqrt(a_i)/dT = -(r m) / (2 tc st)`. Then `s = sum x`
/// (index order); for each `i`: `S_i = sum_j (x_j / s)(1 - k_ij) sqrt(a_j)` (j ascending),
/// `work[2n + i] = sqrt(a_i) S_i`, `a += (x_i / s) work[2n + i]`, `b += (x_i / s) b_i`,
/// `da += (x_i / s) d sqrt(a_i)/dT S_i`; at the end `da/dT = 2 da`.
///
/// # Usage
///
/// Use this for mixture parameters; use [`crate::pure_a`] or [`crate::pure_b`] for a pure fluid.
/// `x` needs `n` finite nonnegative mole fractions or amounts with a finite positive sum;
/// it is normalized internally. Supply finite `t > 0` in K and at least `3 * n` work entries.
/// Each component must satisfy `1 + m (1 - sqrt(t / tc)) > 0`; excessive temperature is rejected.
/// Do not reuse parameters computed at another temperature or composition.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x` when it does not have `n` finite entries `>= 0` with a sum
/// finite and `> 0`; `t` when it is not finite or not `> 0`; `work` when it is too short; `t` when
/// `1 + m (1 - sqrt(t / tc)) <= 0` for a component. [`Error::NoValue`] when a result is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture, mixture_params, pure_a, pure_b};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Srk, &c, &[]).unwrap();
/// let mut work = [0.0; 3];
/// let p = mixture_params(&mix, &[1.0], 250.0, &mut work).unwrap();
/// let a = pure_a(Family::Srk, &c[0], 250.0).unwrap();
/// assert!((p.a - a).abs() <= 4.0 * f64::EPSILON * a);
/// assert_eq!(p.b, pure_b(Family::Srk, &c[0]).unwrap());
/// ```
///
/// # See also
///
/// [`Mixture::new`] validates component inputs; [`MixParams::reduced`] converts to `A` and `B`;
/// [`crate::pure_da_dt`] computes the pure-component temperature derivative.
///
/// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
///
/// # References
///
/// Method: `docs/methods/mixing.md#mixture_params`.
/// - This crate derives the method; see the method page.
pub fn mixture_params<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
) -> Result<MixParams<T>, Error> {
    let n = mix.count();
    let total = check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_min_len("work", work.len(), MIX_WORK * n)?;
    let family = mix.family;
    let (sq, rest) = work.split_at_mut(n);
    let (dsq, rest) = rest.split_at_mut(n);
    let (sxa, _) = rest.split_at_mut(n);
    let r = gas::<T>();
    let oa = omega_a::<T>(family);
    for (c, (sq_i, dsq_i)) in mix.comps.iter().zip(sq.iter_mut().zip(dsq.iter_mut())) {
        let rtc = r * c.tc;
        let root = (oa * rtc * rtc / c.pc).sqrt();
        let m = crate::eos::m_factor(family, c.omega)?;
        let st = (t / c.tc).sqrt();
        let s = T::ONE + m * (T::ONE - st);
        if s <= T::ZERO {
            return Err(Error::InvalidInput {
                name: "t",
                reason: "1 + m (1 - sqrt(T / Tc)) must be > 0 (far above the critical temperature)",
            });
        }
        *sq_i = root * s;
        *dsq_i = -(root * m) / (T::TWO * c.tc * st);
    }
    let ob = omega_b::<T>(family);
    let (mut a, mut b, mut da) = (T::ZERO, T::ZERO, T::ZERO);
    for (i, (((&xi, c), sxa_i), (&sq_i, &dsq_i))) in x
        .iter()
        .zip(mix.comps)
        .zip(sxa.iter_mut())
        .zip(sq.iter().zip(dsq.iter()))
        .enumerate()
    {
        let mut s = T::ZERO;
        for (j, (&xj, &sq_j)) in x.iter().zip(sq.iter()).enumerate() {
            s = s + xj / total * (T::ONE - mix.kij(i, j)) * sq_j;
        }
        *sxa_i = sq_i * s;
        let xs = xi / total;
        a = a + xs * *sxa_i;
        b = b + xs * (ob * r * c.tc / c.pc);
        da = da + xs * dsq_i * s;
    }
    Ok(MixParams {
        a: value(a)?,
        b: value(b)?,
        da_dt: value(T::TWO * da)?,
    })
}

/// The second temperature derivative of mixture `a` at constant composition.
///
/// `work` needs at least [`MIX_WORK`] `* n` entries. The function uses the same component
/// checks, normalized composition, and component order as [`mixture_params`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, `t`, or `work`, and when a component
/// alpha factor is not positive. Returns [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Build a [`Mixture`], pass mole fractions `x`, a temperature `t` in K, and a scratch slice
/// `work` of at least [`MIX_WORK`] `* n` entries. The call does not allocate.
///
/// # See also
///
/// [`mixture_params`] gives `a`, `b` and the first derivative; [`Mixture::new`] validates
/// component inputs.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture};
/// use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::VanDerWaals, &c, &[]).unwrap();
/// assert_eq!(mixture_d2a_dt2(&mix, &[1.0], 250.0, &mut [0.0; 3]).unwrap(), 0.0);
/// ```
///
/// Further reading: [Combining rules](https://en.wikipedia.org/wiki/Combining_rules).
///
/// # References
///
/// Method: `docs/methods/mixing.md#mixture_d2a_dt2`.
/// - This crate derives the method; see the method page.
pub fn mixture_d2a_dt2<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
) -> Result<T, Error> {
    let n = mix.count();
    let total = check_fractions("x", x, n)?;
    check_positive("t", t)?;
    check_min_len("work", work.len(), MIX_WORK * n)?;
    let (sq, rest) = work.split_at_mut(n);
    let (dsq, rest) = rest.split_at_mut(n);
    let (d2_sqrt_a, _) = rest.split_at_mut(n);
    let r = gas::<T>();
    let oa = omega_a::<T>(mix.family);
    for (c, ((sq_i, dsq_i), d2sq_i)) in mix
        .comps
        .iter()
        .zip(sq.iter_mut().zip(dsq.iter_mut()).zip(d2_sqrt_a.iter_mut()))
    {
        let rtc = r * c.tc;
        let root = (oa * rtc * rtc / c.pc).sqrt();
        let m = crate::eos::m_factor(mix.family, c.omega)?;
        let st = (t / c.tc).sqrt();
        if T::ONE + m * (T::ONE - st) <= T::ZERO {
            return Err(Error::InvalidInput {
                name: "t",
                reason: "1 + m (1 - sqrt(T / Tc)) must be > 0 (far above the critical temperature)",
            });
        }
        *sq_i = root * (T::ONE + m * (T::ONE - st));
        *dsq_i = -(root * m) / (T::TWO * c.tc * st);
        *d2sq_i = (root * m) / (T::from_f64(4.0) * t * c.tc * st);
    }
    let mut result = T::ZERO;
    for (i, (&xi, ((&sq_i, &dsq_i), &d2sq_i))) in x
        .iter()
        .zip(sq.iter().zip(dsq.iter()).zip(d2_sqrt_a.iter()))
        .enumerate()
    {
        let mut row = T::ZERO;
        for (j, (&xj, ((&sq_j, &dsq_j), &d2sq_j))) in x
            .iter()
            .zip(sq.iter().zip(dsq.iter()).zip(d2_sqrt_a.iter()))
            .enumerate()
        {
            let term = d2sq_i * sq_j + T::TWO * dsq_i * dsq_j + sq_i * d2sq_j;
            row = row + (xj / total) * (T::ONE - mix.kij(i, j)) * term;
        }
        result = result + (xi / total) * row;
    }
    value(result)
}

/// `mixture_d2a_dt2` for a measured temperature; the mixture and `x` are exact.
///
/// The input `t` is in K; the result is in the units of the plain function.
///
/// The value is the plain result bit for bit. The standard deviation is first order for
/// independent inputs, with slopes by central differences.
///
/// # Usage
///
/// Use this when an input has a standard deviation; the plain call is unchanged.
///
/// Valid range: every value is finite and in the range of the plain function.
///
/// # Errors
///
/// [`UncertainError::Plain`] for a plain error; [`UncertainError::Unavailable`] when a slope
/// is not single and finite.
///
/// # Examples
///
/// ```
/// use ricemath_cubic_eos::{Component, Family, Mixture, mixing::mixture_d2a_dt2_u, uncertain::Measured};
/// let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
/// let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
/// let r = mixture_d2a_dt2_u(&mix, &[1.0], Measured::new(250.0, 0.5).unwrap(), &mut [0.0; 128]).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// The plain function `mixture_d2a_dt2` and the module [`crate::uncertain`].
///
/// # References
///
/// Same method as `mixture_d2a_dt2`; no separate source.
pub fn mixture_d2a_dt2_u<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    let work = core::cell::RefCell::new(work);
    crate::numeric_slope::scalar_u(
        |a: &[T; 1]| mixture_d2a_dt2(mix, x, a[0], &mut work.borrow_mut()),
        &["t"],
        [t],
    )
}

#[cfg(test)]
mod tests {
    use super::{MIX_WORK, Mixture, mixture_params};
    use crate::eos::{Component, Family, pure_a, pure_b, pure_da_dt};
    use crate::error::Error;

    const C: [Component<f64>; 2] = [
        Component {
            tc: 190.6,
            pc: 4.6e6,
            omega: 0.011,
        },
        Component {
            tc: 425.1,
            pc: 3.8e6,
            omega: 0.2,
        },
    ];

    #[test]
    fn kij_rules() {
        assert!(Mixture::new(Family::Pr, &C, &[0.0, 0.1, 0.1, 0.0]).is_ok());
        for bad in [
            &[0.0, 0.1, 0.2, 0.0][..],
            &[0.1, 0.0, 0.0, 0.0],
            &[0.0, 1.0, 1.0, 0.0],
            &[0.0, f64::NAN, f64::NAN, 0.0],
            &[0.0, 0.1, 0.1],
        ] {
            assert!(matches!(
                Mixture::new(Family::Pr, &C, bad),
                Err(Error::InvalidInput { name: "kij", .. })
            ));
        }
        assert!(matches!(
            Mixture::<f64>::new(Family::Pr, &[], &[]),
            Err(Error::InvalidInput { name: "comps", .. })
        ));
        let m = Mixture::new(Family::Pr, &C, &[]).unwrap();
        assert_eq!(m.kij(1, 0).to_bits(), 0);
        assert_eq!(m.components().len(), 2);
        assert_eq!(m.family(), Family::Pr);
    }

    /// A one-component mixture gives the pure parameters; a split of one component into two
    /// equal parts changes nothing.
    #[test]
    fn pure_limits() {
        let mut work = [0.0; 2 * MIX_WORK];
        let one = Mixture::new(Family::Pr78, &C[1..], &[]).unwrap();
        let p = mixture_params(&one, &[2.0], 300.0, &mut work).unwrap();
        let a = pure_a(Family::Pr78, &C[1], 300.0).unwrap();
        let da = pure_da_dt(Family::Pr78, &C[1], 300.0).unwrap();
        assert!((p.a - a).abs() <= 8.0 * f64::EPSILON * a);
        assert!((p.da_dt - da).abs() <= 8.0 * f64::EPSILON * da.abs());
        assert_eq!(p.b, pure_b(Family::Pr78, &C[1]).unwrap());
        let twin = [C[1], C[1]];
        let two = Mixture::new(Family::Pr78, &twin, &[]).unwrap();
        let q = mixture_params(&two, &[0.3, 0.7], 300.0, &mut work).unwrap();
        assert!((q.a - a).abs() <= 8.0 * f64::EPSILON * a);
    }

    #[test]
    fn input_checks() {
        let m = Mixture::new(Family::Srk, &C, &[]).unwrap();
        let mut work = [0.0; 6];
        let mut short = [0.0; 5];
        for (x, t, name) in [
            (&[0.5, 0.5][..], f64::NAN, "t"),
            (&[0.5], 300.0, "x"),
            (&[0.5, -0.5], 300.0, "x"),
            (&[0.5, 0.5], 1e6, "t"),
        ] {
            assert!(matches!(
                mixture_params(&m, x, t, &mut work),
                Err(Error::InvalidInput { name: n, .. }) if n == name
            ));
        }
        assert!(matches!(
            mixture_params(&m, &[0.5, 0.5], 300.0, &mut short),
            Err(Error::InvalidInput { name: "work", .. })
        ));
    }

    /// Given a two-component Peng-Robinson mixture, when `mixture_d2a_dt2` runs, then the
    /// `d sqrt(a_i)/dT` slots of its scratch slice hold the same bits as the documented slots of
    /// `mixture_params`, and are negative (alpha falls with temperature when `m > 0`).
    #[test]
    fn d2a_dt2_scratch_holds_negative_first_derivative() {
        let m = Mixture::new(Family::Pr, &C, &[]).unwrap();
        let x = [0.4, 0.6];
        let mut wp = [0.0; MIX_WORK * 2];
        let mut wd = [0.0; MIX_WORK * 2];
        mixture_params(&m, &x, 300.0, &mut wp).unwrap();
        super::mixture_d2a_dt2(&m, &x, 300.0, &mut wd).unwrap();
        for (d, p) in wd[2..4].iter().zip(&wp[2..4]) {
            assert!(*d < 0.0, "{d}");
            assert_eq!(d.to_bits(), p.to_bits(), "{d} {p}");
        }
    }
}
