//! Executable README examples and checks for the documentation landing page.

thread_local! {
    static PRINTED: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

macro_rules! println {
    ($($arg:tt)*) => {
        PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            printed.push_str(&format!($($arg)*));
            printed.push('\n');
        })
    };
}

fn compact(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(",}", "}")
        .replace(",)", ")")
        .replace(",]", "]")
}

fn printed_text() -> String {
    PRINTED.with(|printed| printed.borrow().clone())
}

fn clear_printed() {
    PRINTED.with(|printed| printed.borrow_mut().clear());
}

fn worked_page_blocks(heading: &str) -> (String, String) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        println!("docs/pages is not in this unpacked crate; skip worked-page check");
        return (String::new(), String::new());
    }
    let page = std::fs::read_to_string(folder.join("examples.md"))
        .expect("worked examples page is present");
    let marker = format!("\n{heading}\n");
    let start = page
        .find(&marker)
        .expect("worked example heading is present");
    let section = page[start + marker.len()..]
        .split("\n## ")
        .next()
        .unwrap_or_default();
    let rust = section
        .split("```rust\n")
        .nth(1)
        .unwrap_or_default()
        .split("\n```")
        .next()
        .unwrap_or_default();
    let printed = section
        .split("```text\n")
        .nth(1)
        .unwrap_or_default()
        .split("\n```")
        .next()
        .unwrap_or_default();
    (rust.to_string(), printed.to_string())
}

macro_rules! worked_example {
    ($heading:literal, $test:ident, { $($body:tt)* }) => {
        #[test]
        fn $test() -> Result<(), ricemath_cubic_eos::Error> {
            clear_printed();
            { $($body)* }
            let (code, result) = worked_page_blocks($heading);
            if !code.is_empty() {
                assert_eq!(compact(&code), compact(stringify!($($body)*)), "worked page code differs");
                assert_eq!(printed_text().trim_end(), result.trim_end(), "worked page result differs");
            }
            Ok(())
        }
    };
}

/// Find the code block and the printed-result block of one README section.
fn readme_blocks(heading: &str) -> (String, String) {
    let readme = include_str!("../README.md");
    let marker = format!("\n{heading}\n");
    let start = readme.find(&marker);
    assert!(start.is_some(), "missing section: {heading}");
    let rest = &readme[start.unwrap_or_default() + marker.len()..];
    let section = rest.split("\n## ").next().unwrap_or_default();
    let section = section.split("\n### ").next().unwrap_or_default();
    let section = section.rsplit("**Example:**").next().unwrap_or_default();
    let code = section.split("```rust\n").nth(1).unwrap_or_default();
    let code = code.split("\n```").next().unwrap_or_default();
    let printed = section.split("```text\n").nth(1).unwrap_or_default();
    let printed = printed.split("\n```").next().unwrap_or_default();
    (code.to_string(), printed.to_string())
}

/// Compare the shown code with the tested code and the shown result with the real result.
fn check_example(heading: &str, tested_code: &str) {
    let (code, printed) = readme_blocks(heading);
    assert_eq!(
        compact(&code),
        compact(tested_code),
        "code differs: {heading}"
    );
    assert!(!printed.is_empty(), "no printed result: {heading}");
    assert_eq!(
        printed_text().trim_end(),
        printed.trim_end(),
        "result differs: {heading}"
    );
}

macro_rules! readme_example {
    ($heading:literal, $test:ident, { $($body:tt)* }) => {
        #[test]
        fn $test() -> Result<(), ricemath_cubic_eos::Error> {
            clear_printed();
            { $($body)* }
            check_example($heading, stringify!($($body)*));
            Ok(())
        }
    };
}

macro_rules! readme_program {
    ($heading:literal, $test:ident, { $($body:tt)* }, $result:ty, [$($propagate:tt)*], $($run:tt)*) => {
        #[test]
        fn $test() -> Result<(), ricemath_cubic_eos::Error> {
            mod program {
                use super::PRINTED;
                $($body)*
                pub(crate) fn run() -> $result {
                    $($run)*
                }
            }
            clear_printed();
            program::run() $($propagate)*;
            check_example($heading, stringify!($($body)*));
            Ok(())
        }
    };
}

#[test]
fn readme_has_task_sections_in_order() {
    // Given the landing page, when scanned, then its task sections appear in order.
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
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

fn generated_number_form(source: &str, name: &str) -> bool {
    (name.ends_with("_f32") || name.ends_with("_ratio"))
        && source.lines().any(|line| {
            line.strip_prefix("pub fn ")
                .and_then(|signature| signature.split(['<', '(']).next())
                == Some(name)
        })
}

#[test]
fn readme_exemption_requires_a_generated_number_form() {
    // Given generated source, when names are checked, then only its number forms are exempt.
    let source = "pub fn alpha_ratio<A: ExactNumber>(a: A) {}\npub fn alpha_f32(a: f32) {}\npub fn alpha(a: f64) {}";
    assert!(generated_number_form(source, "alpha_ratio"));
    assert!(generated_number_form(source, "alpha_f32"));
    assert!(!generated_number_form(source, "alpha"));
    assert!(!generated_number_form(source, "handwritten_ratio"));
    assert!(!generated_number_form(source, "alpha_u_f32"));
}

#[test]
fn readme_indexes_every_root_function_with_units() {
    // Given root re-exports, when each function is looked up, then its list item has units.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    let generated = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated"))
        .expect("generated number-form directory is present")
        .map(|entry| {
            std::fs::read_to_string(entry.expect("generated source entry").path())
                .expect("generated source is readable")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut count = 0;
    for export in root.split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit("::").next().unwrap_or_default();
        for name in names.split(['{', '}', ',', ' ', '\n']) {
            // Generated adapters inherit their plain function's documentation.
            if name.starts_with(char::is_lowercase) && !generated_number_form(&generated, name) {
                let prefix = format!("- [`{name}`](#{name}): ");
                let row = readme.lines().find(|line| line.starts_with(&prefix));
                assert!(row.is_some(), "missing function item: {name}");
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

worked_example!(
    "## Estimate attraction for one substance",
    worked_attraction,
    {
        use ricemath_cubic_eos as eos;
        let methane = eos::Component {
            tc: 190.564_f64,
            pc: 4.5992e6,
            omega: 0.01142,
        };
        let a = eos::pure_a(eos::Family::Pr, &methane, 250.0).unwrap();
        println!("{a:.6}");
    }
);

worked_example!(
    "## Compare component fugacity in a mixture",
    worked_fugacity,
    {
        use ricemath_cubic_eos as eos;
        let comps = [
            eos::Component {
                tc: 190.564_f64,
                pc: 4.5992e6,
                omega: 0.01142,
            },
            eos::Component {
                tc: 425.125,
                pc: 3.796e6,
                omega: 0.201,
            },
        ];
        let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[]).unwrap();
        let mut work = [0.0; 2 * eos::MIX_WORK];
        let mut out = [0.0; 2];
        eos::ln_phi(&mix, &[0.4, 0.6], 250.0, 3e6, 0.9, &mut work, &mut out).unwrap();
        println!("{:.6} {:.5}", out[0], out[1]);
    }
);

worked_example!(
    "## Find the gas share from known K values",
    worked_phase_split,
    {
        use ricemath_cubic_eos as eos;
        let feed = [0.5_f64, 0.5];
        let k = [2.0, 0.5];
        let v = eos::rachford_rice(&feed, &k).unwrap();
        let (mut liquid, mut gas) = ([0.0; 2], [0.0; 2]);
        eos::phase_compositions(&feed, &k, v, &mut liquid, &mut gas).unwrap();
        println!(
            "v={v:.1}, x={:.6} {:.6}, y={:.6} {:.6}",
            liquid[0], liquid[1], gas[0], gas[1]
        );
    }
);

// ---- README examples (generated blocks) ----

readme_program!(
    "### A program that gets a result",
    readme_example_quick_start_result,
    {
        use ricemath_cubic_eos as eos;

        fn main() -> Result<(), eos::Error> {
            let comps = [eos::Component {
                tc: 190.564_f64,
                pc: 4.5992e6,
                omega: 0.011_42,
            }];
            let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
            let mut work = [0.0; eos::MIX_WORK];
            let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
            let r = params.reduced(300.0, 5e6);
            let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
            println!("Z = {z}");
            Ok(())
        }
    },
    Result<(), ricemath_cubic_eos::Error>,
    [?],
    main()
);

readme_program!(
    "### A program that shows an error",
    readme_example_quick_start_error,
    {
        use ricemath_cubic_eos as eos;

        fn main() {
            let comp = eos::Component {
                tc: 190.564_f64,
                pc: 4.5992e6,
                omega: 0.011_42,
            };
            match eos::pure_a(eos::Family::Pr, &comp, -5.0) {
                Ok(a) => println!("a = {a}"),
                Err(e) => println!("error: {e}"),
            }
        }
    },
    (),
    [],
    main()
);

readme_example!("### `deltas`", readme_example_deltas, {
    use ricemath_cubic_eos as eos;
    let (d1, d2) = eos::Family::Pr.deltas::<f64>();
    println!("d1 = {d1}, d2 = {d2}");
});

readme_example!("### `omega_a`", readme_example_omega_a, {
    use ricemath_cubic_eos as eos;
    let oa: f64 = eos::omega_a(eos::Family::Pr);
    println!("omega_a = {oa}");
});

readme_example!("### `omega_b`", readme_example_omega_b, {
    use ricemath_cubic_eos as eos;
    let ob: f64 = eos::omega_b(eos::Family::Pr);
    println!("omega_b = {ob}");
});

readme_example!("### `m_factor`", readme_example_m_factor, {
    use ricemath_cubic_eos as eos;
    let m = eos::m_factor(eos::Family::Pr, 0.011_42_f64)?;
    println!("m = {m}");
});

readme_example!("### `alpha`", readme_example_alpha, {
    use ricemath_cubic_eos as eos;
    let a = eos::alpha(eos::Family::Pr, 0.011_42_f64, 0.8)?;
    println!("alpha = {a}");
});

readme_example!("### `pure_a`", readme_example_pure_a, {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let a = eos::pure_a(eos::Family::Pr, &comp, 300.0)?;
    println!("a = {a} Pa m^6/mol^2");
});

readme_example!("### `pure_da_dt`", readme_example_pure_da_dt, {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let d = eos::pure_da_dt(eos::Family::Pr, &comp, 300.0)?;
    println!("da/dT = {d} Pa m^6/(mol^2 K)");
});

readme_example!("### `pure_b`", readme_example_pure_b, {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let b = eos::pure_b(eos::Family::Pr, &comp)?;
    println!("b = {b} m^3/mol");
});

readme_example!("### `new`", readme_example_new, {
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
    let kij = [0.0, 0.02, 0.02, 0.0];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &kij)?;
    println!("{} components", mix.count());
});

readme_example!("### `family`", readme_example_family, {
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
    println!("family = {:?}", mix.family());
});

readme_example!("### `components`", readme_example_components, {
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
    let c = mix.components();
    println!("tc of component 1 = {} K", c[1].tc);
});

readme_example!("### `count`", readme_example_count, {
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
    println!("count = {}", mix.count());
});

readme_example!("### `kij`", readme_example_kij, {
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
    let kij = [0.0, 0.02, 0.02, 0.0];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &kij)?;
    println!("kij(0, 1) = {}", mix.kij(0, 1));
});

readme_example!("### `mixture_params`", readme_example_mixture_params, {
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
    let mut work = [0.0; 2 * eos::MIX_WORK];
    let p = eos::mixture_params(&mix, &[0.4, 0.6], 300.0, &mut work)?;
    println!("{p:?}");
});

readme_example!("### `mixture_d2a_dt2`", readme_example_mixture_d2a_dt2, {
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
    let mut work = [0.0; 2 * eos::MIX_WORK];
    let d2 = eos::mixing::mixture_d2a_dt2(&mix, &[0.4, 0.6], 300.0, &mut work)?;
    println!("d2a/dT2 = {d2} Pa m^6/(mol^2 K^2)");
});

readme_example!("### `reduced`", readme_example_reduced, {
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    println!("A = {}, B = {}", r.a, r.b);
});

readme_example!("### `log_term`", readme_example_log_term, {
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    println!("L = {}", r.log_term(eos::Family::Pr, z));
});

readme_example!("### `ln_z_minus_b`", readme_example_ln_z_minus_b, {
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    println!("ln(Z - B) = {}", r.ln_z_minus_b(z));
});

readme_example!("### `z_roots`", readme_example_z_roots, {
    use ricemath_cubic_eos as eos;
    let roots = eos::z_roots(eos::Family::Pr, 0.3_f64, 0.03)?;
    println!("{} roots: {:?}", roots.count, &roots.z[..roots.count]);
});

readme_example!("### `z_phase`", readme_example_z_phase, {
    use ricemath_cubic_eos as eos;
    let z = eos::z_phase(eos::Family::Pr, 0.3_f64, 0.03, eos::Phase::Vapor)?;
    println!("Z = {z}");
});

readme_example!("### `pressure`", readme_example_pressure, {
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let p = eos::pressure(&mix, &[1.0], 300.0, 4.0e-4, &mut work)?;
    println!("P = {p} Pa");
});

readme_example!(
    "### `translated_volume`",
    readme_example_translated_volume,
    {
        use ricemath_cubic_eos as eos;
        let v = eos::translated_volume(&[0.4_f64, 0.6], &[1.0e-6, 2.0e-6], 1.0e-4)?;
        println!("v = {v} m^3/mol");
    }
);

readme_example!("### `ln_phi_shift`", readme_example_ln_phi_shift, {
    use ricemath_cubic_eos as eos;
    let d = eos::ln_phi_shift(1.0e-6_f64, 300.0, 5e6)?;
    println!("shift = {d}");
});

readme_example!("### `ln_phi`", readme_example_ln_phi, {
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    let mut out = [0.0];
    eos::ln_phi(&mix, &[1.0], 300.0, 5e6, z, &mut work, &mut out).unwrap();
    println!("ln(phi) = {}", out[0]);
});

readme_example!(
    "### `residual_enthalpy`",
    readme_example_residual_enthalpy,
    {
        use ricemath_cubic_eos as eos;
        let comps = [eos::Component {
            tc: 190.564_f64,
            pc: 4.5992e6,
            omega: 0.011_42,
        }];
        let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
        let mut work = [0.0; eos::MIX_WORK];
        let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
        let r = params.reduced(300.0, 5e6);
        let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
        let h = eos::residual_enthalpy(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
        println!("h_res = {h} J/mol");
    }
);

readme_example!("### `residual_entropy`", readme_example_residual_entropy, {
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    let s = eos::residual_entropy(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
    println!("s_res = {s} J/(mol K)");
});

readme_example!("### `residual_gibbs`", readme_example_residual_gibbs, {
    use ricemath_cubic_eos as eos;
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    let g = eos::residual_gibbs(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
    println!("g_res = {g} J/mol");
});

readme_example!("### `rachford_rice`", readme_example_rachford_rice, {
    use ricemath_cubic_eos as eos;
    let v = eos::rachford_rice(&[0.5_f64, 0.5], &[2.0, 0.5])?;
    println!("V = {v}");
});

readme_example!(
    "### `phase_compositions`",
    readme_example_phase_compositions,
    {
        use ricemath_cubic_eos as eos;
        let (z, k) = ([0.5_f64, 0.5], [2.0, 0.5]);
        let v = eos::rachford_rice(&z, &k)?;
        let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
        eos::phase_compositions(&z, &k, v, &mut x, &mut y)?;
        println!("x = {x:?}");
        println!("y = {y:?}");
    }
);

readme_example!("### `wilson_k`", readme_example_wilson_k, {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let k = eos::wilson_k(&comp, 150.0, 1e5)?;
    println!("K = {k}");
});

readme_example!("### `wilson_ln_k`", readme_example_wilson_ln_k, {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let k = eos::wilson_ln_k(&comp, 150.0, 1e5)?;
    println!("ln K = {k}");
});

readme_example!("### `m_factor_batch`", readme_example_m_factor_batch, {
    use ricemath_cubic_eos as eos;
    let mut out = [Ok(0.0_f64); 2];
    eos::batch::m_factor_batch(eos::Family::Pr, &[0.0, 0.1], &mut out).unwrap();
    println!("first = {:?}", out[0]);
});

readme_example!("### `alpha_batch`", readme_example_alpha_batch, {
    use ricemath_cubic_eos as eos;
    let mut out = [Ok(0.0_f64); 1];
    eos::batch::alpha_batch(eos::Family::Pr, &[0.2], &[1.0], &mut out).unwrap();
    println!("alpha = {:?}", out[0]);
});

readme_example!(
    "### `ln_phi_shift_batch`",
    readme_example_ln_phi_shift_batch,
    {
        use ricemath_cubic_eos as eos;
        let mut out = [Ok(0.0_f64); 1];
        eos::batch::ln_phi_shift_batch(&[3e-5], &[300.0], &[1e5], &mut out).unwrap();
        println!("negative = {}", out[0].is_ok_and(|v| v < 0.0));
    }
);

#[cfg(feature = "simd")]
readme_example!(
    "### `force_scalar_kernel`",
    readme_example_force_scalar_kernel,
    {
        use ricemath_cubic_eos as eos;
        eos::batch::force_scalar_kernel(true);
        println!("kernel = {}", eos::batch::batch_kernel());
    }
);

readme_example!("### `wilson_pressure`", readme_example_wilson_pressure, {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let p = eos::wilson_pressure(&comp, 150.0)?;
    println!("P = {p} Pa");
});

readme_example!(
    "### `wilson_bubble_pressure`",
    readme_example_wilson_bubble_pressure,
    {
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
        let p = eos::wilson::wilson_bubble_pressure(&comps, &[0.4, 0.6], 300.0)?;
        println!("P = {p} Pa");
    }
);

readme_example!(
    "### `wilson_bubble_temperature`",
    readme_example_wilson_bubble_temperature,
    {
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
        let t = eos::wilson::wilson_bubble_temperature(&comps, &[0.4, 0.6], 2e6)?;
        println!("T = {t} K");
    }
);

readme_example!(
    "### `wilson_dew_pressure`",
    readme_example_wilson_dew_pressure,
    {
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
        let p = eos::wilson::wilson_dew_pressure(&comps, &[0.4, 0.6], 300.0)?;
        println!("P = {p} Pa");
    }
);

readme_example!(
    "### `wilson_dew_temperature`",
    readme_example_wilson_dew_temperature,
    {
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
        let t = eos::wilson::wilson_dew_temperature(&comps, &[0.4, 0.6], 2e6)?;
        println!("T = {t} K");
    }
);

readme_example!(
    "### `wilson_vapor_fraction`",
    readme_example_wilson_vapor_fraction,
    {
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
        let mut k = [0.0; 2];
        let v = eos::wilson::wilson_vapor_fraction(&comps, &[0.5, 0.5], 300.0, 2e6, &mut k)?;
        println!("V = {v}");
        println!("K = {k:?}");
    }
);

readme_example!("### `wilson_flash`", readme_example_wilson_flash, {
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
    let (mut k, mut x, mut y) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    let v = eos::wilson::wilson_flash(&comps, &[0.5, 0.5], 300.0, 2e6, &mut k, &mut x, &mut y)?;
    println!("V = {v}");
    println!("x = {x:?}");
    println!("y = {y:?}");
});

readme_example!("### `pt_flash`", readme_example_pt_flash, {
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
    let mut work = [0.0; 2 * eos::FLASH_WORK];
    let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
    let f = eos::pt_flash(&mix, &[0.5, 0.5], 300.0, 2e6, &mut work, &mut x, &mut y)?;
    println!("{:?}, V = {}, iterations = {}", f.phase, f.v, f.iterations);
    println!("x = {x:?}");
    println!("y = {y:?}");
});

readme_example!(
    "### `tangent_plane_distance`",
    readme_example_tangent_plane_distance,
    {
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
        let mut work = [0.0; 2 * eos::FLASH_WORK];
        let d = eos::fugacity::tangent_plane_distance(
            &mix,
            &[0.5, 0.5],
            &[0.9, 0.1],
            300.0,
            2e6,
            &mut work,
        )?;
        println!("distance = {d}");
    }
);

readme_example!("### `stability_test`", readme_example_stability_test, {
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
    let mut work = [0.0; 2 * eos::FLASH_WORK];
    let mut w = [0.0; 2];
    let d = eos::fugacity::stability_test(&mix, &[0.5, 0.5], 300.0, 2e6, &mut work, &mut w)?;
    println!("distance = {d}");
    println!("trial = {w:?}");
});

readme_example!(
    "### `saturation_pressure`",
    readme_example_saturation_pressure,
    {
        use ricemath_cubic_eos as eos;
        let comp = eos::Component {
            tc: 190.564_f64,
            pc: 4.5992e6,
            omega: 0.011_42,
        };
        let p = eos::fugacity::saturation_pressure(eos::Family::Pr, &comp, 150.0)?;
        println!("P = {p} Pa");
    }
);

readme_example!("### `saturation_z`", readme_example_saturation_z, {
    use ricemath_cubic_eos as eos;
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let z = eos::fugacity::saturation_z(eos::Family::Pr, &comp, 150.0)?;
    println!("Z = {z:?}");
});

readme_example!(
    "### `saturation_temperature`",
    readme_example_saturation_temperature,
    {
        use ricemath_cubic_eos as eos;
        let comp = eos::Component {
            tc: 190.564_f64,
            pc: 4.5992e6,
            omega: 0.011_42,
        };
        let t = eos::fugacity::saturation_temperature(eos::Family::Pr, &comp, 1e6)?;
        println!("T = {t} K");
    }
);

readme_example!("### `bubble_pressure`", readme_example_bubble_pressure, {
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
    let mut work = [0.0; 2 * eos::FLASH_WORK];
    let mut y = [0.0; 2];
    let p = eos::fugacity::bubble_pressure(&mix, &[0.4, 0.6], 300.0, &mut work, &mut y)?;
    println!("P = {p} Pa");
    println!("y = {y:?}");
});

readme_example!("### `dew_pressure`", readme_example_dew_pressure, {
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
    let mut work = [0.0; 2 * eos::FLASH_WORK];
    let mut x = [0.0; 2];
    let p = eos::fugacity::dew_pressure(&mix, &[0.4, 0.6], 300.0, &mut work, &mut x)?;
    println!("P = {p} Pa");
    println!("x = {x:?}");
});

readme_example!("### `from_f64`", readme_example_from_f64, {
    use ricemath_cubic_eos::Float;
    let v = <f32 as Float>::from_f64(0.1);
    println!("f32 value = {v}");
});

readme_example!("### `to_f64`", readme_example_to_f64, {
    use ricemath_cubic_eos::Float;
    let v = Float::to_f64(0.1_f32);
    println!("f64 value = {v}");
});

readme_example!("### `abs`", readme_example_abs, {
    use ricemath_cubic_eos::Float;
    let v = Float::abs(-2.5_f64);
    println!("abs = {v}");
});

readme_example!("### `sqrt`", readme_example_sqrt, {
    use ricemath_cubic_eos::Float;
    let v = Float::sqrt(2.0_f64);
    println!("sqrt = {v}");
});

readme_example!("### `cbrt`", readme_example_cbrt, {
    use ricemath_cubic_eos::Float;
    let v = Float::cbrt(27.0_f64);
    println!("cbrt = {v}");
});

readme_example!("### `exp`", readme_example_exp, {
    use ricemath_cubic_eos::Float;
    let v = Float::exp(1.0_f64);
    println!("exp = {v}");
});

readme_example!("### `ln`", readme_example_ln, {
    use ricemath_cubic_eos::Float;
    let v = Float::ln(10.0_f64);
    println!("ln = {v}");
});

readme_example!("### `ln_1p`", readme_example_ln_1p, {
    use ricemath_cubic_eos::Float;
    let v = Float::ln_1p(1.0e-10_f64);
    println!("ln_1p = {v}");
});

readme_example!("### `cos`", readme_example_cos, {
    use ricemath_cubic_eos::Float;
    let v = Float::cos(1.0_f64);
    println!("cos = {v}");
});

readme_example!("### `acos`", readme_example_acos, {
    use ricemath_cubic_eos::Float;
    let v = Float::acos(0.5_f64);
    println!("acos = {v}");
});

readme_example!("### `mul_add`", readme_example_mul_add, {
    use ricemath_cubic_eos::Float;
    let v = Float::mul_add(2.0_f64, 3.0, 4.0);
    println!("mul_add = {v}");
});

readme_example!("### `is_finite`", readme_example_is_finite, {
    use ricemath_cubic_eos::Float;
    let v = Float::is_finite(f64::NAN);
    println!("is_finite = {v}");
});

#[test]
fn readme_has_one_tested_example_for_each_function_section() {
    // Given README.md, when the example blocks are counted, then each function section has one tested block.
    let readme = include_str!("../README.md");
    let sections = readme.matches("\n### `").count();
    let examples = readme.matches("- **Example:**").count();
    assert_eq!(sections, examples);
    assert_eq!(sections, 62);
}
