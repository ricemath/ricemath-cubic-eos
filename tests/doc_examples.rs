//! Executable README examples and checks for the documentation landing page.

#[test]
fn readme_has_task_sections_in_order() {
    // Given the landing page, when scanned, then its task sections appear in order.
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Find a function",
        "## Check inputs and handle errors",
        "## Understand accuracy and validation",
        "## Other languages",
        "## Citations and licence",
    ] {
        let found = rest.find(heading);
        assert!(
            found.is_some(),
            "missing or out-of-order section: {heading}"
        );
        if let Some(offset) = found {
            rest = &rest[offset + heading.len()..];
        }
    }
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let comps = [comp];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6); // temperature K, pressure Pa
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    assert!(z > r.b); // molar volume is Z R T / P in m³/mol
    Ok::<(), eos::Error>(())
}

#[test]
fn readme_rust_blocks_match_executable_tests() {
    // Given every README Rust block, when compared with the tests, then its body is present.
    let source = include_str!("doc_examples.rs");
    let compact_source: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    let readme = include_str!("../README.md");
    let mut count = 0;
    for fenced in readme.split("```rust\n").skip(1) {
        let body = fenced.split("```").next().unwrap_or_default();
        let compact_body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        assert_ne!(compact_body, "");
        assert!(compact_source.contains(&compact_body));
        count += 1;
    }
    assert_eq!(
        count, 1,
        "add a separate executable test for each new block"
    );
}

#[test]
fn readme_indexes_every_root_function_with_units() {
    // Given root re-exports, when each function is looked up, then its table row has units.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    let mut count = 0;
    for export in root.split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit("::").next().unwrap_or_default();
        for name in names.split(['{', '}', ',', ' ', '\n']) {
            if name.starts_with(char::is_lowercase) {
                let prefix = format!("| `{name}` |");
                let row = readme.lines().find(|line| line.starts_with(&prefix));
                assert!(row.is_some(), "missing function row: {name}");
                assert!(
                    row.unwrap_or_default().contains('('),
                    "missing units: {name}"
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 23);
}

fn quoted_values(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

#[test]
fn guides_have_task_sections_and_tested_blocks() -> std::io::Result<()> {
    // Given the four guides, when read, then each has units, errors, accuracy and a tested block.
    let source = include_str!("doc_examples.rs");
    let compact_source = compact_rust(source);
    for page in [
        "compute-pure-and-mixture-eos-parameters",
        "compute-compressibility-factors-and-fugacity",
        "compute-residual-properties",
        "compute-pressure-and-translated-volume",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path)?;
        assert!(guide.lines().count() <= 70, "{page}");
        for section in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(section), "{page}: {section}");
        }
        let mut count = 0;
        for fenced in guide.split("```rust\n").skip(1) {
            let body = fenced.split("```").next().unwrap_or_default();
            let compact = compact_rust(body);
            assert!(
                !compact.is_empty() && compact_source.contains(&compact),
                "{page}"
            );
            count += 1;
        }
        assert_eq!(count, 1, "{page}: one example per page");
    }
    Ok(())
}

fn compact_rust(source: &str) -> String {
    source
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(",}", "}")
        .replace(",)", ")")
        .replace(",]", "]")
}

#[test]
fn package_and_repository_metadata_obey_limits() {
    // Given the metadata, when read, then descriptions and search lists obey their limits.
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (document, limit) in [(cargo, 200), (metadata, 350)] {
        let description = document
            .lines()
            .find(|line| line.starts_with("description = "))
            .unwrap_or_default();
        let values = quoted_values(description);
        assert_eq!(values.len(), 1);
        assert!(values.iter().all(|v| !v.is_empty() && v.len() <= limit));
    }
    for (document, key, minimum, maximum) in [
        (cargo, "keywords", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let line = document
            .lines()
            .find(|line| line.starts_with(&format!("{key} = ")))
            .unwrap_or_default();
        let values = quoted_values(line);
        assert!((minimum..=maximum).contains(&values.len()), "{key}");
        assert!(values.iter().all(|value| !value.is_empty()));
        if key != "search_phrases" {
            assert!(values.iter().all(|value| {
                value
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            }));
        }
    }
    let categories = cargo
        .lines()
        .find(|line| line.starts_with("categories = "))
        .unwrap_or_default();
    assert_eq!(
        quoted_values(categories),
        ["science", "mathematics", "no-std"]
    );
}

#[test]
fn compute_pure_and_mixture_eos_parameters_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    // Given pure and binary inputs, when parameters are computed, then b obeys linear mixing.
    use ricemath_cubic_eos as eos;
    let comps = [
        eos::Component {
            tc: 190.564_f64,
            pc: 4.5992e6,
            omega: 0.011_42,
        },
        eos::Component {
            tc: 425.125,
            pc: 3.796e6,
            omega: 0.201,
        },
    ];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; 2 * eos::MIX_WORK];
    let t = 300.0; // K
    let a = eos::pure_a(eos::Family::Pr, &comps[0], t)?;
    let b = eos::pure_b(eos::Family::Pr, &comps[0])?;
    let da = eos::pure_da_dt(eos::Family::Pr, &comps[0], t)?;
    let params = eos::mixture_params(&mix, &[0.4, 0.6], t, &mut work)?;
    println!("a={a} Pa m^6/mol^2, b={b} m^3/mol, da/dT={da} Pa m^6/(mol^2 K)");
    println!("mixture: {params:?}"); // a: Pa m^6/mol^2, b: m^3/mol, da_dt: Pa m^6/(mol^2 K)
    let expected_b = 0.4 * b + 0.6 * eos::pure_b(eos::Family::Pr, &comps[1])?;
    assert!((params.b - expected_b).abs() <= 16.0 * f64::EPSILON * expected_b);
    Ok::<(), eos::Error>(())
}

#[test]
fn compute_compressibility_factors_and_fugacity_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    // Given the guide inputs, when its example runs, then the stated consistency checks pass.
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let (t, p) = (300.0, 5e6); // K, Pa
    let params = eos::mixture_params(&mix, &[1.0], t, &mut work)?;
    let r = params.reduced(t, p);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    let roots = eos::z_roots(eos::Family::Pr, r.a, r.b)?;
    let mut ln_phi = [0.0];
    eos::ln_phi(&mix, &[1.0], t, p, z, &mut work, &mut ln_phi)?;
    println!(
        "Z={z}, roots={}, ln(phi)={}, phi={}",
        roots.count,
        ln_phi[0],
        ln_phi[0].exp()
    );
    assert!(z > r.b && ln_phi[0].is_finite());
    Ok::<(), eos::Error>(())
}

#[test]
fn compute_residual_properties_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    // Given the guide inputs, when its example runs, then the stated consistency checks pass.
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let (t, p) = (300.0, 5e6); // K, Pa
    let params = eos::mixture_params(&mix, &[1.0], t, &mut work)?;
    let r = params.reduced(t, p);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    let h = eos::residual_enthalpy(&mix, &[1.0], t, p, z, &mut work)?;
    let s = eos::residual_entropy(&mix, &[1.0], t, p, z, &mut work)?;
    let g = eos::residual_gibbs(&mix, &[1.0], t, p, z, &mut work)?;
    println!("h_res={h} J/mol, s_res={s} J/(mol K), g_res={g} J/mol");
    assert!((g - (h - t * s)).abs() <= 65536.0 * f64::EPSILON * g.abs());
    Ok::<(), eos::Error>(())
}

#[test]
fn compute_pressure_and_translated_volume_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    // Given the guide inputs, when its example runs, then the stated consistency checks pass.
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let (t, p) = (300.0, 5e6); // K, Pa
    let params = eos::mixture_params(&mix, &[1.0], t, &mut work)?;
    let r = params.reduced(t, p);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    let v = z * eos::GAS_CONSTANT * t / p; // untranslated m^3/mol
    let recovered = eos::pressure(&mix, &[1.0], t, v, &mut work)?;
    let shifts = [0.0]; // caller-supplied m^3/mol; zero demonstrates the identity
    let translated = eos::translated_volume(&[1.0], &shifts, v)?;
    let correction = eos::ln_phi_shift(shifts[0], t, p)?;
    println!(
        "P={recovered} Pa, v={v} m^3/mol, translated={translated} m^3/mol, delta ln(phi)={correction}"
    );
    assert!((recovered - p).abs() <= 1_048_576.0 * f64::EPSILON * p);
    assert_eq!(translated.to_bits(), v.to_bits());
    Ok::<(), eos::Error>(())
}

#[test]
fn estimate_k_values_and_solve_rachford_rice_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let k = eos::wilson_k(&comp, 150.0, 1e5)?; // K, Pa
    let ln_k = eos::wilson_ln_k(&comp, 150.0, 1e5)?;
    assert!(k > 1.0);
    assert!((ln_k - k.ln()).abs() < 1e-9);
    // pressure (Pa) where the Wilson K value is one
    let p_sat = eos::wilson_pressure(&comp, 150.0)?;
    assert!(p_sat > 1e5);
    Ok::<(), eos::Error>(())
}

#[test]
fn estimate_k_values_and_solve_rachford_rice_block_2() -> Result<(), ricemath_cubic_eos::Error> {
    use ricemath_cubic_eos as eos;
    let z = [0.5_f64, 0.5];
    let k = [2.0, 0.5];
    let v = eos::rachford_rice(&z, &k)?;
    assert!((v - 0.5).abs() < 1e-12);
    Ok::<(), eos::Error>(())
}

#[test]
fn estimate_k_values_and_solve_rachford_rice_block_3() -> Result<(), ricemath_cubic_eos::Error> {
    use ricemath_cubic_eos as eos;
    let z = [0.5_f64, 0.5];
    let k = [2.0, 0.5];
    let v = eos::rachford_rice(&z, &k)?;
    let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
    eos::phase_compositions(&z, &k, v, &mut x, &mut y)?;
    assert!((x[0] + x[1] - 1.0).abs() < 1e-12);
    assert!((y[0] - k[0] * x[0]).abs() < 1e-12);
    Ok::<(), eos::Error>(())
}

#[test]
fn compute_pt_flash_block_1() -> Result<(), ricemath_cubic_eos::Error> {
    use ricemath_cubic_eos as eos;
    let comps = [
        eos::Component {
            tc: 190.564_f64,
            pc: 4.5992e6,
            omega: 0.011_42,
        },
        eos::Component {
            tc: 425.12,
            pc: 3.796e6,
            omega: 0.2,
        },
    ];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let z = [0.5, 0.5];
    let mut work = [0.0; eos::FLASH_WORK * 2];
    let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
    let f = eos::pt_flash(&mix, &z, 300.0, 2e6, &mut work, &mut x, &mut y)?; // K, Pa
    assert!(f.iterations >= 1 && f.iterations <= 500);
    match f.phase {
        eos::FlashPhase::TwoPhase => assert!(f.v > 0.0 && f.v < 1.0),
        eos::FlashPhase::Single => assert!(f.v.is_nan()),
        _ => {}
    }
    Ok::<(), eos::Error>(())
}

#[test]
fn guide_pages_and_readme_links_resolve() -> std::io::Result<()> {
    // Given README.md and every guide page, when links are read, then each target exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        files.push(entry?.path());
    }
    for file in files {
        let text = std::fs::read_to_string(&file)?;
        let base = file.parent().unwrap_or(root);
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or_default();
            if target.starts_with("http") || target.is_empty() {
                continue;
            }
            let path = target.split('#').next().unwrap_or_default();
            assert!(base.join(path).exists(), "{}: {target}", file.display());
        }
    }
    Ok(())
}
