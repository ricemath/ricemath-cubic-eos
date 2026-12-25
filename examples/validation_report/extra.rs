//! Report entries of the functions whose reference rows are in `tests/data/`.
//!
//! Each reader uses the file, the columns and the tolerance of the test of the function in
//! `tests/`. A row outside its tolerance is an error: the report is not written.

use ricemath_cubic_eos::alpha::{
    ALPHA_WORK, AlphaDerivs, AlphaForm, Conditions, alpha_derivs, ln_phi_alpha,
    mixture_ln_phi_alpha, mixture_pressure_alpha, mixture_z_alpha, pressure_alpha, pure_a_derivs,
    z_alpha,
};
use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
use ricemath_cubic_eos::wilson::{
    wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure, wilson_dew_temperature,
    wilson_flash, wilson_vapor_fraction,
};
use ricemath_cubic_eos::{
    Component, Error, Family, Float, MIX_WORK, Mixture, Phase,
};

use super::common::{Report, case};

/// An entry: the function name, the report and the largest `k` of its rows.
pub(crate) type Extra = (&'static str, Report, f64);

pub(crate) const BAD: Error = Error::InvalidInput {
    name: "fixture",
    reason: "invalid report fixture",
};

/// The counts of one function while its rows are replayed.
#[derive(Default)]
pub(crate) struct Tally {
    pub(crate) report: Report,
    pub(crate) k: f64,
}

impl Tally {
    /// A value row: `|got - want| <= bound` where `bound = k * eps * scale`.
    pub(crate) fn value<T: Float>(
        &mut self,
        got: f64,
        want: f64,
        scale: f64,
        k: f64,
    ) -> Result<(), Error> {
        let unit = T::EPSILON.to_f64() * scale;
        let err = (got - want).abs();
        self.report.rows += 1;
        if unit > 0.0 {
            self.report.worst = self.report.worst.max(err / unit);
        }
        self.k = self.k.max(k);
        if err <= k * unit || (unit == 0.0 && err == 0.0) {
            Ok(())
        } else {
            Err(BAD)
        }
    }
    /// A value row with a second (route X) value inside the bound.
    pub(crate) fn x_row(&mut self) {
        self.report.x_rows += 1;
    }
    /// A row that must give an error: the error matches `want` (`InvalidInput:name`, `NoValue`).
    pub(crate) fn error_row(&mut self, want: &str, got: Result<(), Error>) -> Result<(), Error> {
        self.report.rows += 1;
        self.report.error_rows += 1;
        let ok = match (got, want.strip_prefix("InvalidInput:")) {
            (Err(Error::InvalidInput { name, .. }), Some(w)) => name == w,
            (Err(Error::NoValue { .. }), None) => want == "NoValue",
            _ => false,
        };
        if ok { Ok(()) } else { Err(BAD) }
    }
    pub(crate) fn finish(self, name: &'static str) -> Extra {
        (name, self.report, self.k)
    }
}

pub(crate) fn num(s: &str) -> Result<f64, Error> {
    s.parse().map_err(|_| BAD)
}

pub(crate) fn field<'a>(f: &[&'a str], i: usize) -> Result<&'a str, Error> {
    f.get(i).copied().ok_or(BAD)
}

pub(crate) fn nums(s: &str) -> Result<Vec<f64>, Error> {
    s.split(',').map(num).collect()
}

/// The data lines of a reference file: no `#` line, no column line.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
}

pub(crate) fn conv<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|&x| T::from_f64(x)).collect()
}

pub(crate) fn pick<T: Float>(text64: &'static str, text32: &'static str) -> &'static str {
    if T::MANTISSA_DIGITS == 53 { text64 } else { text32 }
}

fn alpha_form<T: Float>(name: &str, p: &[f64]) -> AlphaForm<T> {
    let f = |i: usize| T::from_f64(p.get(i).copied().unwrap_or(f64::NAN));
    match name {
        "rk" => AlphaForm::Rk1949,
        "twu" => AlphaForm::Twu {
            l: f(0),
            m: f(1),
            n: f(2),
        },
        _ => AlphaForm::MathiasCopeman {
            c1: f(0),
            c2: f(1),
            c3: f(2),
        },
    }
}

const ALPHA_NAMES: [&str; 8] = [
    "alpha_derivs",
    "pure_a_derivs",
    "pressure_alpha",
    "z_alpha",
    "ln_phi_alpha",
    "mixture_pressure_alpha",
    "mixture_z_alpha",
    "mixture_ln_phi_alpha",
];

/// The eight functions of `src/alpha.rs` (`tests/alpha.rs`, `tests/data/alpha.tsv`).
pub(crate) fn alpha<T: Float>() -> Result<Vec<Extra>, Error> {
    let tol = if T::MANTISSA_DIGITS == 53 { 1e-9 } else { 2e-3 };
    let k = tol / T::EPSILON.to_f64();
    let mut tallies: Vec<Tally> = ALPHA_NAMES.iter().map(|_| Tally::default()).collect();
    for c in lines(include_str!("../../tests/data/alpha.tsv")) {
        let par = nums(&c.get(3..6).ok_or(BAD)?.join(","))?;
        let fam = if field(&c, 1)? == "Srk" { Family::Srk } else { Family::Pr };
        let fm = alpha_form::<T>(field(&c, 2)?, &par);
        let mut comps: Vec<Component<T>> = Vec::new();
        for s in field(&c, 6)?.split(';') {
            let v = nums(&s.replace(':', ","))?;
            let g = |i: usize| T::from_f64(v.get(i).copied().unwrap_or(f64::NAN));
            comps.push(Component { tc: g(0), pc: g(1), omega: g(2) });
        }
        let x: Vec<T> = conv(&field(&c, 7)?.split(';').map(num).collect::<Result<Vec<_>, _>>()?);
        let kij = num(field(&c, 8)?)?;
        let t = T::from_f64(num(field(&c, 9)?)?);
        let arg = T::from_f64(num(field(&c, 10)?)?);
        let phase = if field(&c, 11)? == "Liquid" { Phase::Liquid } else { Phase::Vapor };
        let idx: usize = field(&c, 12)?.parse().map_err(|_| BAD)?;
        let want = num(field(&c, 13)?)?;
        let n = comps.len();
        let mut kmat = vec![T::ZERO; n * n];
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    if let Some(e) = kmat.get_mut(i * n + j) {
                        *e = T::from_f64(kij);
                    }
                }
            }
        }
        let mix = Mixture::new(fam, &comps, &kmat)?;
        let mut work = vec![T::ZERO; ALPHA_WORK * n];
        let forms = vec![fm; n];
        let cond = Conditions { t, p: arg, phase };
        let c0 = comps.first().ok_or(BAD)?;
        let sel = |d: AlphaDerivs<T>| [d.value, d.d1, d.d2].get(idx).copied().unwrap_or(T::from_f64(f64::NAN));
        let name = field(&c, 0)?;
        let which = ALPHA_NAMES.iter().position(|&m| m == name).ok_or(BAD)?;
        let got = match name {
            "alpha_derivs" => sel(alpha_derivs(fm, c0.tc, t)?),
            "pure_a_derivs" => sel(pure_a_derivs(fam, fm, c0, t)?),
            "pressure_alpha" => pressure_alpha(fam, fm, c0, t, arg)?,
            "z_alpha" => z_alpha(fam, fm, c0, t, arg, phase)?,
            "ln_phi_alpha" => ln_phi_alpha(fam, fm, c0, t, arg, phase)?.0,
            "mixture_pressure_alpha" => mixture_pressure_alpha(&mix, &forms, &x, t, arg, &mut work)?,
            "mixture_z_alpha" => mixture_z_alpha(&mix, &forms, &x, &cond, &mut work)?,
            _ => {
                let mut out = vec![T::ZERO; n];
                mixture_ln_phi_alpha(&mix, &forms, &x, &cond, &mut work, &mut out)?;
                out.get(idx).copied().ok_or(BAD)?
            }
        };
        let tally = tallies.get_mut(which).ok_or(BAD)?;
        tally.value::<T>(got.to_f64(), want, want.abs().max(1e-3), k)?;
    }
    Ok(ALPHA_NAMES
        .iter()
        .zip(tallies)
        .map(|(&n, t)| t.finish(n))
        .collect())
}

/// `mixture_d2a_dt2` (`tests/mixing_d2a.rs`).
pub(crate) fn d2a<T: Float>() -> Result<Vec<Extra>, Error> {
    let mut tally = Tally::default();
    let text = pick::<T>(
        include_str!("../../tests/data/mixing_d2a.tsv"),
        include_str!("../../tests/data/mixing_d2a_f32.tsv"),
    );
    for f in lines(text) {
        let fam = super::common::family(num(field(&f, 1)?)?)?;
        let c = case(num(field(&f, 2)?)?)?;
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let t = T::from_f64(num(field(&f, 3)?)?);
        let x = c.x::<T>();
        let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
        let got = Mixture::new(fam, &comps, &kij).and_then(|m| mixture_d2a_dt2(&m, &x, t, &mut work));
        let e = field(&f, 4)?;
        if e.starts_with("InvalidInput:") {
            tally.error_row(e, got.map(|_| ()))?;
        } else {
            tally.value::<T>(got?.to_f64(), num(e)?, num(field(&f, 5)?)?, num(field(&f, 6)?)?)?;
        }
    }
    Ok(vec![tally.finish("mixture_d2a_dt2")])
}

const WILSON_NAMES: [&str; 4] = [
    "wilson_bubble_pressure",
    "wilson_dew_pressure",
    "wilson_bubble_temperature",
    "wilson_dew_temperature",
];

/// The four saturation functions of `src/wilson.rs` (`tests/wilson_saturation.rs`).
pub(crate) fn wilson_saturation<T: Float>() -> Result<Vec<Extra>, Error> {
    let mut tallies: Vec<Tally> = WILSON_NAMES.iter().map(|_| Tally::default()).collect();
    let text = pick::<T>(
        include_str!("../../tests/data/wilson_saturation.tsv"),
        include_str!("../../tests/data/wilson_saturation_f32.tsv"),
    );
    for v in lines(text) {
        let name = field(&v, 0)?;
        let i = WILSON_NAMES.iter().position(|&n| n == name).ok_or(BAD)?;
        let c = case(num(field(&v, 1)?)?)?;
        let (comps, z) = (c.comps::<T>(), c.x::<T>());
        let arg = T::from_f64(num(field(&v, 2)?)?);
        let got = match i {
            0 => wilson_bubble_pressure(&comps, &z, arg),
            1 => wilson_dew_pressure(&comps, &z, arg),
            2 => wilson_bubble_temperature(&comps, &z, arg),
            _ => wilson_dew_temperature(&comps, &z, arg),
        };
        let tally = tallies.get_mut(i).ok_or(BAD)?;
        let e = field(&v, 3)?;
        if e == "-" {
            let (o, k) = (num(field(&v, 4)?)?, num(field(&v, 6)?)?);
            let g = got?.to_f64();
            tally.value::<T>(g, o, o.abs(), k)?;
            let x = num(field(&v, 7)?)?;
            if (x - o).abs() <= 1e-9 * o.abs() {
                tally.x_row();
            } else {
                return Err(BAD);
            }
        } else {
            tally.error_row(e, got.map(|_| ()))?;
        }
    }
    Ok(WILSON_NAMES.iter().zip(tallies).map(|(&n, t)| t.finish(n)).collect())
}

/// `wilson_flash` and `wilson_vapor_fraction` (`tests/wilson_flash.rs`).
pub(crate) fn wilson_flash_rows<T: Float>() -> Result<Vec<Extra>, Error> {
    let (mut flash, mut fraction) = (Tally::default(), Tally::default());
    let text = pick::<T>(
        include_str!("../../tests/data/wilson_flash.tsv"),
        include_str!("../../tests/data/wilson_flash_f32.tsv"),
    );
    for f in lines(text) {
        if field(&f, 0)? != "wilson_flash" {
            continue;
        }
        let c = case(num(field(&f, 1)?)?)?;
        let (comps, z) = (c.comps::<T>(), c.x::<T>());
        let (t, p) = (T::from_f64(num(field(&f, 2)?)?), T::from_f64(num(field(&f, 3)?)?));
        let want = num(field(&f, 4)?)?;
        let ek = nums(field(&f, 5)?)?;
        if !ek.iter().any(|v| *v < 1.0) || !ek.iter().any(|v| *v > 1.0) {
            continue;
        }
        let n = comps.len();
        let (mut k, mut x, mut y) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
        let v = wilson_flash(&comps, &z, t, p, &mut k, &mut x, &mut y)?.to_f64();
        let scale = want.abs().max(1.0);
        flash.value::<T>(v, want, scale, 32.0)?;
        for (got, col) in [(&k, 5), (&x, 6), (&y, 7)] {
            let ev = nums(field(&f, col)?)?;
            for (g, e) in got.iter().zip(&ev) {
                flash.value::<T>(g.to_f64(), *e, e.abs().max(1.0), 64.0)?;
                // The component values are checks of the same row, not rows of their own.
                flash.report.rows -= 1;
            }
        }
        let mut kout = vec![T::ZERO; n];
        let fr = wilson_vapor_fraction(&comps, &z, t, p, &mut kout)?.to_f64();
        fraction.value::<T>(fr, want, scale, 33.0)?;
    }
    Ok(vec![flash.finish("wilson_flash"), fraction.finish("wilson_vapor_fraction")])
}
