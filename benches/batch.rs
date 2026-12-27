//! Dependency-free batch timing and documentation checks.
use std::fs;

// Given the benchmark document, when parsed, then each function has all sizes and three timings.
#[test]
fn benchmark_table_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    let document = fs::read_to_string("docs/benchmarks.md")?;
    assert!(
        document
            .contains("cargo test --offline --locked -j 2 --release --features simd --bench batch")
    );
    assert!(document.contains("Processor family:"));
    assert!(document.contains("Compiler:"));
    assert!(document.contains("| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |"));
    let rows: Vec<_> = document
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
    assert_eq!(rows.len(), 18);
    for function in ["m_factor", "alpha", "ln_phi_shift"] {
        for precision in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let prefix = format!("| `{function}` | {precision} | {size} |");
                let matching: Vec<_> = rows
                    .iter()
                    .filter(|line| line.starts_with(&prefix))
                    .collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                let cells: Vec<_> = matching[0].split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for cell in &cells[4..7] {
                    let value: f64 = cell.parse()?;
                    assert!(value.is_finite() && value > 0.0);
                }
            }
        }
    }
    Ok(())
}

// Given the README, when read, then SIMD activation and the bit guarantee are explicit.
#[test]
fn readme_explains_simd() -> Result<(), Box<dyn core::error::Error>> {
    let readme = fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar functions"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}

#[cfg(feature = "simd")]
mod timing {
    use core::hint::black_box;
    use ricemath_cubic_eos::batch::{
        BatchError, alpha_batch, batch_kernel, force_scalar_kernel, ln_phi_shift_batch,
        m_factor_batch,
    };
    use ricemath_cubic_eos::{Error, Family, Float, alpha, ln_phi_shift, m_factor};
    use std::io::{self, Write};
    use std::time::Instant;

    #[derive(Clone, Copy)]
    enum Operation {
        Factor,
        Alpha,
        Shift,
    }

    struct Inputs<T> {
        omega: Vec<T>,
        tr: Vec<T>,
        c: Vec<T>,
        t: Vec<T>,
        p: Vec<T>,
    }

    impl<T: Float> Inputs<T> {
        fn new(n: usize) -> Self {
            let series = |lo: f64, span: f64| {
                (0..n)
                    .map(|i| {
                        let fraction = f64::from(u32::try_from(i % 101).unwrap_or(0)) / 101.0;
                        T::from_f64(lo + span * fraction)
                    })
                    .collect()
            };
            Self {
                omega: series(-0.2, 1.4),
                tr: series(0.3, 1.7),
                c: series(-1e-4, 2e-4),
                t: series(100.0, 500.0),
                p: series(1e4, 9e6),
            }
        }

        fn scalar(&self, op: Operation, out: &mut [Result<T, Error>]) {
            match op {
                Operation::Factor => {
                    for (r, omega) in out.iter_mut().zip(&self.omega) {
                        *r = m_factor(Family::Pr78, *omega);
                    }
                }
                Operation::Alpha => {
                    for ((r, omega), tr) in out.iter_mut().zip(&self.omega).zip(&self.tr) {
                        *r = alpha(Family::Pr78, *omega, *tr);
                    }
                }
                Operation::Shift => {
                    for (((r, c), t), p) in out.iter_mut().zip(&self.c).zip(&self.t).zip(&self.p) {
                        *r = ln_phi_shift(*c, *t, *p);
                    }
                }
            }
        }

        fn batch(&self, op: Operation, out: &mut [Result<T, Error>]) -> Result<(), BatchError> {
            match op {
                Operation::Factor => m_factor_batch(Family::Pr78, &self.omega, out),
                Operation::Alpha => alpha_batch(Family::Pr78, &self.omega, &self.tr, out),
                Operation::Shift => ln_phi_shift_batch(&self.c, &self.t, &self.p, out),
            }
        }
    }

    fn measure<T: Float>(
        inputs: &Inputs<T>,
        op: Operation,
        mode: usize,
        out: &mut [Result<T, Error>],
    ) -> Result<f64, BatchError> {
        let mut samples = [0.0_f64; 5];
        let repeats = 1_000_000 / out.len();
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..repeats {
                if mode == 0 {
                    black_box(inputs).scalar(op, black_box(out));
                } else {
                    black_box(inputs).batch(op, black_box(out))?;
                }
                black_box(&*out);
            }
            let count = u32::try_from(repeats * out.len()).unwrap_or(1);
            *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(count);
        }
        samples.sort_by(f64::total_cmp);
        Ok(samples[2])
    }

    fn run<T: Float>(
        precision: &str,
        writer: &mut impl Write,
    ) -> Result<(), Box<dyn core::error::Error>> {
        for n in [64, 1000, 100_000] {
            let inputs = Inputs::<T>::new(n);
            let mut out = vec![Ok(T::ZERO); n];
            let mut reference = out.clone();
            for (op, name) in [
                (Operation::Factor, "m_factor"),
                (Operation::Alpha, "alpha"),
                (Operation::Shift, "ln_phi_shift"),
            ] {
                inputs.scalar(op, &mut reference);
                let mut times = [0.0; 3];
                for (mode, time) in times.iter_mut().enumerate() {
                    force_scalar_kernel(mode == 1);
                    // Warm up, and verify all output bits before measuring this mode.
                    if mode == 0 {
                        inputs.scalar(op, &mut out);
                    } else {
                        inputs
                            .batch(op, &mut out)
                            .map_err(|e| io::Error::other(e.to_string()))?;
                    }
                    for (actual, expected) in out.iter().zip(&reference) {
                        match (*actual, *expected) {
                            (Ok(a), Ok(b)) => {
                                assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
                            }
                            _ => assert_eq!(actual, expected),
                        }
                    }
                    *time = measure(&inputs, op, mode, &mut out)
                        .map_err(|e| io::Error::other(e.to_string()))?;
                }
                writeln!(
                    writer,
                    "| `{name}` | {precision} | {n} | {:.3} | {:.3} | {:.3} |",
                    times[0], times[1], times[2]
                )?;
            }
        }
        Ok(())
    }

    // Run explicitly in release mode. The ordinary gate only compiles this timing test.
    #[test]
    #[ignore = "timings require an explicit release-mode run"]
    fn measure_batches() -> Result<(), Box<dyn core::error::Error>> {
        force_scalar_kernel(false);
        #[cfg(target_arch = "aarch64")]
        assert_ne!(batch_kernel(), "scalar", "a SIMD processor is required");
        let mut writer = io::stdout().lock();
        writeln!(writer, "Kernel: {}", batch_kernel())?;
        writeln!(
            writer,
            "| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |"
        )?;
        writeln!(writer, "|---|---|---:|---:|---:|---:|")?;
        run::<f32>("f32", &mut writer)?;
        run::<f64>("f64", &mut writer)?;
        force_scalar_kernel(false);
        Ok(())
    }
}
