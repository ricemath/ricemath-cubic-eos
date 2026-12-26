//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions do not use this module. A `_u` function takes one [`Measured`] for each
//! real input, in the order of the plain function, and returns an [`Uncertain`] result whose
//! value has the same bits as the plain result. Derivatives are computed in `f64` and rounded
//! once at the end.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation (in the unit of the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The standard deviation must be finite and not negative; the value
    /// is not checked here, the function that receives it checks its range.
    ///
    /// # Usage
    ///
    /// Use this when an input has a standard deviation; the plain call is unchanged.
    /// Pass measured numbers in the order of the plain function.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::uncertain::Measured;
    /// assert!(Measured::new(0.2_f64, 0.01).is_ok());
    /// assert!(Measured::new(0.2_f64, -0.01).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`] and [`crate::uncertain::Uncertain`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measurednew`.
    /// - This crate defines the method; see the method page.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        check_std_dev("", std_dev)?;
        Ok(Self { value, std_dev })
    }

    /// An exact number: standard deviation 0.
    ///
    /// # Usage
    ///
    /// Use this when an input has a standard deviation; the plain call is unchanged.
    /// Pass measured numbers in the order of the plain function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`] and [`crate::uncertain::Uncertain`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredexact`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Use this when an input has a standard deviation; the plain call is unchanged.
    /// Pass measured numbers in the order of the plain function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`] and [`crate::uncertain::Uncertain`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Use this when an input has a standard deviation; the plain call is unchanged.
    /// Pass measured numbers in the order of the plain function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cubic_eos::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`] and [`crate::uncertain::Uncertain`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - This crate defines the method; see the method page.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input,
    /// or comes within 2 standard deviations of a corner of the formula.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with an uncertainty.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: Float> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` is empty when unknown).
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient
/// (the partial derivative for every input, also an exact one).
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives, in the order of the inputs.
    pub gradient: [T; N],
}

fn check_std_dev<T: Float>(input: &'static str, u: T) -> Result<(), UncertainError> {
    if u.is_finite() && u >= T::ZERO {
        Ok(())
    } else {
        Err(UncertainError::BadStdDev { input })
    }
}

/// The range of an input, for the `near_limit` warning.
#[derive(Clone, Copy)]
pub(crate) struct Lim {
    pub name: &'static str,
    pub lo: f64,
    pub lo_open: bool,
    pub hi: f64,
}

impl Lim {
    /// A positive input: range `(0, inf)`.
    pub(crate) const fn positive(name: &'static str) -> Self {
        Self {
            name,
            lo: 0.0,
            lo_open: true,
            hi: f64::INFINITY,
        }
    }

    fn near(&self, x: f64, u: f64) -> bool {
        let lo = x - 2.0 * u;
        let hi = x + 2.0 * u;
        u > 0.0 && (lo < self.lo || (self.lo_open && lo <= self.lo) || hi > self.hi)
    }
}

/// A formula switch near the nominal point: the gradient of each side at the nominal point
/// and the step of the output across the switch.
pub(crate) struct Seam<const N: usize> {
    pub input: &'static str,
    pub grads: [[f64; N]; 2],
    pub step: f64,
}

/// The inputs as `f64` and the validated correlation matrix.
pub(crate) struct Inputs<const N: usize> {
    pub x: [f64; N],
    pub u: [f64; N],
    pub r: [[f64; N]; N],
}

/// Converts and checks the standard deviations and the correlation matrix.
pub(crate) fn prepare<T: Float, const N: usize>(
    names: [&'static str; N],
    x: &[T; N],
    u: &[T; N],
    corr: Option<&[[T; N]; N]>,
) -> Result<Inputs<N>, UncertainError> {
    let mut out = Inputs {
        x: [0.0; N],
        u: [0.0; N],
        r: [[0.0; N]; N],
    };
    for (i, row) in out.r.iter_mut().enumerate() {
        if let Some(d) = row.get_mut(i) {
            *d = 1.0;
        }
    }
    for ((((nm, xv), uv), ox), ou) in names
        .iter()
        .zip(x)
        .zip(u)
        .zip(out.x.iter_mut())
        .zip(out.u.iter_mut())
    {
        check_std_dev(nm, *uv)?;
        *ox = xv.to_f64();
        *ou = uv.to_f64();
    }
    if let Some(m) = corr {
        let bad = |reason| Err(UncertainError::BadCorrelation { reason });
        for (i, (mrow, orow)) in m.iter().zip(out.r.iter_mut()).enumerate() {
            for (j, (mv, ov)) in mrow.iter().zip(orow.iter_mut()).enumerate() {
                let v = mv.to_f64();
                if !v.is_finite() {
                    return bad("has an entry that is not finite");
                }
                let mirror = m
                    .get(j)
                    .and_then(|r| r.get(i))
                    .map_or(f64::NAN, |t| t.to_f64());
                if (v - mirror).abs() > 0.0 {
                    return bad("is not symmetric");
                }
                if i == j && (v - 1.0).abs() > 0.0 {
                    return bad("has a diagonal entry other than 1");
                }
                *ov = v;
            }
        }
        if !positive_semidefinite(out.r) {
            return bad("is not positive semidefinite");
        }
    }
    Ok(out)
}

fn at<const N: usize>(a: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    a.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0.0)
}

fn at1<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

/// Gaussian elimination with a tolerance: a pivot below `-tol` or a zero pivot with a
/// non-zero column means the matrix is not positive semidefinite.
fn positive_semidefinite<const N: usize>(mut a: [[f64; N]; N]) -> bool {
    let tol = 1e-12;
    for k in 0..N {
        let p = at(&a, k, k);
        if p < -tol {
            return false;
        }
        if p <= tol {
            if a.iter()
                .skip(k + 1)
                .any(|row| row.get(k).is_some_and(|v| v.abs() > 1e-9))
            {
                return false;
            }
            continue;
        }
        let pivot = a.get(k).copied().unwrap_or([0.0; N]);
        for row in a.iter_mut().skip(k + 1) {
            let f = row.get(k).copied().unwrap_or(0.0) / p;
            for (v, pv) in row.iter_mut().zip(pivot.iter()).skip(k) {
                *v -= f * pv;
            }
        }
    }
    true
}

fn std_of<const N: usize>(g: &[f64; N], inp: &Inputs<N>) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            var += at1(g, i) * at1(g, j) * at1(&inp.u, i) * at1(&inp.u, j) * at(&inp.r, i, j);
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}

/// Builds the result from the value, the full gradient, the limits and an optional seam.
pub(crate) fn assemble<T: Float, const N: usize>(
    value: T,
    inp: &Inputs<N>,
    grad: [f64; N],
    lims: [Lim; N],
    seam: Option<Seam<N>>,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut grad = grad;
    let mut warning = None;
    for (i, lim) in lims.iter().enumerate() {
        let (xi, ui) = (at1(&inp.x, i), at1(&inp.u, i));
        if lim.near(xi, ui) && ui > 0.0 {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: lim.name,
            });
            break;
        }
    }
    let mut std = std_of(&grad, inp);
    if let Some(sm) = seam {
        let s0 = std_of(&sm.grads[0], inp);
        let s1 = std_of(&sm.grads[1], inp);
        let (u, side) = if s0 >= s1 { (s0, 0) } else { (s1, 1) };
        if sm.step <= 0.01 * u {
            let total = u + sm.step;
            let scale = if u > 0.0 { total / u } else { 1.0 };
            for (g, s) in grad
                .iter_mut()
                .zip(sm.grads.get(side).into_iter().flatten())
            {
                *g = s * scale;
            }
            std = total;
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: sm.input,
            });
        } else {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the formula changes within 2 standard deviations and the output steps",
            }));
        }
    }
    let std_t = T::from_f64(std);
    if !std_t.is_finite() || grad.iter().any(|g| !T::from_f64(*g).is_finite()) {
        return Err(UncertainError::Plain(Error::NoValue {
            reason: "std_dev or gradient is not finite",
        }));
    }
    let mut g_t = [T::ZERO; N];
    for (t, g) in g_t.iter_mut().zip(grad.iter()) {
        *t = T::from_f64(*g);
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: std_t,
            warning,
        },
        gradient: g_t,
    })
}

/// The range of an input without a limit.
pub(crate) const FREE: f64 = f64::INFINITY;

/// A result with no seam: checks the inputs, calls the plain function, then gives the
/// gradient of the exact derivative `f` of the formula evaluated at the nominal inputs.
pub(crate) fn smooth<T: Float, const N: usize>(
    names: [&'static str; N],
    lims: [Lim; N],
    x: &[T; N],
    std_dev: &[T; N],
    corr: Option<&[[T; N]; N]>,
    plain: impl FnOnce() -> Result<T, Error>,
    f: impl FnOnce([crate::dual::D<N>; N]) -> crate::dual::D<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let inp = prepare(names, x, std_dev, corr)?;
    let v = plain()?;
    let g = f(crate::dual::D::vars(inp.x)).d;
    assemble(v, &inp, g, lims, None)
}

impl Lim {
    /// An input with no range limit.
    pub(crate) const fn free(name: &'static str) -> Self {
        Self {
            name,
            lo: -FREE,
            lo_open: false,
            hi: FREE,
        }
    }
}
