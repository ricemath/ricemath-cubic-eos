//! Writes the validation report as JSON to the path of the first argument.
//!
//! One line for each function of `PLAN.md` and each type (`f64` first, then `f32`): the rows,
//! the error rows, the route X rows, the largest route O error in units of `eps * scale` and
//! the largest `k` of the rows. The output is the same bytes on every run. The gate compares
//! it with `docs/validation-report.json`.

#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    reason = "the test helper is written for tests and panics on a failed row"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::fmt::Write as _;

use common::{Report, case, family, index, phase, replay};
use ricemath_cubic_eos::{
    Component, Error, FLASH_WORK, Family, FlashPhase, Float, MIX_WORK, Mixture, alpha, ln_phi,
    ln_phi_shift, m_factor, mixture_params, omega_a, omega_b, phase_compositions, pressure,
    pt_flash, pure_a, pure_b, pure_da_dt, rachford_rice, residual_enthalpy, residual_entropy,
    residual_gibbs, translated_volume, wilson_k, wilson_ln_k, wilson_pressure, z_phase, z_roots,
};

type Entry = (&'static str, Report);

fn comp<T: Float>(a: &[T]) -> Component<T> {
    Component {
        tc: a[1],
        pc: a[2],
        omega: a[3],
    }
}

fn fam<T: Float>(a: &[T]) -> Family {
    family(a[0].to_f64())
}

/// `mixture_params (family, case, t, code)`.
fn params<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    let p = mixture_params(&mix, &c.x::<T>(), a[2], &mut work)?;
    Ok(match index(a[3].to_f64()) {
        0 => p.a,
        1 => p.b,
        2 => p.da_dt,
        i => work[2 * n + i - 3],
    })
}

fn coefficients<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    let mut out = vec![T::ZERO; n];
    ln_phi(&mix, &c.x::<T>(), a[2], a[3], a[4], &mut work, &mut out)?;
    Ok(out[index(a[5].to_f64())])
}

type Residual<T> = fn(&Mixture<'_, T>, &[T], T, T, T, &mut [T]) -> Result<T, Error>;

fn residual_row<T: Float>(function: Residual<T>, a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
    function(&mix, &c.x::<T>(), a[2], a[3], a[4], &mut work)
}

fn pressure_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
    pressure(&mix, &c.x::<T>(), a[2], a[3], &mut work)
}

fn translated_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[0].to_f64());
    translated_volume(&c.x::<T>(), &c.c::<T>(), a[1])
}

fn roots_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let r = z_roots(family(a[0].to_f64()), a[1], a[2])?;
    Ok(match index(a[3].to_f64()) {
        0 => T::from_f64(f64::from(u32::try_from(r.count).unwrap_or(u32::MAX))),
        i => r.z[i - 1],
    })
}

fn compositions_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[0].to_f64());
    let n = c.x::<T>().len();
    let mut x = vec![T::ZERO; n];
    let mut y = vec![T::ZERO; n];
    phase_compositions(&c.x::<T>(), &c.k::<T>(), a[1], &mut x, &mut y)?;
    let i = index(a[2].to_f64());
    Ok(if i < n { x[i] } else { y[i - n] })
}

fn flash_value<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; FLASH_WORK * n];
    let mut x = vec![T::ZERO; n];
    let mut y = vec![T::ZERO; n];
    let f = pt_flash(&mix, &c.x::<T>(), a[2], a[3], &mut work, &mut x, &mut y)?;
    Ok(match index(a[4].to_f64()) {
        0 => f.v,
        1 => T::from_f64(match f.phase {
            FlashPhase::Liquid => 0.0,
            FlashPhase::Vapor => 1.0,
            FlashPhase::TwoPhase => 2.0,
            FlashPhase::Single => 3.0,
            _ => 4.0,
        }),
        2 => f.z_liquid,
        3 => f.z_vapor,
        i if i < 4 + n => x[i - 4],
        i => y[i - 4 - n],
    })
}

/// The 23 functions of `PLAN.md`, in the order of its table.
fn all<T: Float>() -> Vec<Entry> {
    let w = |a: &[T]| Component {
        tc: a[0],
        pc: a[1],
        omega: a[2],
    };
    vec![
        (
            "omega_a",
            replay::<T, _>("omega_a", |a| Ok(omega_a::<T>(fam(a)))),
        ),
        (
            "omega_b",
            replay::<T, _>("omega_b", |a| Ok(omega_b::<T>(fam(a)))),
        ),
        (
            "m_factor",
            replay::<T, _>("m_factor", |a| m_factor(fam(a), a[1])),
        ),
        (
            "alpha",
            replay::<T, _>("alpha", |a| alpha(fam(a), a[1], a[2])),
        ),
        (
            "pure_a",
            replay::<T, _>("pure_a", |a| pure_a(fam(a), &comp(a), a[4])),
        ),
        (
            "pure_da_dt",
            replay::<T, _>("pure_da_dt", |a| pure_da_dt(fam(a), &comp(a), a[4])),
        ),
        (
            "pure_b",
            replay::<T, _>("pure_b", |a| pure_b(fam(a), &comp(a))),
        ),
        ("mixture_params", replay::<T, _>("mixture_params", params)),
        ("z_roots", replay::<T, _>("z_roots", roots_row)),
        (
            "z_phase",
            replay::<T, _>("z_phase", |a| {
                z_phase(family(a[0].to_f64()), a[1], a[2], phase(a[3].to_f64()))
            }),
        ),
        ("ln_phi", replay::<T, _>("ln_phi", coefficients)),
        (
            "residual_enthalpy",
            replay::<T, _>("residual_enthalpy", |a| {
                residual_row(residual_enthalpy::<T>, a)
            }),
        ),
        (
            "residual_entropy",
            replay::<T, _>("residual_entropy", |a| {
                residual_row(residual_entropy::<T>, a)
            }),
        ),
        (
            "residual_gibbs",
            replay::<T, _>("residual_gibbs", |a| residual_row(residual_gibbs::<T>, a)),
        ),
        ("pressure", replay::<T, _>("pressure", pressure_row)),
        (
            "translated_volume",
            replay::<T, _>("translated_volume", translated_row),
        ),
        (
            "ln_phi_shift",
            replay::<T, _>("ln_phi_shift", |a| ln_phi_shift(a[0], a[1], a[2])),
        ),
        (
            "rachford_rice",
            replay::<T, _>("rachford_rice", |a| {
                let c = case(a[0].to_f64());
                rachford_rice(&c.x::<T>(), &c.k::<T>())
            }),
        ),
        (
            "phase_compositions",
            replay::<T, _>("phase_compositions", compositions_row),
        ),
        (
            "wilson_k",
            replay::<T, _>("wilson_k", |a| wilson_k(&w(a), a[3], a[4])),
        ),
        (
            "wilson_ln_k",
            replay::<T, _>("wilson_ln_k", |a| wilson_ln_k(&w(a), a[3], a[4])),
        ),
        (
            "wilson_pressure",
            replay::<T, _>("wilson_pressure", |a| wilson_pressure(&w(a), a[3])),
        ),
        ("pt_flash", replay::<T, _>("pt_flash", flash_value)),
    ]
}

/// The largest `k` of the value rows of `function`.
fn max_k<T: Float>(function: &str) -> f64 {
    common::rows::<T>()
        .iter()
        .filter(|r| r.function == function)
        .fold(0.0, |m, r| m.max(r.k))
}

fn line(
    out: &mut String,
    name: &str,
    ty: &str,
    r: &Report,
    k: f64,
    last: bool,
) -> Result<(), std::fmt::Error> {
    let (rows, error_rows, x_rows) = r.counts();
    let comma = if last { "" } else { "," };
    writeln!(
        out,
        "  {{\"function\":\"{name}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e},\"k\":{k:.3e}}}{comma}",
        r.worst
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let (a, b) = (all::<f64>(), all::<f32>());
    let mut out = String::from("[\n");
    for (i, ((name, r64), (_, r32))) in a.iter().zip(b.iter()).enumerate() {
        let last = i + 1 == a.len();
        line(&mut out, name, "f64", r64, max_k::<f64>(name), false)?;
        line(&mut out, name, "f32", r32, max_k::<f32>(name), last)?;
    }
    out.push_str("]\n");
    std::fs::write(path, out)?;
    Ok(())
}
