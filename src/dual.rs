//! A private forward-mode derivative type for the `_propagate` forms.
//!
//! `D<N>` holds an `f64` value and its `N` partial derivatives. Every operation applies the
//! exact chain rule; there is no finite difference and no comparison that drops a derivative.

use core::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy)]
pub(crate) struct D<const N: usize> {
    pub v: f64,
    pub d: [f64; N],
}

fn lin<const N: usize>(a: [f64; N], ca: f64, b: [f64; N], cb: f64) -> [f64; N] {
    let mut out = [0.0; N];
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = ca * x + cb * y;
    }
    out
}

impl<const N: usize> D<N> {
    /// A constant.
    pub(crate) fn c(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }

    /// The input number `i` of the function.
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        if let Some(s) = d.get_mut(i) {
            *s = 1.0;
        }
        Self { v, d }
    }

    /// The `N` inputs as variables.
    pub(crate) fn vars(x: [f64; N]) -> [Self; N] {
        let mut i = 0;
        x.map(|v| {
            let r = Self::var(v, i);
            i += 1;
            r
        })
    }

    fn chain(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            d: lin(self.d, slope, [0.0; N], 0.0),
        }
    }

    pub(crate) fn sqrt(self) -> Self {
        let s = libm::sqrt(self.v);
        self.chain(s, 0.5 / s)
    }

    pub(crate) fn exp(self) -> Self {
        let e = libm::exp(self.v);
        self.chain(e, e)
    }

    pub(crate) fn ln(self) -> Self {
        self.chain(libm::log(self.v), 1.0 / self.v)
    }

    /// `self^e` for `self > 0`, as the plain code computes it: `exp(e ln self)`.
    pub(crate) fn pow(self, e: Self) -> Self {
        (e * self.ln()).exp()
    }
}

impl<const N: usize> Add for D<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            v: self.v + o.v,
            d: lin(self.d, 1.0, o.d, 1.0),
        }
    }
}

impl<const N: usize> Sub for D<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            d: lin(self.d, 1.0, o.d, -1.0),
        }
    }
}

impl<const N: usize> Mul for D<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            d: lin(self.d, o.v, o.d, self.v),
        }
    }
}

impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        Self {
            v: self.v / o.v,
            d: lin(self.d, 1.0 / o.v, o.d, -self.v / (o.v * o.v)),
        }
    }
}

impl<const N: usize> Neg for D<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            d: lin(self.d, -1.0, [0.0; N], 0.0),
        }
    }
}
