//! Dependency-free plain-call timings and explicit API baseline generation.
use core::hint::black_box;
use ricemath_cubic_eos::{Family, Float, alpha, ln_phi_shift, m_factor};
use std::fs;
use std::io::{self, Write};
use std::time::Instant;

#[path = "../tests/plain_support/mod.rs"]
mod plain_api;

fn measure<T: Float>(precision: &str, writer: &mut impl Write) -> io::Result<()> {
    let count = 1_000_000_u32;
    for name in ["m_factor", "alpha", "ln_phi_shift"] {
        let mut samples = [0.0_f64; 5];
        for sample in &mut samples {
            let start = Instant::now();
            for i in 0..count {
                let x = T::from_f64(0.1 + f64::from(i % 101) / 100.0);
                let result = match name {
                    "m_factor" => m_factor(black_box(Family::Pr78), black_box(x)),
                    "alpha" => alpha(
                        black_box(Family::Pr78),
                        black_box(x),
                        black_box(T::from_f64(0.8)),
                    ),
                    _ => ln_phi_shift(
                        black_box(x * T::from_f64(1e-5)),
                        black_box(T::from_f64(300.0)),
                        black_box(T::from_f64(1e5)),
                    ),
                };
                let _ = black_box(result);
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(count);
        }
        samples.sort_by(f64::total_cmp);
        writeln!(
            writer,
            "| {name} | {precision} | {:.3} |",
            samples.get(2).copied().unwrap_or(0.0)
        )?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    if std::env::args().any(|arg| arg == "--generate") {
        let data = plain_api::serialize(&plain_api::snapshot()?)?;
        fs::create_dir_all("tests/data")?;
        fs::write("tests/data/plain_api.txt", data)?;
        return Ok(());
    }
    // Cargo may invoke custom benchmarks with --test during all-target test runs.
    if std::env::args().any(|arg| arg == "--test") {
        return Ok(());
    }
    let mut writer = io::stdout().lock();
    writeln!(
        writer,
        "| Function | Type | Plain call ns/call |\n|---|---|---:|"
    )?;
    measure::<f64>("f64", &mut writer)?;
    measure::<f32>("f32", &mut writer)?;
    Ok(())
}
