//! `WebAssembly` module of `ricemath-cubic-eos`: a plain C ABI with one numbered call for f64 and
//! one for f32. The host writes the argument list, calls a function by number and reads the result
//! list and the error detail of the C library. The module has no import and no formula of its own.
pub mod uncertain;
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_cubic_eos::alpha::{self as am, AlphaForm, Conditions};
use ricemath_cubic_eos::envelope::{
    self, EnvelopeBranch, EnvelopeOptions, EnvelopePoint, FullEnvelopeOptions,
};
use ricemath_cubic_eos::flash_energy::{self, EnergyFlashInput, IdealGasCp};
use ricemath_cubic_eos::mixing_ge::{self, KijModel, MixtureGe};
use ricemath_cubic_eos::{
    Component, Error, Family, Float, MIX_WORK, Mixture, Phase, eos, flash, fugacity, mixing,
    rachford_rice, residual, roots, volume, wilson,
};
use ricemath_cubic_eos_capi::{
    RmCubiceosErrorDetail, family as c_family, fault_of, phase as c_phase,
};
use uncertain::{MAX_M, MAX_N, Out, Propagate, UNCERTAIN};

/// Status of a call with a wrong argument count, an unknown number or a value that is no code.
pub const RM_CUBICEOS_WASM_BAD_CALL: i32 = 100;
/// The most values in an argument list.
const MAX_VALUES: usize = 16_777_216;
/// Scratch entries per component for the core `work` argument (a margin over `MIX_WORK`).
const WORK: usize = 8 * MIX_WORK;

/// The names of the functions; the index is the function number.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 56] = [
    c"omega_a", c"omega_b", c"m_factor", c"alpha", c"pure_a", c"pure_da_dt", c"pure_b",
    c"mixture_params", c"mixture_d2a_dt2", c"rachford_rice", c"phase_compositions",
    c"residual_enthalpy", c"residual_entropy", c"residual_gibbs", c"z_roots", c"z_phase",
    c"pressure", c"translated_volume", c"ln_phi_shift", c"wilson_k", c"wilson_ln_k",
    c"wilson_pressure", c"wilson_bubble_pressure", c"wilson_dew_pressure",
    c"wilson_bubble_temperature", c"wilson_dew_temperature", c"wilson_vapor_fraction",
    c"wilson_flash", c"ln_phi", c"tangent_plane_distance", c"stability_test",
    c"saturation_pressure", c"saturation_z", c"saturation_temperature", c"bubble_pressure",
    c"dew_pressure", c"pt_flash", c"alpha_derivs", c"pure_a_derivs", c"pressure_alpha",
    c"z_alpha", c"ln_phi_alpha", c"mixture_pressure_alpha", c"mixture_z_alpha",
    c"mixture_ln_phi_alpha", c"ge_params", c"ge_ln_phi", c"kij_value", c"pt_flash_stable",
    c"ph_flash", c"ps_flash", c"phase_envelope", c"phase_envelope_with_options",
    c"critical_point", c"critical_point_from", c"full_phase_envelope",
];
/// The parameter names of each function, to find the position of an argument in an error code.
#[rustfmt::skip]
const PARAMS: [&[&str]; 56] = [
    &["family"], &["family"], &["family", "omega"], &["family", "omega", "tr"],
    &["family", "comp", "t"], &["family", "comp", "t"], &["family", "comp"],
    &["mixture", "x", "t", "work"], &["mixture", "x", "t", "work"], &["z", "k"],
    &["z", "k", "v", "x", "y"], &["mixture", "x", "t", "p", "z", "work"],
    &["mixture", "x", "t", "p", "z", "work"], &["mixture", "x", "t", "p", "z", "work"],
    &["family", "a", "b"], &["family", "a", "b", "phase"], &["mixture", "x", "t", "v", "work"],
    &["x", "c", "v"], &["c", "t", "p"], &["comp", "t", "p"], &["comp", "t", "p"], &["comp", "t"],
    &["comps", "x", "t"], &["comps", "y", "t"], &["comps", "x", "p"], &["comps", "y", "p"],
    &["comps", "z", "t", "p", "k"], &["comps", "z", "t", "p", "k", "x", "y"],
    &["mixture", "x", "t", "p", "z", "work", "out"], &["mixture", "z", "w", "t", "p", "work"],
    &["mixture", "z", "t", "p", "work", "out"], &["family", "comp", "t"],
    &["family", "comp", "t"], &["family", "comp", "p"], &["mixture", "x", "t", "work", "y"],
    &["mixture", "y", "t", "work", "x"], &["mixture", "z", "t", "p", "work", "x", "y"],
    &["form", "tc", "t"], &["family", "form", "comp", "t"], &["family", "form", "comp", "t", "v"],
    &["family", "form", "comp", "t", "p", "phase"], &["family", "form", "comp", "t", "p", "phase"],
    &["mixture", "forms", "x", "t", "v", "work"], &["mixture", "forms", "x", "t", "p", "phase", "work"],
    &["mixture", "forms", "x", "t", "p", "phase", "work", "out"],
    &["method", "family", "comps", "ka", "x", "t", "ge", "ln_gamma", "work"],
    &["method", "family", "comps", "ka", "x", "t", "p", "phase", "ge", "ln_gamma", "work"],
    &["n", "ka", "i", "j", "t"], &["mixture", "z", "t", "p", "work", "x", "y"],
    &["mixture", "z", "ideal", "p", "target", "t_min", "t_max", "work", "x", "y"],
    &["mixture", "z", "ideal", "p", "target", "t_min", "t_max", "work", "x", "y"],
    &["mixture", "z", "t", "points", "work", "out", "incipient"],
    &["mixture", "z", "t", "branch", "step", "points", "work", "out", "incipient"],
    &["mixture", "z", "work"], &["mixture", "z", "guess", "work"],
    &["mixture", "z", "t", "step", "points", "work", "out", "incipient"],
];

/// Why a call gave no result.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: the count of values, the function number or a code.
    BadCall(&'static str),
    /// The core gave an error; the C library describes it.
    Core(ricemath_cubic_eos_capi::Fault),
}

enum E {
    Bad(&'static str),
    Core(Error),
}
impl From<Error> for E {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
type R<V> = Result<V, E>;

/// The whole number of a value, or `None`.
fn whole(v: f64) -> Option<u64> {
    let bits = v.to_bits();
    if v == 0.0 {
        return Some(0);
    }
    if bits >> 52 > 2047 {
        return None;
    }
    let e = i32::try_from(bits >> 52).ok()? - 1075;
    if !(-52..=0).contains(&e) {
        return None;
    }
    let m = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    let s = u32::try_from(-e).ok()?;
    (m & ((1_u64 << s) - 1) == 0).then_some(m >> s)
}

struct Rd<'a> {
    a: &'a [f64],
    i: usize,
}
impl Rd<'_> {
    fn raw(&mut self) -> R<f64> {
        let v = self
            .a
            .get(self.i)
            .copied()
            .ok_or(E::Bad("too few values"))?;
        self.i += 1;
        Ok(v)
    }
    fn t<T: Float>(&mut self) -> R<T> {
        Ok(T::from_f64(self.raw()?))
    }
    fn code(&mut self) -> R<i32> {
        let v = self.raw()?;
        whole(v)
            .and_then(|w| i32::try_from(w).ok())
            .ok_or(E::Bad("a code is not a whole number"))
    }
    fn count(&mut self) -> R<usize> {
        let v = self.raw()?;
        let n = whole(v).and_then(|w| usize::try_from(w).ok());
        n.filter(|n| *n <= MAX_VALUES)
            .ok_or(E::Bad("a length is not valid"))
    }
    fn fam(&mut self) -> R<Family> {
        let c = self.code()?;
        c_family(c).ok_or(E::Bad("the family code is not 0, 1, 2 or 3"))
    }
    fn vec<T: Float>(&mut self, n: usize) -> R<Vec<T>> {
        (0..n).map(|_| self.t()).collect()
    }
    fn comp<T: Float>(&mut self) -> R<Component<T>> {
        Ok(Component {
            tc: self.t()?,
            pc: self.t()?,
            omega: self.t()?,
        })
    }
    fn comps<T: Float>(&mut self) -> R<Vec<Component<T>>> {
        let n = self.count()?;
        (0..n).map(|_| self.comp()).collect()
    }
    fn mix<T: Float>(&mut self) -> R<(Family, Vec<Component<T>>, Vec<T>)> {
        let f = self.fam()?;
        let cs = self.comps()?;
        let m = self.count()?;
        Ok((f, cs, self.vec(m)?))
    }
    fn form<T: Float>(&mut self) -> R<AlphaForm<T>> {
        let c = self.code()?;
        let (f1, f2, f3) = (self.t()?, self.t()?, self.t()?);
        match c {
            0 => Ok(AlphaForm::Rk1949),
            1 => Ok(AlphaForm::Twu {
                l: f1,
                m: f2,
                n: f3,
            }),
            2 => Ok(AlphaForm::MathiasCopeman {
                c1: f1,
                c2: f2,
                c3: f3,
            }),
            _ => Err(E::Bad("the alpha form code is not 0, 1 or 2")),
        }
    }
    fn forms<T: Float>(&mut self, n: usize) -> R<Vec<AlphaForm<T>>> {
        (0..n).map(|_| self.form()).collect()
    }
    fn phase(&mut self) -> R<Phase> {
        let c = self.code()?;
        c_phase(c).ok_or(E::Bad("the phase code is not 0, 1 or 2"))
    }
    /// Three count-prefixed lists: the `kij = A + B t + C / t` arrays.
    fn kij3<T: Float>(&mut self) -> R<[Vec<T>; 3]> {
        let mut parts = [Vec::new(), Vec::new(), Vec::new()];
        for part in &mut parts {
            let k = self.count()?;
            *part = self.vec(k)?;
        }
        Ok(parts)
    }
    fn end(&self) -> R<()> {
        if self.i == self.a.len() {
            Ok(())
        } else {
            Err(E::Bad("too many values"))
        }
    }
}

macro_rules! mix {
    ($r:ident, $m:ident, $n:ident) => {
        let (f, cs, ks) = $r.mix::<T>()?;
        let $n = cs.len();
        let $m = Mixture::new(f, &cs, &ks)?;
    };
}
fn put<T: Float>(out: &mut Vec<f64>, v: T) {
    out.push(v.to_f64());
}
fn put_all<T: Float>(out: &mut Vec<f64>, s: &[T]) {
    out.extend(s.iter().map(|v| v.to_f64()));
}
fn put_n(out: &mut Vec<f64>, n: u32) {
    out.push(f64::from(n));
}
fn zeros<T: Float>(n: usize) -> Vec<T> {
    vec![T::ZERO; n]
}
type Resid<T> = fn(&Mixture<'_, T>, &[T], T, T, T, &mut [T]) -> Result<T, Error>;
fn resid<T: Float>(r: &mut Rd<'_>, out: &mut Vec<f64>, f: Resid<T>) -> R<()> {
    mix!(r, m, n);
    let (x, t, p, z) = (r.vec(n)?, r.t()?, r.t()?, r.t()?);
    r.end()?;
    put(out, f(&m, &x, t, p, z, &mut zeros(WORK * n))?);
    Ok(())
}
type Sat<T> = fn(&[Component<T>], &[T], T) -> Result<T, Error>;
fn sat<T: Float>(r: &mut Rd<'_>, out: &mut Vec<f64>, f: Sat<T>) -> R<()> {
    let cs = r.comps::<T>()?;
    let (x, t) = (r.vec(cs.len())?, r.t()?);
    r.end()?;
    put(out, f(&cs, &x, t)?);
    Ok(())
}

#[rustfmt::skip]
fn dispatch<T: Float>(f: usize, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match f {
        0 | 1 => { let fm = r.fam()?; r.end()?; put(out, if f == 0 { eos::omega_a::<T>(fm) } else { eos::omega_b::<T>(fm) }); }
        2 => { let (fm, w) = (r.fam()?, r.t::<T>()?); r.end()?; put(out, eos::m_factor(fm, w)?); }
        3 => { let (fm, w, tr) = (r.fam()?, r.t::<T>()?, r.t::<T>()?); r.end()?; put(out, eos::alpha(fm, w, tr)?); }
        4 | 5 => { let (fm, c, t) = (r.fam()?, r.comp::<T>()?, r.t()?); r.end()?; put(out, if f == 4 { eos::pure_a(fm, &c, t)? } else { eos::pure_da_dt(fm, &c, t)? }); }
        6 => { let (fm, c) = (r.fam()?, r.comp::<T>()?); r.end()?; put(out, eos::pure_b(fm, &c)?); }
        7 | 8 => {
            mix!(r, m, n);
            let (x, t) = (r.vec(n)?, r.t()?);
            r.end()?;
            let mut w = zeros(WORK * n);
            if f == 7 { let p = mixing::mixture_params(&m, &x, t, &mut w)?; put_all(out, &[p.a, p.b, p.da_dt]); } else { put(out, mixing::mixture_d2a_dt2(&m, &x, t, &mut w)?); }
        }
        9 | 10 => {
            let n = r.count()?;
            let (z, k) = (r.vec::<T>(n)?, r.vec::<T>(n)?);
            if f == 9 { r.end()?; put(out, rachford_rice(&z, &k)?); } else {
                let v = r.t()?;
                r.end()?;
                let (mut x, mut y) = (zeros(n), zeros(n));
                rachford_rice::phase_compositions(&z, &k, v, &mut x, &mut y)?;
                put_all(out, &x); put_all(out, &y);
            }
        }
        11 => resid(r, out, residual::residual_enthalpy::<T>)?,
        12 => resid(r, out, residual::residual_entropy::<T>)?,
        13 => resid(r, out, residual::residual_gibbs::<T>)?,
        14 => { let (fm, a, b) = (r.fam()?, r.t::<T>()?, r.t::<T>()?); r.end()?; let z = roots::z_roots(fm, a, b)?; put_n(out, u32::try_from(z.count).unwrap_or(u32::MAX)); put_all(out, &z.z); }
        15 => { let (fm, a, b, c) = (r.fam()?, r.t::<T>()?, r.t::<T>()?, r.code()?); r.end()?; put(out, roots::z_phase(fm, a, b, c_phase(c).ok_or(E::Bad("the phase code is not 0, 1 or 2"))?)?); }
        16 => { mix!(r, m, n); let (x, t, v) = (r.vec(n)?, r.t()?, r.t()?); r.end()?; put(out, volume::pressure(&m, &x, t, v, &mut zeros(WORK * n))?); }
        17 => { let n = r.count()?; let (x, c, v) = (r.vec::<T>(n)?, r.vec::<T>(n)?, r.t()?); r.end()?; put(out, volume::translated_volume(&x, &c, v)?); }
        18 => { let (c, t, p) = (r.t::<T>()?, r.t::<T>()?, r.t::<T>()?); r.end()?; put(out, volume::ln_phi_shift(c, t, p)?); }
        19..=21 => { let (c, t) = (r.comp::<T>()?, r.t()?); let p = if f == 21 { T::ZERO } else { r.t()? }; r.end()?; put(out, match f { 19 => wilson::wilson_k(&c, t, p)?, 20 => wilson::wilson_ln_k(&c, t, p)?, _ => wilson::wilson_pressure(&c, t)? }); }
        22 => sat(r, out, wilson::wilson_bubble_pressure::<T>)?,
        23 => sat(r, out, wilson::wilson_dew_pressure::<T>)?,
        24 => sat(r, out, wilson::wilson_bubble_temperature::<T>)?,
        25 => sat(r, out, wilson::wilson_dew_temperature::<T>)?,
        26 | 27 => {
            let cs = r.comps::<T>()?;
            let n = cs.len();
            let (z, t, p) = (r.vec(n)?, r.t()?, r.t()?);
            r.end()?;
            let (mut k, mut x, mut y) = (zeros(n), zeros(n), zeros(n));
            if f == 26 { put(out, wilson::wilson_vapor_fraction(&cs, &z, t, p, &mut k)?); } else {
                put(out, wilson::wilson_flash(&cs, &z, t, p, &mut k, &mut x, &mut y)?);
                put_all(out, &x); put_all(out, &y);
            }
        }
        28 => { mix!(r, m, n); let (x, t, p, z) = (r.vec(n)?, r.t()?, r.t()?, r.t()?); r.end()?; let mut o = zeros(n); fugacity::ln_phi(&m, &x, t, p, z, &mut zeros(WORK * n), &mut o)?; put_all(out, &o); }
        29 => { mix!(r, m, n); let (z, w, t, p) = (r.vec(n)?, r.vec(n)?, r.t()?, r.t()?); r.end()?; put(out, fugacity::tangent_plane_distance(&m, &z, &w, t, p, &mut zeros(WORK * n))?); }
        30 => { mix!(r, m, n); let (z, t, p) = (r.vec(n)?, r.t()?, r.t()?); r.end()?; let mut o = zeros(n); put(out, fugacity::stability_test(&m, &z, t, p, &mut zeros(WORK * n), &mut o)?); put_all(out, &o); }
        _ => return dispatch_b::<T>(f, r, out),
    }
    Ok(())
}

#[rustfmt::skip]
fn dispatch_b<T: Float>(f: usize, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match f {
        31..=33 => {
            let (fm, c, s) = (r.fam()?, r.comp::<T>()?, r.t::<T>()?);
            r.end()?;
            match f { 31 => put(out, fugacity::saturation_pressure(fm, &c, s)?), 32 => put_all(out, &fugacity::saturation_z(fm, &c, s)?), _ => put(out, fugacity::saturation_temperature(fm, &c, s)?) }
        }
        34 | 35 => {
            mix!(r, m, n);
            let (x, t) = (r.vec(n)?, r.t()?);
            r.end()?;
            let (mut w, mut o) = (zeros(WORK * n), zeros(n));
            put(out, if f == 34 { fugacity::bubble_pressure(&m, &x, t, &mut w, &mut o)? } else { fugacity::dew_pressure(&m, &x, t, &mut w, &mut o)? });
            put_all(out, &o);
        }
        36 => {
            mix!(r, m, n);
            let (z, t, p) = (r.vec(n)?, r.t()?, r.t()?);
            r.end()?;
            let (mut x, mut y) = (zeros(n), zeros(n));
            let s = flash::pt_flash(&m, &z, t, p, &mut zeros(WORK * n), &mut x, &mut y)?;
            put_n(out, u32::try_from(ricemath_cubic_eos_capi::flash_phase_code(s.phase)).unwrap_or(u32::MAX));
            put_all(out, &[s.v, s.z_liquid, s.z_vapor]);
            put_n(out, s.iterations);
            put_all(out, &x); put_all(out, &y);
        }
        37 => { let (fo, tc, t) = (r.form::<T>()?, r.t::<T>()?, r.t::<T>()?); r.end()?; let d = am::alpha_derivs(fo, tc, t)?; put_all(out, &[d.value, d.d1, d.d2]); }
        38 => { let (fm, fo, c, t) = (r.fam()?, r.form::<T>()?, r.comp::<T>()?, r.t::<T>()?); r.end()?; let d = am::pure_a_derivs(fm, fo, &c, t)?; put_all(out, &[d.value, d.d1, d.d2]); }
        39 => { let (fm, fo, c, t, v) = (r.fam()?, r.form::<T>()?, r.comp::<T>()?, r.t::<T>()?, r.t::<T>()?); r.end()?; put(out, am::pressure_alpha(fm, fo, &c, t, v)?); }
        40 | 41 => {
            let (fm, fo, c, t, p, ph) = (r.fam()?, r.form::<T>()?, r.comp::<T>()?, r.t::<T>()?, r.t::<T>()?, r.phase()?);
            r.end()?;
            if f == 40 { put(out, am::z_alpha(fm, fo, &c, t, p, ph)?); } else { let (a, b) = am::ln_phi_alpha(fm, fo, &c, t, p, ph)?; put_all(out, &[a, b]); }
        }
        _ => return dispatch_c::<T>(f, r, out),
    }
    Ok(())
}

#[rustfmt::skip]
fn dispatch_c<T: Float>(f: usize, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match f {
        42..=44 => {
            mix!(r, m, n);
            let fs = r.forms::<T>(n)?;
            let x = r.vec::<T>(n)?;
            let t = r.t::<T>()?;
            let mut w = zeros(am::ALPHA_WORK * n);
            if f == 42 { let v = r.t::<T>()?; r.end()?; put(out, am::mixture_pressure_alpha(&m, &fs, &x, t, v, &mut w)?); } else {
                let (p, ph) = (r.t::<T>()?, r.phase()?);
                r.end()?;
                let cond = Conditions { t, p, phase: ph };
                if f == 43 { put(out, am::mixture_z_alpha(&m, &fs, &x, &cond, &mut w)?); } else {
                    let mut o = zeros(n);
                    let z = am::mixture_ln_phi_alpha(&m, &fs, &x, &cond, &mut w, &mut o)?;
                    put_all(out, &o); put(out, z);
                }
            }
        }
        45 | 46 => {
            let (method, fm, cs) = (r.code()?, r.fam()?, r.comps::<T>()?);
            let n = cs.len();
            let [ka, kb, kc] = r.kij3::<T>()?;
            let x = r.vec::<T>(n)?;
            let t = r.t::<T>()?;
            let (p, ph) = if f == 46 { (r.t::<T>()?, r.phase()?) } else { (T::ONE, Phase::Stable) };
            let ge = r.t::<T>()?;
            let nl = r.count()?;
            let lg = r.vec::<T>(nl)?;
            r.end()?;
            let m = MixtureGe::new(fm, &cs, KijModel::new(n, &ka, &kb, &kc)?)?;
            let mut w = zeros(mixing_ge::GE_WORK * n);
            let gp = match method {
                0 => mixing_ge::vdw_asym_params(&m, &x, t, &mut w)?,
                1 => mixing_ge::huron_vidal_params(&m, &x, t, ge, &lg, &mut w)?,
                2 => mixing_ge::wong_sandler_params(&m, &x, t, ge, &lg, &mut w)?,
                _ => return Err(E::Core(Error::InvalidInput { name: "method", reason: "the code is not 0, 1 or 2" })),
            };
            if f == 45 { put_all(out, &[gp.a, gp.b]); } else {
                let rd = gp.reduced(t, p);
                let z = ricemath_cubic_eos::z_phase(fm, rd.a, rd.b, ph)?;
                let mut o = zeros(n);
                mixing_ge::ln_phi_ge(&m, &gp, t, p, z, &w, &mut o)?;
                put_all(out, &o);
            }
        }
        47 => {
            let n = r.count()?;
            let [ka, kb, kc] = r.kij3::<T>()?;
            let (i, j, t) = (r.count()?, r.count()?, r.t::<T>()?);
            r.end()?;
            let k = KijModel::new(n, &ka, &kb, &kc)?;
            if i >= n || j >= n { return Err(E::Core(Error::InvalidInput { name: "i", reason: "the index is not below n" })); }
            put(out, k.value(i, j, t));
        }
        48 => {
            mix!(r, m, n);
            let (z, t, p) = (r.vec(n)?, r.t()?, r.t()?);
            r.end()?;
            let (mut x, mut y) = (zeros(n), zeros(n));
            let s = ricemath_cubic_eos::flash_stable::pt_flash_stable(&m, &z, t, p, &mut zeros(WORK * n), &mut x, &mut y)?;
            put_n(out, u32::try_from(ricemath_cubic_eos_capi::flash_phase_code(s.phase)).unwrap_or(u32::MAX));
            put_all(out, &[s.v, s.z_liquid, s.z_vapor]);
            put_n(out, s.iterations);
            put_all(out, &x); put_all(out, &y);
        }
        _ => return dispatch_d::<T>(f, r, out),
    }
    Ok(())
}

#[rustfmt::skip]
fn dispatch_d<T: Float>(f: usize, r: &mut Rd<'_>, out: &mut Vec<f64>) -> R<()> {
    match f {
        49 | 50 => {
            mix!(r, m, n);
            let z = r.vec(n)?;
            let k = r.count()?;
            let coefficients = r.vec::<T>(k)?;
            let reference = r.vec::<T>(4 * n)?;
            let (p, target, t_min, t_max) = (r.t()?, r.t()?, r.t()?, r.t()?);
            r.end()?;
            if n == 0 || k == 0 || k % n != 0 {
                return Err(E::Core(Error::InvalidInput { name: "ideal", reason: "the length is not a positive multiple of n" }));
            }
            let ideal: Vec<IdealGasCp<'_, T>> = coefficients.chunks_exact(k / n).zip(reference.chunks_exact(4))
                .filter_map(|(c, q)| match *q { [t_ref, p_ref, h_ref, s_ref] => Some(IdealGasCp { coefficients: c, t_ref, p_ref, h_ref, s_ref }), _ => None }).collect();
            let (mut x, mut y) = (zeros(n), zeros(n));
            let input = EnergyFlashInput { p, target, t_min, t_max };
            let mut w = zeros(WORK * n);
            let e = if f == 49 { flash_energy::ph_flash(&m, &z, &ideal, input, &mut w, &mut x, &mut y)? } else { flash_energy::ps_flash(&m, &z, &ideal, input, &mut w, &mut x, &mut y)? };
            put(out, e.t);
            put_n(out, u32::try_from(ricemath_cubic_eos_capi::flash_phase_code(e.flash.phase)).unwrap_or(u32::MAX));
            put_all(out, &[e.flash.v, e.flash.z_liquid, e.flash.z_vapor]);
            put_n(out, e.flash.iterations);
            put_all(out, &x); put_all(out, &y);
        }
        51 | 52 | 55 => {
            mix!(r, m, n);
            let (z, t) = (r.vec::<T>(n)?, r.t()?);
            let (branch, step, points) = match f {
                51 => (EnvelopeBranch::Bubble, T::ONE / T::from_f64(32.0), r.count()?),
                52 => {
                    let b = match r.code()? { 0 => EnvelopeBranch::Bubble, 1 => EnvelopeBranch::Dew, _ => return Err(E::Bad("the branch code is not 0 or 1")) };
                    (b, r.t()?, r.count()?)
                }
                _ => (EnvelopeBranch::Bubble, r.t()?, r.count()?),
            };
            r.end()?;
            let cap = if f == 55 { points.saturating_mul(2).saturating_add(1) } else { points };
            if points == 0 || cap > 1024 || cap.saturating_mul(n) > 8192 {
                return Err(E::Core(Error::InvalidInput { name: "points", reason: "need 1 to 1024 points and at most 8192 composition entries" }));
            }
            let mut pts = vec![EnvelopePoint::<T>::default(); cap];
            let mut inc = zeros(cap * n);
            let mut w = zeros(envelope::full_envelope_work_size(n));
            if f == 55 {
                let s = envelope::full_phase_envelope(&m, &z, t, FullEnvelopeOptions { step, points }, &mut w, &mut pts, &mut inc).map_err(|e| E::Core(e.error))?;
                put_n(out, u32::try_from(s.written).unwrap_or(u32::MAX));
                put_n(out, u32::try_from(s.critical_index).unwrap_or(u32::MAX));
                let (c, a, b) = (s.critical, s.max_temperature, s.max_pressure);
                put_all(out, &[c.t, c.p, c.v, a.t, a.p, a.z_liquid, a.z_vapor, b.t, b.p, b.z_liquid, b.z_vapor]);
                for q in pts.iter().take(s.written) { put_all(out, &[q.t, q.p, q.z_liquid, q.z_vapor]); }
                put_all(out, inc.get(..s.written * n).unwrap_or(&[]));
            } else {
                let s = envelope::phase_envelope_with_options(&m, &z, t, EnvelopeOptions { branch, step, points }, &mut w, &mut pts, &mut inc).map_err(|e| E::Core(e.error))?;
                put_n(out, u32::try_from(s.written).unwrap_or(u32::MAX));
                put_n(out, u32::try_from(s.max_temperature).unwrap_or(u32::MAX));
                put_n(out, u32::try_from(s.max_pressure).unwrap_or(u32::MAX));
                for q in pts.iter().take(s.written) { put_all(out, &[q.t, q.p, q.z_liquid, q.z_vapor]); }
                put_all(out, inc.get(..s.written * n).unwrap_or(&[]));
            }
        }
        53 | 54 => {
            mix!(r, m, n);
            let z = r.vec::<T>(n)?;
            let guess = if f == 54 { Some((r.t::<T>()?, r.t::<T>()?)) } else { None };
            r.end()?;
            let mut w = zeros(envelope::critical_work_size(n));
            let c = match guess { Some(g) => envelope::critical_point_from(&m, &z, g, &mut w)?, None => envelope::critical_point(&m, &z, &mut w)? };
            put_all(out, &[c.t, c.p, c.v]);
        }
        _ => return Err(E::Bad("unknown function number")),
    }
    Ok(())
}

/// Calls a function by number with a list of values; the results go to `out` (empty on a fault).
///
/// # Errors
///
/// `BadCall` for a wrong count, an unknown number or a list above 16777216 values; `Core` for
/// an error of the core.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let f = usize::try_from(function).unwrap_or(usize::MAX);
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let done = dispatch::<T>(f, &mut Rd { a: args, i: 0 }, out);
    done.map_err(|e| {
        out.clear();
        match e {
            E::Bad(why) => Fault::BadCall(why),
            E::Core(e) => Fault::Core(fault_of(&e, PARAMS.get(f).copied().unwrap_or(&[]))),
        }
    })
}

/// Calls a measured-number function by number: the plain argument list, then one standard deviation
/// per measured input. The result list holds `value`, `std_dev`, `note` and the gradient of each output.
/// Gives the status (0, a C code or 100) and the error detail.
pub fn call_u<T: Propagate>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> (i32, RmCubiceosErrorDetail) {
    out.clear();
    let bad = || {
        (
            RM_CUBICEOS_WASM_BAD_CALL,
            no_detail(RM_CUBICEOS_WASM_BAD_CALL),
        )
    };
    let f = usize::try_from(function).unwrap_or(usize::MAX);
    let Some(&(_, layout, n, m)) = UNCERTAIN.get(f) else {
        return bad();
    };
    let mut rd = Rd { a: args, i: 0 };
    let mut e = [0_i32; 3];
    let mut form = [T::ZERO; 3];
    let mut x = [T::ZERO; MAX_N];
    let mut u = [T::ZERO; MAX_N];
    let mut k = 0;
    let parsed: R<()> = (|| {
        for c in layout.chars() {
            match c {
                'F' => e[0] = rd.code()?,
                'O' => {
                    e[1] = rd.code()?;
                    form = [rd.t()?, rd.t()?, rd.t()?];
                }
                'P' => e[2] = rd.code()?,
                _ => {
                    if let Some(d) = x.get_mut(k) {
                        *d = rd.t()?;
                    }
                    k += 1;
                }
            }
        }
        for d in u.iter_mut().take(n) {
            *d = rd.t()?;
        }
        rd.end()
    })();
    if parsed.is_err() {
        return bad();
    }
    let mut ov = [T::ZERO; MAX_M];
    let mut os = [T::ZERO; MAX_M];
    let mut og = [T::ZERO; MAX_M * MAX_N];
    let mut on = [0_i32; MAX_M];
    let mut detail = no_detail(0);
    let o = Out {
        value: &mut ov,
        std_dev: &mut os,
        grad: &mut og,
        note: &mut on,
    };
    // SAFETY: the buffers hold MAX_M outputs and MAX_M * MAX_N gradient entries, which is at least
    // the M outputs and M * N entries of the function; `x` and `u` hold MAX_N values.
    let status = unsafe { T::run(f, e, form, &x, &u, o, &mut detail) };
    if status == 0 {
        for j in 0..m {
            put(out, ov.get(j).copied().unwrap_or(T::ZERO));
            put(out, os.get(j).copied().unwrap_or(T::ZERO));
            out.push(f64::from(on.get(j).copied().unwrap_or(0)));
            for i in 0..n {
                put(out, og.get(j * n + i).copied().unwrap_or(T::ZERO));
            }
        }
    }
    (status, detail)
}

fn run_u<T: Propagate>(function: u32) -> i32 {
    STATE.with(|s| {
        let st = &mut *s.borrow_mut();
        let (status, detail) = call_u::<T>(function, &st.args, &mut st.out);
        st.detail = detail;
        status
    })
}
/// Calls a measured-number function with the f64 argument list; gives 0, a C code or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_call_u(function: u32) -> i32 {
    run_u::<f64>(function)
}
/// As `rm_cubiceos_wasm_call_u`, but each argument is first rounded to f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_call_u_f32(function: u32) -> i32 {
    run_u::<f32>(function)
}
/// The number of measured-number functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_u_count() -> u32 {
    u32::try_from(UNCERTAIN.len()).unwrap_or(0)
}
/// The address of the null-terminated name of a measured-number function, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_u_name(function: u32) -> u32 {
    let i = usize::try_from(function).unwrap_or(usize::MAX);
    UNCERTAIN.get(i).map_or(0, |c| addr(c.0.as_ptr()))
}

struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: RmCubiceosErrorDetail,
}
fn no_detail(code: i32) -> RmCubiceosErrorDetail {
    RmCubiceosErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: RmCubiceosErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] } }) };
}
fn addr<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let st = &mut *s.borrow_mut();
        let (status, detail) = match call::<T>(function, &st.args, &mut st.out) {
            Ok(()) => (0, no_detail(0)),
            Err(Fault::BadCall(_)) => (
                RM_CUBICEOS_WASM_BAD_CALL,
                no_detail(RM_CUBICEOS_WASM_BAD_CALL),
            ),
            Err(Fault::Core(f)) => (f.detail().code, f.detail()),
        };
        st.detail = detail;
        status
    })
}

/// Sets the length of the argument list (zero values) and gives its address, or 0 above the limit.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_args(count: u32) -> u32 {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    STATE.with(|s| {
        let a = &mut s.borrow_mut().args;
        a.clear();
        if n > MAX_VALUES {
            return 0;
        }
        a.resize(n, 0.0);
        addr(a.as_ptr())
    })
}
/// Calls a function with the f64 argument list; gives 0, the C code of a core error, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// As `rm_cubiceos_wasm_call`, but each argument is first rounded to f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// The address of the result list (f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_result_ptr() -> u32 {
    STATE.with(|s| addr(s.borrow().out.as_ptr()))
}
/// The number of values of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0))
}
/// The address of the error detail struct of the C library (set by the last call).
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_error_ptr() -> u32 {
    STATE.with(|s| addr(core::ptr::from_ref(&s.borrow().detail)))
}
/// The number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// The address of the null-terminated name of a function, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_function_name(function: u32) -> u32 {
    let i = usize::try_from(function).unwrap_or(usize::MAX);
    FUNCTION_NAMES.get(i).map_or(0, |c| addr(c.as_ptr()))
}
/// The address of the null-terminated name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_status_name(status: i32) -> u32 {
    let name = match status {
        0 => c"ok",
        RM_CUBICEOS_WASM_BAD_CALL => c"bad_call",
        _ => match status & 255 {
            1 => c"invalid_input",
            2 => c"no_value",
            3 => c"no_convergence",
            4 => c"null_pointer",
            5 => c"panic",
            _ => c"unknown_error",
        },
    };
    addr(name.as_ptr())
}
/// The address of the null-terminated version of the module.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_wasm_version() -> u32 {
    addr(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_cubic_eos::Phase;
    use ricemath_cubic_eos_capi::flash_phase_code;
    type Case = (Vec<f64>, Result<Vec<f64>, Error>);
    const MIX: [f64; 9] = [2.0, 2.0, 300.0, 5e6, 0.1, 400.0, 4e6, 0.2, 0.0];
    const COMPS: [f64; 7] = [2.0, 300.0, 5e6, 0.1, 400.0, 4e6, 0.2];
    const C1: [f64; 3] = [300.0, 5e6, 0.1];
    const C2: [f64; 3] = [400.0, 4e6, 0.2];
    fn a(parts: &[&[f64]]) -> Vec<f64> {
        parts.concat()
    }
    fn v<T: Float>(r: Result<T, Error>) -> Result<Vec<f64>, Error> {
        r.map(|x| vec![x.to_f64()])
    }
    fn s<T: Float>(x: &[f64]) -> Vec<T> {
        x.iter().map(|y| T::from_f64(*y)).collect()
    }
    fn lead<T: Float>(head: &[f64], tail: &[&[T]]) -> Vec<f64> {
        let mut r = head.to_vec();
        for t in tail {
            r.extend(t.iter().map(|q| q.to_f64()));
        }
        r
    }
    #[rustfmt::skip]
    fn cases<T: Float>() -> Vec<Case> {
        let cs = [Component { tc: T::from_f64(300.0), pc: T::from_f64(5e6), omega: T::from_f64(0.1) }, Component { tc: T::from_f64(400.0), pc: T::from_f64(4e6), omega: T::from_f64(0.2) }];
        let Ok(m) = Mixture::new(Family::Pr, &cs, &[]) else { return Vec::new() };
        let [c, d] = &cs;
        let mut all: Vec<Case> = Vec::new();
        let (pr, x, f) = (Family::Pr, s::<T>(&[0.4, 0.6]), T::from_f64);
        let (t, p) = (f(350.0), f(1e6));
        let (h, tp, xs, st2) = ([2.0], [350.0, 1e6], [0.4, 0.6], [2.0, 0.5]);
        let (mut x1, mut y1, mut k1, mut w1, mut o) = (vec![T::ZERO; 2], vec![T::ZERO; 2], vec![T::ZERO; 2], vec![T::ZERO; 1000], vec![T::ZERO; 2]);
        let kk = s::<T>(&st2);
        all.push((a(&[&h]), v(Ok(eos::omega_a::<T>(pr)))));
        all.push((a(&[&h]), v(Ok(eos::omega_b::<T>(pr)))));
        all.push((a(&[&h, &[0.1]]), v(eos::m_factor(pr, f(0.1)))));
        all.push((a(&[&h, &[0.1, 0.9]]), v(eos::alpha(pr, f(0.1), f(0.9)))));
        all.push((a(&[&h, &C1, &[350.0]]), v(eos::pure_a(pr, c, t))));
        all.push((a(&[&h, &C1, &[350.0]]), v(eos::pure_da_dt(pr, c, t))));
        all.push((a(&[&h, &C1]), v(eos::pure_b(pr, c))));
        all.push((a(&[&MIX, &xs, &[350.0]]), mixing::mixture_params(&m, &x, t, &mut w1).map(|q| vec![q.a.to_f64(), q.b.to_f64(), q.da_dt.to_f64()])));
        all.push((a(&[&MIX, &xs, &[350.0]]), v(mixing::mixture_d2a_dt2(&m, &x, t, &mut w1))));
        all.push((a(&[&h, &xs, &st2]), v(rachford_rice(&x, &kk))));
        let pc = rachford_rice::phase_compositions(&x, &kk, f(0.3), &mut x1, &mut y1).map(|()| lead(&[], &[&x1, &y1]));
        all.push((a(&[&h, &xs, &st2, &[0.3]]), pc));
        all.push((a(&[&MIX, &xs, &tp, &[0.9]]), v(residual::residual_enthalpy(&m, &x, t, p, f(0.9), &mut w1))));
        all.push((a(&[&MIX, &xs, &tp, &[0.9]]), v(residual::residual_entropy(&m, &x, t, p, f(0.9), &mut w1))));
        all.push((a(&[&MIX, &xs, &tp, &[0.9]]), v(residual::residual_gibbs(&m, &x, t, p, f(0.9), &mut w1))));
        all.push((a(&[&h, &[0.1, 0.02]]), roots::z_roots(pr, f(0.1), f(0.02)).map(|z| lead(&[f64::from(u32::try_from(z.count).unwrap_or(9))], &[&z.z]))));
        all.push((a(&[&h, &[0.1, 0.02, 1.0]]), v(roots::z_phase(pr, f(0.1), f(0.02), Phase::Vapor))));
        all.push((a(&[&MIX, &xs, &[350.0, 1e-3]]), v(volume::pressure(&m, &x, t, f(1e-3), &mut w1))));
        all.push((a(&[&h, &xs, &[1e-6, 2e-6, 1e-3]]), v(volume::translated_volume(&x, &s::<T>(&[1e-6, 2e-6]), f(1e-3)))));
        all.push((a(&[&[1e-6], &tp]), v(volume::ln_phi_shift(f(1e-6), t, p))));
        all.push((a(&[&C1, &tp]), v(wilson::wilson_k(c, t, p))));
        all.push((a(&[&C1, &tp]), v(wilson::wilson_ln_k(c, t, p))));
        all.push((a(&[&C1, &[350.0]]), v(wilson::wilson_pressure(c, t))));
        all.push((a(&[&COMPS, &xs, &[350.0]]), v(wilson::wilson_bubble_pressure(&cs, &x, t))));
        all.push((a(&[&COMPS, &xs, &[350.0]]), v(wilson::wilson_dew_pressure(&cs, &x, t))));
        all.push((a(&[&COMPS, &xs, &[1e6]]), v(wilson::wilson_bubble_temperature(&cs, &x, p))));
        all.push((a(&[&COMPS, &xs, &[1e6]]), v(wilson::wilson_dew_temperature(&cs, &x, p))));
        let (p5, tp5) = (f(5e6), [350.0, 5e6]);
        all.push((a(&[&COMPS, &xs, &tp5]), v(wilson::wilson_vapor_fraction(&cs, &x, t, p5, &mut k1))));
        let wf = wilson::wilson_flash(&cs, &x, t, p5, &mut k1, &mut x1, &mut y1).map(|q| lead(&[q.to_f64()], &[&x1, &y1]));
        all.push((a(&[&COMPS, &xs, &tp5]), wf));
        let lp = fugacity::ln_phi(&m, &x, t, p, f(0.9), &mut w1, &mut o).map(|()| lead(&[], &[&o]));
        all.push((a(&[&MIX, &xs, &tp, &[0.9]]), lp));
        all.push((a(&[&MIX, &xs, &xs, &tp]), v(fugacity::tangent_plane_distance(&m, &x, &x, t, p, &mut w1))));
        let st = fugacity::stability_test(&m, &x, t, p, &mut w1, &mut o).map(|q| lead(&[q.to_f64()], &[&o]));
        all.push((a(&[&MIX, &xs, &tp]), st));
        all.push((a(&[&h, &C2, &[350.0]]), v(fugacity::saturation_pressure(pr, d, t))));
        all.push((a(&[&h, &C2, &[350.0]]), fugacity::saturation_z(pr, d, t).map(|z| lead(&[], &[&z]))));
        all.push((a(&[&h, &C2, &[1e5]]), v(fugacity::saturation_temperature(pr, d, f(1e5)))));
        let bp = fugacity::bubble_pressure(&m, &x, f(250.0), &mut w1, &mut o).map(|q| lead(&[q.to_f64()], &[&o]));
        all.push((a(&[&MIX, &xs, &[250.0]]), bp));
        let dp = fugacity::dew_pressure(&m, &x, f(250.0), &mut w1, &mut o).map(|q| lead(&[q.to_f64()], &[&o]));
        all.push((a(&[&MIX, &xs, &[250.0]]), dp));
        let fl = flash::pt_flash(&m, &x, t, p, &mut w1, &mut x1, &mut y1).map(|q| lead(&[f64::from(flash_phase_code(q.phase)), q.v.to_f64(), q.z_liquid.to_f64(), q.z_vapor.to_f64(), f64::from(q.iterations)], &[&x1, &y1]));
        all.push((a(&[&MIX, &xs, &tp]), fl));
        all.extend(cases_alpha::<T>());
        all
    }
    #[rustfmt::skip]
    fn cases_alpha<T: Float>() -> Vec<Case> {
        let cs = [Component { tc: T::from_f64(300.0), pc: T::from_f64(5e6), omega: T::from_f64(0.1) }, Component { tc: T::from_f64(400.0), pc: T::from_f64(4e6), omega: T::from_f64(0.2) }];
        let Ok(m) = Mixture::new(Family::Pr, &cs, &[]) else { return Vec::new() };
        let ka = s::<T>(&[0.0, 0.02, 0.02, 0.0]);
        let Ok(km) = KijModel::new(2, &ka, &[], &[]) else { return Vec::new() };
        let Ok(mg) = MixtureGe::new(Family::Pr, &cs, km) else { return Vec::new() };
        let (pr, f, rk) = (Family::Pr, T::from_f64, AlphaForm::<T>::Rk1949);
        let (t, p, v0, c) = (f(350.0), f(1e6), f(1e-3), &cs[0]);
        let (h, xs, tp, fm, ph) = ([2.0], [0.4, 0.6], [350.0, 1e6], [0.0; 4], [1.0]);
        let x = s::<T>(&xs);
        let fs = [rk, rk];
        let cond = Conditions { t, p, phase: Phase::Vapor };
        let (mut w, mut o) = (vec![T::ZERO; 1000], vec![T::ZERO; 2]);
        let mut all: Vec<Case> = Vec::with_capacity(12);
        let w0 = w.len();
        all.reserve(w0 / 1000);
        all.push((a(&[&fm, &[300.0], &[350.0]]), am::alpha_derivs(rk, f(300.0), t).map(|d| vec![d.value.to_f64(), d.d1.to_f64(), d.d2.to_f64()])));
        all.push((a(&[&h, &fm, &C1, &[350.0]]), am::pure_a_derivs(pr, rk, c, t).map(|d| vec![d.value.to_f64(), d.d1.to_f64(), d.d2.to_f64()])));
        all.push((a(&[&h, &fm, &C1, &[350.0, 1e-3]]), v(am::pressure_alpha(pr, rk, c, t, v0))));
        all.push((a(&[&h, &fm, &C1, &tp, &ph]), v(am::z_alpha(pr, rk, c, t, p, Phase::Vapor))));
        all.push((a(&[&h, &fm, &C1, &tp, &ph]), am::ln_phi_alpha(pr, rk, c, t, p, Phase::Vapor).map(|(q, r)| vec![q.to_f64(), r.to_f64()])));
        all.push((a(&[&MIX, &fm, &fm, &xs, &[350.0, 1e-3]]), v(am::mixture_pressure_alpha(&m, &fs, &x, t, v0, &mut w))));
        all.push((a(&[&MIX, &fm, &fm, &xs, &tp, &ph]), v(am::mixture_z_alpha(&m, &fs, &x, &cond, &mut w))));
        let ml = am::mixture_ln_phi_alpha(&m, &fs, &x, &cond, &mut w, &mut o).map(|z| lead(&[], &[&o, &[z]]));
        all.push((a(&[&MIX, &fm, &fm, &xs, &tp, &ph]), ml));
        let kj = [4.0, 0.0, 0.02, 0.02, 0.0, 0.0, 0.0];
        let kv = KijModel::new(2, &ka, &[], &[]);
        let gp = mixing_ge::vdw_asym_params(&mg, &x, t, &mut w).map(|g| vec![g.a.to_f64(), g.b.to_f64()]);
        all.push((a(&[&[0.0, 2.0], &COMPS, &kj, &xs, &[350.0, 1.0, 0.0]]), gp));
        let g2 = mixing_ge::vdw_asym_params(&mg, &x, t, &mut w).map(|g| {
            let rd = g.reduced(t, p);
            (g, ricemath_cubic_eos::z_phase(pr, rd.a, rd.b, Phase::Vapor))
        });
        let ln = g2.and_then(|(g, z)| { mixing_ge::ln_phi_ge(&mg, &g, t, p, z?, &w, &mut o)?; Ok(lead(&[], &[&o])) });
        all.push((a(&[&[0.0, 2.0], &COMPS, &kj, &xs, &[350.0, 1e6, 1.0, 1.0, 0.0]]), ln));
        all.push((a(&[&[2.0], &kj, &[0.0, 1.0, 350.0]]), kv.map(|k| vec![k.value(0, 1, t).to_f64()])));
        let (mut x1, mut y1) = (vec![T::ZERO; 2], vec![T::ZERO; 2]);
        let fl = ricemath_cubic_eos::flash_stable::pt_flash_stable(&m, &x, t, p, &mut w, &mut x1, &mut y1).map(|q| lead(&[f64::from(flash_phase_code(q.phase)), q.v.to_f64(), q.z_liquid.to_f64(), q.z_vapor.to_f64(), f64::from(q.iterations)], &[&x1, &y1]));
        all.push((a(&[&MIX, &xs, &tp]), fl));
        // The energy flash and the envelope functions: the arguments and the core calls are written twice, once as the list and once as the call.
        let cp = [30.0, 0.01, 1e-5, 35.0, 0.01, 1e-5];
        let rf = [300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0];
        let ideal: Vec<IdealGasCp<'_, T>> = [&rf[..4], &rf[4..]].iter().map(|q| IdealGasCp { coefficients: &[], t_ref: f(q[0]), p_ref: f(q[1]), h_ref: f(q[2]), s_ref: f(q[3]) }).collect();
        let cps: Vec<Vec<T>> = vec![s::<T>(&cp[..3]), s::<T>(&cp[3..])];
        let ideal: Vec<IdealGasCp<'_, T>> = ideal.iter().zip(&cps).map(|(i, c)| IdealGasCp { coefficients: c, ..*i }).collect();
        let input = EnergyFlashInput { p, target: f(0.0), t_min: f(250.0), t_max: f(500.0) };
        for is_ph in [true, false] {
            let solved = if is_ph { flash_energy::ph_flash(&m, &x, &ideal, input, &mut w, &mut x1, &mut y1) } else { flash_energy::ps_flash(&m, &x, &ideal, input, &mut w, &mut x1, &mut y1) };
            let ef = solved.map(|q| lead(&[q.t.to_f64(), f64::from(flash_phase_code(q.flash.phase)), q.flash.v.to_f64(), q.flash.z_liquid.to_f64(), q.flash.z_vapor.to_f64(), f64::from(q.flash.iterations)], &[&x1, &y1]));
            all.push((a(&[&MIX, &xs, &[6.0], &cp, &rf, &[1e6, 0.0, 250.0, 500.0]]), ef));
        }
        let em = [2.0, 2.0, 190.56, 4.5992e6, 0.0114, 425.125, 3.796e6, 0.201, 0.0];
        let ecs = [Component { tc: f(190.56), pc: f(4.5992e6), omega: f(0.0114) }, Component { tc: f(425.125), pc: f(3.796e6), omega: f(0.201) }];
        let Ok(em_mix) = Mixture::new(Family::Pr, &ecs, &[]) else { return Vec::new() };
        let ez = s::<T>(&[0.4, 0.6]);
        let flat = |pts: &[EnvelopePoint<T>], inc: &[T], w: usize, n: usize| { let mut r = Vec::new(); for q in pts.iter().take(w) { r.extend([q.t.to_f64(), q.p.to_f64(), q.z_liquid.to_f64(), q.z_vapor.to_f64()]); } r.extend(inc.iter().take(n * w).map(|q| q.to_f64())); r };
        let mut pts = vec![EnvelopePoint::<T>::default(); 8];
        let mut inc = vec![T::ZERO; 16];
        let mut ew = vec![T::ZERO; envelope::full_envelope_work_size(2)];
        let pe = envelope::phase_envelope(&em_mix, &ez, f(250.0), &mut ew, &mut pts, &mut inc).map_err(|e| e.error).map(|q| { let mut r = vec![cnt(q.written), cnt(q.max_temperature), cnt(q.max_pressure)]; r.extend(flat(&pts, &inc, q.written, 2)); r });
        all.push((a(&[&em, &xs, &[250.0, 8.0]]), pe));
        let mut pts = vec![EnvelopePoint::<T>::default(); 8];
        let mut inc = vec![T::ZERO; 16];
        let o = EnvelopeOptions { branch: EnvelopeBranch::Dew, step: f(0.03125), points: 8 };
        let pw = envelope::phase_envelope_with_options(&em_mix, &ez, f(250.0), o, &mut ew, &mut pts, &mut inc).map_err(|e| e.error).map(|q| { let mut r = vec![cnt(q.written), cnt(q.max_temperature), cnt(q.max_pressure)]; r.extend(flat(&pts, &inc, q.written, 2)); r });
        all.push((a(&[&em, &xs, &[250.0, 1.0, 0.03125, 8.0]]), pw));
        let pm = [2.0, 1.0, 190.6, 4.6e6, 0.011, 0.0];
        let pcs = [Component { tc: f(190.6), pc: f(4.6e6), omega: f(0.011) }];
        let Ok(pure) = Mixture::new(Family::Pr, &pcs, &[]) else { return Vec::new() };
        let mut cw = vec![T::ZERO; envelope::critical_work_size(1)];
        let cr = envelope::critical_point(&pure, &[T::ONE], &mut cw).map(|c| vec![c.t.to_f64(), c.p.to_f64(), c.v.to_f64()]);
        all.push((a(&[&pm, &[1.0]]), cr));
        let cf = envelope::critical_point_from(&pure, &[T::ONE], (f(200.0), f(1.2e-4)), &mut cw).map(|c| vec![c.t.to_f64(), c.p.to_f64(), c.v.to_f64()]);
        all.push((a(&[&pm, &[1.0], &[200.0, 1.2e-4]]), cf));
        let mut pts = vec![EnvelopePoint::<T>::default(); 801];
        let mut inc = vec![T::ZERO; 1602];
        let fo = FullEnvelopeOptions { step: f(0.03125), points: 400 };
        let fu = envelope::full_phase_envelope(&pure, &[T::ONE], f(140.0), fo, &mut vec![T::ZERO; envelope::full_envelope_work_size(1)], &mut pts, &mut inc).map_err(|e| e.error).map(|q| { let (c, ma, mb) = (q.critical, q.max_temperature, q.max_pressure); let mut r = vec![cnt(q.written), cnt(q.critical_index), c.t.to_f64(), c.p.to_f64(), c.v.to_f64(), ma.t.to_f64(), ma.p.to_f64(), ma.z_liquid.to_f64(), ma.z_vapor.to_f64(), mb.t.to_f64(), mb.p.to_f64(), mb.z_liquid.to_f64(), mb.z_vapor.to_f64()]; r.extend(flat(&pts, &inc, q.written, 1)); r });
        all.push((a(&[&pm, &[1.0], &[140.0, 0.03125, 400.0]]), fu));
        all
    }
    fn cnt(n: usize) -> f64 {
        f64::from(u32::try_from(n).unwrap_or(u32::MAX))
    }
    fn bits(x: &[f64]) -> Vec<u64> {
        x.iter().map(|y| y.to_bits()).collect()
    }
    fn agree<T: Float>() {
        let cs = cases::<T>();
        assert_eq!(cs.len(), FUNCTION_NAMES.len());
        for (i, (args, want)) in cs.iter().enumerate() {
            let mut out = Vec::new();
            let got = call::<T>(u32::try_from(i).unwrap_or(0), args, &mut out);
            match want {
                Ok(w) => assert!(
                    got.is_ok() && bits(&out) == bits(w),
                    "function {i}: {got:?}"
                ),
                Err(e) => assert!(
                    want.is_ok(),
                    "function {i}: the test input gives the core error {e:?}"
                ),
            }
        }
    }
    #[test]
    fn every_function_gives_the_core_bits_f64() {
        agree::<f64>();
    }
    #[test]
    fn every_function_gives_the_core_bits_f32() {
        agree::<f32>();
    }
    #[test]
    fn core_errors_give_the_c_code_and_field() -> Result<(), String> {
        let mut out = Vec::new();
        let nan = f64::NAN;
        let bad = [
            (2_u32, vec![2.0, nan], 513, "omega"),
            (18, vec![1e-6, nan, 1e6], 513, "t"),
            (21, vec![300.0, 5e6, 0.1, nan], 513, "t"),
        ];
        for (f, args, code, field) in bad {
            let r = call::<f64>(f, &args, &mut out);
            let Err(Fault::Core(e)) = r else {
                return Err(format!("function {f}: {r:?}"));
            };
            let d = e.detail();
            let text: Vec<u8> = d
                .field
                .iter()
                .flat_map(|c| c.to_ne_bytes())
                .take_while(|b| *b != 0)
                .collect();
            assert_eq!(
                (d.code, String::from_utf8_lossy(&text).into_owned()),
                (code, field.to_owned()),
                "function {f}"
            );
        }
        Ok(())
    }
    #[test]
    fn a_wrong_call_gives_100_and_an_empty_result() {
        let mut out = vec![1.0];
        for (f, args) in [
            (2_u32, vec![2.0]),
            (2, vec![2.0, 0.1, 0.1]),
            (99, vec![]),
            (0, vec![9.0]),
            (0, vec![0.5]),
        ] {
            assert!(
                matches!(call::<f64>(f, &args, &mut out), Err(Fault::BadCall(_))),
                "{f}"
            );
            assert_eq!(out.len(), 0);
        }
        rm_cubiceos_wasm_args(1);
        assert_eq!(rm_cubiceos_wasm_call(2), RM_CUBICEOS_WASM_BAD_CALL);
        assert_eq!(rm_cubiceos_wasm_result_len(), 0);
        assert_eq!(rm_cubiceos_wasm_function_count(), 56);
    }
}
