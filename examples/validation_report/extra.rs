//! Report entries of the functions whose reference rows are in `tests/data/`.
//!
//! Each reader uses the file, the columns and the tolerance of the test of the function in
//! `tests/`. A row outside its tolerance is an error: the report is not written.

use ricemath_cubic_eos::alpha::{
    ALPHA_WORK, AlphaDerivs, AlphaForm, Conditions, alpha_derivs, ln_phi_alpha,
    mixture_ln_phi_alpha, mixture_pressure_alpha, mixture_z_alpha, pressure_alpha, pure_a_derivs,
    z_alpha,
};
use ricemath_cubic_eos::envelope::{
    CriticalPoint, EnvelopeBranch, EnvelopeOptions, EnvelopePoint, FullEnvelopeOptions,
    critical_point, critical_point_from, critical_work_size, full_envelope_work_size,
    full_phase_envelope, phase_envelope, phase_envelope_with_options,
};
use ricemath_cubic_eos::flash_energy::{EnergyFlashInput, IdealGasCp, ph_flash, ps_flash};
use ricemath_cubic_eos::flash_stable::pt_flash_stable;
use ricemath_cubic_eos::fugacity::{
    SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure, saturation_temperature,
    saturation_z, stability_test, tangent_plane_distance,
};
use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
use ricemath_cubic_eos::mixing_ge::{
    GE_WORK, KijModel, MixtureGe, huron_vidal_params, ln_phi_ge, vdw_asym_params,
    wong_sandler_params,
};
use ricemath_cubic_eos::wilson::{
    wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure, wilson_dew_temperature,
    wilson_flash, wilson_vapor_fraction,
};
use ricemath_cubic_eos::{Component, Error, Family, Float, MIX_WORK, Mixture, Phase, z_phase};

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
        self.report.rows += 1;
        self.check::<T>(got, want, scale, k)
    }
    /// A further value of a row that is already counted.
    pub(crate) fn check<T: Float>(
        &mut self,
        got: f64,
        want: f64,
        scale: f64,
        k: f64,
    ) -> Result<(), Error> {
        let unit = T::EPSILON.to_f64() * scale;
        let err = (got - want).abs();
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

/// A small index as `f64`.
fn as_f64(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(u32::MAX))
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
    if T::MANTISSA_DIGITS == 53 {
        text64
    } else {
        text32
    }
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

/// The `n * n` matrix of interaction parameters with `kij` off the diagonal.
fn uniform_kmat<T: Float>(n: usize, kij: f64) -> Vec<T> {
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
    kmat
}

/// The eight functions of `src/alpha.rs` (`tests/alpha.rs`, `tests/data/alpha.tsv`).
pub(crate) fn alpha<T: Float>() -> Result<Vec<Extra>, Error> {
    let tol = if T::MANTISSA_DIGITS == 53 { 1e-9 } else { 2e-3 };
    let k = tol / T::EPSILON.to_f64();
    let mut tallies: Vec<Tally> = ALPHA_NAMES.iter().map(|_| Tally::default()).collect();
    for c in lines(include_str!("../../tests/data/alpha.tsv")) {
        let par = nums(&c.get(3..6).ok_or(BAD)?.join(","))?;
        let fam = if field(&c, 1)? == "Srk" {
            Family::Srk
        } else {
            Family::Pr
        };
        let fm = alpha_form::<T>(field(&c, 2)?, &par);
        let mut comps: Vec<Component<T>> = Vec::new();
        for s in field(&c, 6)?.split(';') {
            let v = nums(&s.replace(':', ","))?;
            let g = |i: usize| T::from_f64(v.get(i).copied().unwrap_or(f64::NAN));
            comps.push(Component {
                tc: g(0),
                pc: g(1),
                omega: g(2),
            });
        }
        let x: Vec<T> = conv(
            &field(&c, 7)?
                .split(';')
                .map(num)
                .collect::<Result<Vec<_>, _>>()?,
        );
        let kij = num(field(&c, 8)?)?;
        let t = T::from_f64(num(field(&c, 9)?)?);
        let arg = T::from_f64(num(field(&c, 10)?)?);
        let phase = if field(&c, 11)? == "Liquid" {
            Phase::Liquid
        } else {
            Phase::Vapor
        };
        let idx: usize = field(&c, 12)?.parse().map_err(|_| BAD)?;
        let want = num(field(&c, 13)?)?;
        let n = comps.len();
        let kmat = uniform_kmat::<T>(n, kij);
        let mix = Mixture::new(fam, &comps, &kmat)?;
        let mut work = vec![T::ZERO; ALPHA_WORK * n];
        let forms = vec![fm; n];
        let cond = Conditions { t, p: arg, phase };
        let c0 = comps.first().ok_or(BAD)?;
        let sel = |d: AlphaDerivs<T>| {
            [d.value, d.d1, d.d2]
                .get(idx)
                .copied()
                .unwrap_or(T::from_f64(f64::NAN))
        };
        let name = field(&c, 0)?;
        let which = ALPHA_NAMES.iter().position(|&m| m == name).ok_or(BAD)?;
        let got = match name {
            "alpha_derivs" => sel(alpha_derivs(fm, c0.tc, t)?),
            "pure_a_derivs" => sel(pure_a_derivs(fam, fm, c0, t)?),
            "pressure_alpha" => pressure_alpha(fam, fm, c0, t, arg)?,
            "z_alpha" => z_alpha(fam, fm, c0, t, arg, phase)?,
            "ln_phi_alpha" => ln_phi_alpha(fam, fm, c0, t, arg, phase)?.0,
            "mixture_pressure_alpha" => {
                mixture_pressure_alpha(&mix, &forms, &x, t, arg, &mut work)?
            }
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
        let got =
            Mixture::new(fam, &comps, &kij).and_then(|m| mixture_d2a_dt2(&m, &x, t, &mut work));
        let e = field(&f, 4)?;
        if e.starts_with("InvalidInput:") {
            tally.error_row(e, got.map(|_| ()))?;
        } else {
            tally.value::<T>(
                got?.to_f64(),
                num(e)?,
                num(field(&f, 5)?)?,
                num(field(&f, 6)?)?,
            )?;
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
    Ok(WILSON_NAMES
        .iter()
        .zip(tallies)
        .map(|(&n, t)| t.finish(n))
        .collect())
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
        let (t, p) = (
            T::from_f64(num(field(&f, 2)?)?),
            T::from_f64(num(field(&f, 3)?)?),
        );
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
                flash.check::<T>(g.to_f64(), *e, e.abs().max(1.0), 64.0)?;
            }
        }
        let mut kout = vec![T::ZERO; n];
        let fr = wilson_vapor_fraction(&comps, &z, t, p, &mut kout)?.to_f64();
        fraction.value::<T>(fr, want, scale, 33.0)?;
    }
    Ok(vec![
        flash.finish("wilson_flash"),
        fraction.finish("wilson_vapor_fraction"),
    ])
}

/// `saturation_pressure`, `saturation_temperature`, `saturation_z` (`tests/pure_saturation.rs`).
pub(crate) fn pure_saturation<T: Float>() -> Result<Vec<Extra>, Error> {
    const NAMES: [&str; 3] = [
        "saturation_pressure",
        "saturation_temperature",
        "saturation_z",
    ];
    let mut tallies: Vec<Tally> = NAMES.iter().map(|_| Tally::default()).collect();
    let text = pick::<T>(
        include_str!("../../tests/data/pure_saturation.tsv"),
        include_str!("../../tests/data/pure_saturation_f32.tsv"),
    );
    for v in lines(text) {
        let name = field(&v, 0)?;
        let i = NAMES.iter().position(|&n| n == name).ok_or(BAD)?;
        let c = Component {
            tc: T::from_f64(num(field(&v, 2)?)?),
            pc: T::from_f64(num(field(&v, 3)?)?),
            omega: T::from_f64(num(field(&v, 4)?)?),
        };
        let family = super::common::family(num(field(&v, 1)?)?)?;
        let arg = T::from_f64(num(field(&v, 5)?)?);
        let result = match i {
            0 => saturation_pressure(family, &c, arg),
            1 => saturation_temperature(family, &c, arg),
            _ => {
                let which: usize = field(&v, 6)?.parse().map_err(|_| BAD)?;
                saturation_z(family, &c, arg).and_then(|z| z.get(which).copied().ok_or(BAD))
            }
        };
        let tally = tallies.get_mut(i).ok_or(BAD)?;
        let e = field(&v, 7)?;
        if e == "-" {
            let (o, scale, k, x) = (
                num(field(&v, 8)?)?,
                num(field(&v, 9)?)?,
                num(field(&v, 10)?)?,
                num(field(&v, 11)?)?,
            );
            let got = result?.to_f64();
            tally.value::<T>(got, o, scale, k)?;
            if (x - o).abs() <= 1e-9 * o.abs() {
                tally.x_row();
            } else {
                return Err(BAD);
            }
        } else {
            tally.error_row(e, result.map(|_| ()))?;
        }
    }
    Ok(NAMES
        .iter()
        .zip(tallies)
        .map(|(&n, t)| t.finish(n))
        .collect())
}

/// `bubble_pressure` and `dew_pressure` (`tests/mix_saturation.rs`).
pub(crate) fn mix_saturation<T: Float>() -> Result<Vec<Extra>, Error> {
    let (mut bubble, mut dew) = (Tally::default(), Tally::default());
    let text = pick::<T>(
        include_str!("../../tests/data/mix_saturation.tsv"),
        include_str!("../../tests/data/mix_saturation_f32.tsv"),
    );
    for v in lines(text) {
        let j: usize = field(&v, 2)?.parse().map_err(|_| BAD)?;
        let c = case(3.0)?;
        let (lo, hi) = *[(0, 2), (1, 3), (2, 4), (1, 4)].get(j).ok_or(BAD)?;
        let all = c.comps::<T>();
        let comps = all.get(lo..hi).ok_or(BAD)?.to_vec();
        let mut feed = vec![T::ONE; hi - lo];
        let kij = c.kij::<T>();
        let mix = Mixture::new(super::common::family(num(field(&v, 1)?)?)?, &comps, &kij)?;
        let n = comps.len();
        let mut work = vec![T::ZERO; SATURATION_WORK * n];
        let mut out = vec![T::ZERO; n];
        let mut t = T::from_f64(num(field(&v, 3)?)?);
        let e = field(&v, 4)?;
        match e {
            "InvalidInput:x" => {
                if let Some(first) = feed.first_mut() {
                    *first = -T::ONE;
                }
            }
            "InvalidInput:t" => t = T::ZERO,
            "InvalidInput:work" => work.truncate(work.len() - 1),
            "InvalidInput:y" => out.truncate(n - 1),
            "NoValue" => t = T::from_f64(1000.0),
            _ => (),
        }
        let is_dew = field(&v, 0)? == "dew_pressure";
        let result = if is_dew {
            dew_pressure(&mix, &feed, t, &mut work, &mut out)
        } else {
            bubble_pressure(&mix, &feed, t, &mut work, &mut out)
        };
        let tally = if is_dew { &mut dew } else { &mut bubble };
        if e != "-" {
            tally.error_row(e, result.map(|_| ()))?;
            continue;
        }
        let p = result?;
        let k = num(field(&v, 6)?)?;
        tally.report.rows += 1;
        tally.report.x_rows += 1;
        for ((got, o), x) in core::iter::once(&p)
            .chain(&out)
            .zip(field(&v, 5)?.split(','))
            .zip(field(&v, 7)?.split(','))
        {
            let (o, x) = (num(o)?, num(x)?);
            tally.check::<T>(got.to_f64(), o, o.abs(), k)?;
            if (x - o).abs() > 1e-8 * o.abs() {
                return Err(BAD);
            }
        }
    }
    Ok(vec![
        bubble.finish("bubble_pressure"),
        dew.finish("dew_pressure"),
    ])
}

/// `tangent_plane_distance` and `stability_test` (`tests/stability.rs`).
pub(crate) fn stability<T: Float>() -> Result<Vec<Extra>, Error> {
    let (mut tpd, mut stab) = (Tally::default(), Tally::default());
    let text = pick::<T>(
        include_str!("../../tests/data/stability.tsv"),
        include_str!("../../tests/data/stability_f32.tsv"),
    );
    for f in lines(text) {
        let c = case(num(field(&f, 2)?)?)?;
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(super::common::family(num(field(&f, 1)?)?)?, &comps, &kij)?;
        let n = comps.len();
        let mut z = c.x::<T>();
        let mut w: Vec<T> = z.iter().rev().copied().collect();
        let mut t = T::from_f64(num(field(&f, 3)?)?);
        let mut p = T::from_f64(num(field(&f, 4)?)?);
        let mut work = vec![T::ZERO; 6 * n + 1];
        let mut out = vec![T::from_f64(-99.0); n + 1];
        let (mut wl, mut ol) = (6 * n, n);
        let e = field(&f, 5)?;
        match e {
            "InvalidInput:z" => z.fill(T::ZERO),
            "InvalidInput:w" => w.fill(T::ZERO),
            "InvalidInput:t" => t = T::ZERO,
            "InvalidInput:p" => p = T::ZERO,
            "InvalidInput:work" => wl = 0,
            "InvalidInput:out" => ol = 0,
            _ => {}
        }
        let is_stab = field(&f, 0)? == "stability_test";
        let wk = work.get_mut(..wl).ok_or(BAD)?;
        let result = if is_stab {
            stability_test(&mix, &z, t, p, wk, out.get_mut(..ol).ok_or(BAD)?)
        } else {
            tangent_plane_distance(&mix, &z, &w, t, p, wk)
        };
        let tally = if is_stab { &mut stab } else { &mut tpd };
        if e != "-" {
            tally.error_row(e, result.map(|_| ()))?;
            continue;
        }
        let (o, scale, k, x) = (
            num(field(&f, 6)?)?,
            num(field(&f, 7)?)?,
            num(field(&f, 8)?)?,
            num(field(&f, 9)?)?,
        );
        let value = result?.to_f64();
        tally.value::<T>(value, o, scale, k)?;
        if (value - x).abs() <= k * T::EPSILON.to_f64() * scale + 1e-7 * scale.max(1.0) {
            tally.x_row();
        } else {
            return Err(BAD);
        }
    }
    Ok(vec![
        tpd.finish("tangent_plane_distance"),
        stab.finish("stability_test"),
    ])
}

const PAIRS: [[(f64, f64, f64); 2]; 2] = [
    [(190.564, 4.5992e6, 0.01142), (425.125, 3.796e6, 0.201)],
    [(304.13, 7.3773e6, 0.22394), (369.83, 4.248e6, 0.1523)],
];
const KA: [f64; 4] = [0.0, 0.03, 0.01, 0.0];
const KB: [f64; 4] = [0.0, 1.0e-4, -5.0e-5, 0.0];
const KC: [f64; 4] = [0.0, 2.0, -1.0, 0.0];
const MARGULES: f64 = 0.3;

/// The four functions of `src/mixing_ge.rs` (`tests/mixing_ge.rs`, `tests/data/mixing_ge.tsv`).
/// The bound of the test is `rel |o| + abs`, written here as `k eps scale` with
/// `k = rel / eps` and `scale = |o| + abs / rel`.
pub(crate) fn mixing_ge<T: Float>() -> Result<Vec<Extra>, Error> {
    const NAMES: [&str; 4] = [
        "vdw_asym_params",
        "huron_vidal_params",
        "wong_sandler_params",
        "ln_phi_ge",
    ];
    let (rel, abs) = if T::MANTISSA_DIGITS == 53 {
        (1e-9, 1e-12)
    } else {
        (1e-3, 1e-5)
    };
    let k = rel / T::EPSILON.to_f64();
    let mut tallies: Vec<Tally> = NAMES.iter().map(|_| Tally::default()).collect();
    for f in lines(include_str!("../../tests/data/mixing_ge.tsv")) {
        let name = field(&f, 0)?;
        let which = NAMES.iter().position(|&n| n == name).ok_or(BAD)?;
        let fam = match field(&f, 1)? {
            "1" => Family::Srk,
            "2" => Family::Pr,
            _ => Family::Pr78,
        };
        let pair: usize = field(&f, 2)?.parse().map_err(|_| BAD)?;
        let c: Vec<Component<T>> = PAIRS
            .get(pair)
            .ok_or(BAD)?
            .iter()
            .map(|&(tc, pc, omega)| Component {
                tc: T::from_f64(tc),
                pc: T::from_f64(pc),
                omega: T::from_f64(omega),
            })
            .collect();
        let (ka, kb, kc) = (conv::<T>(&KA), conv::<T>(&KB), conv::<T>(&KC));
        let mix = MixtureGe::new(fam, &c, KijModel::new(2, &ka, &kb, &kc)?)?;
        let x1 = num(field(&f, 5)?)?;
        let x = conv::<T>(&[x1, 1.0 - x1]);
        let t = T::from_f64(num(field(&f, 3)?)?);
        let p = T::from_f64(num(field(&f, 4)?)?);
        let mut work = [T::ZERO; 2 * GE_WORK];
        let rt = 8.314_462_618_153_24 * t.to_f64();
        let ge = T::from_f64(rt * MARGULES * x1 * (1.0 - x1));
        let lng = conv::<T>(&[MARGULES * (1.0 - x1) * (1.0 - x1), MARGULES * x1 * x1]);
        let params = match field(&f, 6)? {
            "vdw" => vdw_asym_params(&mix, &x, t, &mut work)?,
            "hv" => huron_vidal_params(&mix, &x, t, ge, &lng, &mut work)?,
            _ => wong_sandler_params(&mix, &x, t, ge, &lng, &mut work)?,
        };
        let o = f
            .get(7..)
            .ok_or(BAD)?
            .iter()
            .map(|s| num(s))
            .collect::<Result<Vec<_>, _>>()?;
        let o = |i: usize| o.get(i).copied().ok_or(BAD);
        let sc = |v: f64| v.abs() + abs / rel;
        let tally = tallies.get_mut(which).ok_or(BAD)?;
        if which == 3 {
            let mut out = [T::ZERO; 2];
            ln_phi_ge(&mix, &params, t, p, T::from_f64(o(2)?), &work, &mut out)?;
            tally.value::<T>(out[0].to_f64(), o(0)?, sc(o(0)?), k)?;
            tally.check::<T>(out[1].to_f64(), o(1)?, sc(o(1)?), k)?;
        } else {
            tally.value::<T>(params.a.to_f64(), o(0)?, sc(o(0)?), k)?;
            tally.check::<T>(params.b.to_f64(), o(1)?, sc(o(1)?), k)?;
            let r = params.reduced(t, p);
            let z = z_phase(mix.family(), r.a, r.b, Phase::Vapor)?;
            tally.check::<T>(z.to_f64(), o(2)?, sc(o(2)?), k)?;
        }
    }
    Ok(NAMES
        .iter()
        .zip(tallies)
        .map(|(&n, t)| t.finish(n))
        .collect())
}

/// `ph_flash` and `ps_flash` (`tests/flash_energy.rs`): the temperature, the vapor fraction, the
/// two roots and both phase compositions. The bound is `abs + rel |o|`, written as `k eps scale`.
pub(crate) fn flash_energy<T: Float>() -> Result<Vec<Extra>, Error> {
    let (rel, abs) = if T::MANTISSA_DIGITS == 53 {
        (2e-8, 1e-8)
    } else {
        (3e-3, 3e-4)
    };
    let k = rel / T::EPSILON.to_f64();
    let sc = |v: f64| v.abs() + abs / rel;
    let (mut ph, mut ps) = (Tally::default(), Tally::default());
    let text = pick::<T>(
        include_str!("../../tests/data/flash_energy.tsv"),
        include_str!("../../tests/data/flash_energy_f32.tsv"),
    );
    for f in lines(text) {
        let c = case(num(field(&f, 2)?)?)?;
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(super::common::family(num(field(&f, 1)?)?)?, &comps, &kij)?;
        let n = comps.len();
        let coeffs: Vec<[T; 3]> = (0..n)
            .map(|i| {
                let c0 = 30.0 + 5.0 * as_f64(i);
                [T::from_f64(c0), T::from_f64(0.01), T::from_f64(0.00001)]
            })
            .collect();
        let cp: Vec<IdealGasCp<'_, T>> = coeffs
            .iter()
            .enumerate()
            .map(|(i, coefficients)| IdealGasCp {
                coefficients,
                t_ref: T::from_f64(300.0),
                p_ref: T::from_f64(1e5),
                h_ref: T::from_f64(100.0 * as_f64(i)),
                s_ref: T::from_f64(as_f64(i)),
            })
            .collect();
        let t = num(field(&f, 4)?)?;
        let input = EnergyFlashInput {
            p: T::from_f64(num(field(&f, 5)?)?),
            target: T::from_f64(num(field(&f, 6)?)?),
            t_min: T::from_f64(t * 0.95),
            t_max: T::from_f64(t * 1.05),
        };
        let mut work = vec![T::ZERO; 6 * n];
        let mut x = vec![T::from_f64(-1.0); n + 1];
        let mut y = x.clone();
        let z = c.x::<T>();
        let entropy = field(&f, 0)? == "ps_flash";
        let r = if entropy {
            ps_flash(&mix, &z, &cp, input, &mut work, &mut x, &mut y)?
        } else {
            ph_flash(&mix, &z, &cp, input, &mut work, &mut x, &mut y)?
        };
        let tally = if entropy { &mut ps } else { &mut ph };
        tally.report.rows += 1;
        for (got, col) in [
            (r.t.to_f64(), 4),
            (r.flash.v.to_f64(), 8),
            (r.flash.z_liquid.to_f64(), 9),
            (r.flash.z_vapor.to_f64(), 10),
        ] {
            let o = if col == 4 { t } else { num(field(&f, col)?)? };
            tally.check::<T>(got, o, sc(o), k)?;
        }
        for (actual, col) in [(&x, 11), (&y, 12)] {
            for (got, want) in actual.iter().zip(field(&f, col)?.split('~')) {
                let o = num(want)?;
                tally.check::<T>(got.to_f64(), o, sc(o), k)?;
            }
        }
    }
    Ok(vec![ph.finish("ph_flash"), ps.finish("ps_flash")])
}

/// `pt_flash_stable` (`tests/flash_stable.rs`, `tests/data/flash_stable.tsv`).
pub(crate) fn flash_stable<T: Float>() -> Result<Vec<Extra>, Error> {
    let precision = if T::MANTISSA_DIGITS == 53 { "64" } else { "32" };
    let mut tally = Tally::default();
    for f in lines(include_str!("../../tests/data/flash_stable.tsv")) {
        if field(&f, 5)? != precision {
            continue;
        }
        let c = case(num(field(&f, 2)?)?)?;
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(super::common::family(num(field(&f, 1)?)?)?, &comps, &kij)?;
        let n = comps.len();
        let (mut work, mut x, mut y) = (
            vec![T::ZERO; n * n + 12 * n],
            vec![T::ZERO; n],
            vec![T::ZERO; n],
        );
        let r = pt_flash_stable(
            &mix,
            &c.x::<T>(),
            T::from_f64(num(field(&f, 3)?)?),
            T::from_f64(num(field(&f, 4)?)?),
            &mut work,
            &mut x,
            &mut y,
        )?;
        let k = num(field(&f, 6)?)?;
        let actual: Vec<f64> = [r.v, r.z_liquid, r.z_vapor]
            .into_iter()
            .chain(x)
            .chain(y)
            .map(Float::to_f64)
            .collect();
        tally.report.rows += 1;
        for (col, is_x) in [(7, false), (8, true)] {
            for (a, b) in actual.iter().zip(nums(field(&f, col)?)?) {
                tally.check::<T>(*a, b, b.abs(), k)?;
            }
            if is_x {
                tally.report.x_rows += 1;
            }
        }
    }
    Ok(vec![tally.finish("pt_flash_stable")])
}

/// The rows of `phase_envelope` and `phase_envelope_with_options` of one precision, in group order.
fn envelope_rows(precision: &str) -> Vec<Vec<&'static str>> {
    let mut rows: Vec<Vec<&'static str>> = include_str!("../../tests/data/envelope.tsv")
        .lines()
        .filter(|l| {
            l.starts_with("phase_envelope\t") || l.starts_with("phase_envelope_with_options\t")
        })
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f.get(4).copied() == Some(precision))
        .collect();
    rows.sort_by(|a, b| {
        [0, 1, 3, 5]
            .iter()
            .map(|&i| a.get(i).cmp(&b.get(i)))
            .find(|o| o.is_ne())
            .unwrap_or(core::cmp::Ordering::Equal)
    });
    rows
}

/// `phase_envelope` and `phase_envelope_with_options` (`tests/envelope.rs`).
pub(crate) fn envelope<T: Float>() -> Result<Vec<Extra>, Error> {
    let precision = if T::MANTISSA_DIGITS == 53 { "64" } else { "32" };
    let rows = envelope_rows(precision);
    let (mut plain, mut with) = (Tally::default(), Tally::default());
    for group in rows.chunks_exact(8) {
        let first = group.first().ok_or(BAD)?;
        let c = case(2.0)?;
        let comps = c.comps::<T>();
        let mix = Mixture::new(super::common::family(num(field(first, 1)?)?)?, &comps, &[])?;
        let n = comps.len();
        let m = n + 2;
        let mut work = vec![T::ZERO; m * m + 8 * m + 7 * n];
        let mut points = [EnvelopePoint::default(); 8];
        let mut incipient = vec![T::ZERO; 8 * n];
        let is_plain = field(first, 0)? == "phase_envelope";
        if is_plain {
            phase_envelope(
                &mix,
                &c.x::<T>(),
                T::from_f64(180.0),
                &mut work,
                &mut points,
                &mut incipient,
            )
            .map_err(|e| e.error)?;
        } else {
            let options = EnvelopeOptions {
                points: 8,
                branch: if field(first, 3)? == "0" {
                    EnvelopeBranch::Bubble
                } else {
                    EnvelopeBranch::Dew
                },
                ..EnvelopeOptions::default()
            };
            phase_envelope_with_options(
                &mix,
                &c.x::<T>(),
                T::from_f64(180.0),
                options,
                &mut work,
                &mut points,
                &mut incipient,
            )
            .map_err(|e| e.error)?;
        }
        let tally = if is_plain { &mut plain } else { &mut with };
        for (index, fields) in group.iter().enumerate() {
            let pt = points.get(index).ok_or(BAD)?;
            let chunk = incipient.get(index * n..(index + 1) * n).ok_or(BAD)?;
            let actual: Vec<T> = [pt.t, pt.p]
                .into_iter()
                .chain(chunk.iter().copied())
                .collect();
            let k = num(field(fields, 6)?)?;
            tally.report.rows += 1;
            tally.report.x_rows += 1;
            for column in [7, 8] {
                for (a, b) in actual.iter().zip(nums(field(fields, column)?)?) {
                    tally.check::<T>(a.to_f64(), b, b.abs(), k)?;
                }
            }
        }
    }
    Ok(vec![
        plain.finish("phase_envelope"),
        with.finish("phase_envelope_with_options"),
    ])
}

/// One solve of `critical`: `which` 0 is `critical_point`, 1 `critical_point_from`, else the
/// critical point of `full_phase_envelope`.
fn critical_solve<T: Float>(
    which: usize,
    mix: &Mixture<'_, T>,
    z: &[T],
    want: [f64; 3],
) -> Result<CriticalPoint<T>, Error> {
    let n = mix.count();
    let mut work = vec![T::ZERO; critical_work_size(n)];
    Ok(match which {
        0 => critical_point(mix, z, &mut work)?,
        1 => critical_point_from(
            mix,
            z,
            (T::from_f64(want[0] * 1.01), T::from_f64(want[2] * 1.01)),
            &mut work,
        )?,
        _ => {
            let mut points = vec![EnvelopePoint::default(); 4001];
            let mut inc = vec![T::ZERO; 4001 * n];
            let mut work = vec![T::ZERO; full_envelope_work_size(n)];
            let options = FullEnvelopeOptions {
                step: T::ONE / T::from_f64(32.0),
                points: 2000,
            };
            full_phase_envelope(
                mix,
                z,
                T::from_f64(want[0] * 0.46),
                options,
                &mut work,
                &mut points,
                &mut inc,
            )
            .map_err(|e| e.error)?
            .critical
        }
    })
}

/// The critical point functions and the workspace sizes (`tests/critical_scratch.rs`,
/// `tests/data/critical_replay.tsv`). The test bound is `1e-5` relative.
pub(crate) fn critical<T: Float>() -> Result<Vec<Extra>, Error> {
    const NAMES: [&str; 5] = [
        "critical_point",
        "critical_point_from",
        "full_phase_envelope",
        "critical_work_size",
        "full_envelope_work_size",
    ];
    let mut tallies: Vec<Tally> = NAMES.iter().map(|_| Tally::default()).collect();
    let k = 1e-5 / T::EPSILON.to_f64();
    for f in include_str!("../../tests/data/critical_replay.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
    {
        let name = field(&f, 0)?;
        let Some(which) = NAMES.iter().position(|&n| n == name) else {
            continue;
        };
        let tally = tallies.get_mut(which).ok_or(BAD)?;
        if which >= 3 {
            let n: usize = field(&f, 2)?.parse().map_err(|_| BAD)?;
            let want: usize = field(&f, 3)?.parse().map_err(|_| BAD)?;
            let got = if which == 3 {
                critical_work_size(n)
            } else {
                full_envelope_work_size(n)
            };
            if got != want {
                return Err(BAD);
            }
            tally.report.rows += 1;
            continue;
        }
        if T::MANTISSA_DIGITS != 53 {
            // The solvers reach about the square root of eps: the f32 error is 2e-4, and the
            // test of the solvers has a bound for f64 only. No f32 entry: see `NOT_IN_REPORT`.
            continue;
        }
        let c = case(num(field(&f, 2)?)?)?;
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(super::common::family(num(field(&f, 1)?)?)?, &comps, &kij)?;
        let want = [
            num(field(&f, 3)?)?,
            num(field(&f, 4)?)?,
            num(field(&f, 5)?)?,
        ];
        let point = critical_solve(which, &mix, &c.x::<T>(), want)?;
        tally.report.rows += 1;
        for (got, o) in [point.t, point.p, point.v].into_iter().zip(want) {
            tally.check::<T>(got.to_f64(), o, o.abs(), k)?;
        }
    }
    Ok(NAMES
        .iter()
        .zip(tallies)
        .filter(|(_, t)| t.report.rows > 0)
        .map(|(&n, t)| t.finish(n))
        .collect())
}
