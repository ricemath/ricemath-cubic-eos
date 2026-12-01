//! Replay all release 0.1 fixtures and write deterministic validation measurements.
#[path = "../tests/common/mod.rs"]
mod common;

use common::{case, family, index, phase};
use ricemath_cubic_eos::{
    Component, Error, FLASH_WORK, Family, FlashPhase, Float, MIX_WORK, Mixture, alpha, ln_phi,
    ln_phi_shift, m_factor, mixture_params, omega_a, omega_b, phase_compositions, pressure,
    pt_flash, pure_a, pure_b, pure_da_dt, rachford_rice, residual_enthalpy, residual_entropy,
    residual_gibbs, translated_volume, wilson_k, wilson_ln_k, wilson_pressure, z_phase, z_roots,
};
use std::io::{self, Write};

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

fn pressure_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    pressure(&mix, &c.x::<T>(), a[2], a[3], &mut work)
}

fn translated_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[0].to_f64());
    translated_volume(&c.x::<T>(), &c.c::<T>(), a[1])
}

fn shift_row<T: Float>(a: &[T]) -> Result<T, Error> {
    ln_phi_shift(a[0], a[1], a[2])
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
            _ => panic!("unknown flash phase"),
        }),
        2 => f.z_liquid,
        3 => f.z_vapor,
        i if i < 4 + n => x[i - 4],
        i => y[i - 4 - n],
    })
}

type Adapter<T> = fn(&[T]) -> Result<T, Error>;
type Residual<T> = fn(&Mixture<'_, T>, &[T], T, T, T, &mut [T]) -> Result<T, Error>;

fn residual_row<T: Float>(a: &[T], function: Residual<T>) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
    function(&mix, &c.x::<T>(), a[2], a[3], a[4], &mut work)
}

fn wilson_comp<T: Float>(a: &[T]) -> Component<T> {
    Component {
        tc: a[0],
        pc: a[1],
        omega: a[2],
    }
}

// PLAN.md order, including pure_da_dt before pure_b.
fn functions<T: Float>() -> [(&'static str, Adapter<T>); 23] {
    [
        ("omega_a", |a| Ok(omega_a(fam(a)))),
        ("omega_b", |a| Ok(omega_b(fam(a)))),
        ("m_factor", |a| m_factor(fam(a), a[1])),
        ("alpha", |a| alpha(fam(a), a[1], a[2])),
        ("pure_a", |a| pure_a(fam(a), &comp(a), a[4])),
        ("pure_da_dt", |a| pure_da_dt(fam(a), &comp(a), a[4])),
        ("pure_b", |a| pure_b(fam(a), &comp(a))),
        ("mixture_params", params),
        ("z_roots", |a| {
            let r = z_roots(family(a[0].to_f64()), a[1], a[2])?;
            Ok(match index(a[3].to_f64()) {
                0 => T::from_f64(f64::from(u32::try_from(r.count).unwrap_or(u32::MAX))),
                i => r.z[i - 1],
            })
        }),
        ("z_phase", |a| {
            z_phase(family(a[0].to_f64()), a[1], a[2], phase(a[3].to_f64()))
        }),
        ("ln_phi", coefficients),
        ("residual_enthalpy", |a| residual_row(a, residual_enthalpy)),
        ("residual_entropy", |a| residual_row(a, residual_entropy)),
        ("residual_gibbs", |a| residual_row(a, residual_gibbs)),
        ("pressure", pressure_row),
        ("translated_volume", translated_row),
        ("ln_phi_shift", shift_row),
        ("rachford_rice", |a| {
            let c = case(a[0].to_f64());
            rachford_rice(&c.x::<T>(), &c.k::<T>())
        }),
        ("phase_compositions", |a| {
            let c = case(a[0].to_f64());
            let n = c.x::<T>().len();
            let mut x = vec![T::ZERO; n];
            let mut y = vec![T::ZERO; n];
            phase_compositions(&c.x::<T>(), &c.k::<T>(), a[1], &mut x, &mut y)?;
            let i = index(a[2].to_f64());
            Ok(if i < n { x[i] } else { y[i - n] })
        }),
        ("wilson_k", |a| wilson_k(&wilson_comp(a), a[3], a[4])),
        ("wilson_ln_k", |a| wilson_ln_k(&wilson_comp(a), a[3], a[4])),
        ("wilson_pressure", |a| {
            wilson_pressure(&wilson_comp(a), a[3])
        }),
        ("pt_flash", flash_value),
    ]
}

fn entry<T: Float>(
    out: &mut impl Write,
    name: &str,
    adapter: Adapter<T>,
    comma: &str,
) -> io::Result<()> {
    let report = common::replay::<T, _>(name, adapter);
    let (rows, error_rows, x_rows) = report.counts();
    let k = common::rows::<T>()
        .iter()
        .filter(|r| r.function == name && r.error.is_none())
        .map(|r| r.k)
        .fold(0.0_f64, f64::max);
    assert!(report.worst.is_finite() && report.worst <= k);
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    writeln!(
        out,
        "  {{\"function\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e},\"k\":{k:.3e}}}{comma}",
        report.worst
    )
}

fn write_report(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "[")?;
    for (i, ((name, f64_adapter), (f32_name, f32_adapter))) in functions::<f64>()
        .into_iter()
        .zip(functions::<f32>())
        .enumerate()
    {
        assert_eq!(name, f32_name);
        entry(out, name, f64_adapter, ",")?;
        entry(out, name, f32_adapter, if i == 22 { "" } else { "," })?;
    }
    writeln!(out, "]")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report OUTPUT")?;
    let mut out = io::BufWriter::new(std::fs::File::create(path)?);
    write_report(&mut out)?;
    out.flush()?;
    Ok(())
}
