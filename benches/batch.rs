//! Dependency-free batch timing and documentation checks.
use std::fs;

// Given the benchmark document, when parsed, then each function has all sizes and three timings.
#[test]
fn benchmark_table_has_all_measurements() -> Result<(), Box<dyn std::error::Error>> {
    let document = fs::read_to_string("docs/benchmarks.md")?;
    assert!(document.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch"));
    assert!(document.contains("Processor family:"));
    assert!(document.contains("Compiler:"));
    assert!(document.contains("| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |"));
    let rows: Vec<_> = document.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 18);
    for function in ["m_factor", "alpha", "ln_phi_shift"] {
        for precision in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let prefix = format!("| `{function}` | {precision} | {size} |");
                let matching: Vec<_> = rows.iter().filter(|line| line.starts_with(&prefix)).collect();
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
fn readme_explains_simd() -> Result<(), Box<dyn std::error::Error>> {
    let readme = fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar functions"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}
