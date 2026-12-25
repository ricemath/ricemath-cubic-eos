//! The examples of docs/guide/numbers-with-an-uncertainty.md. The Rust code on the page is the tested code
//! in this file, and its output is the real output. The code of the other languages is the code of the
//! language pages that the gate runs.

use eos::uncertain::{Measured, UncertainError};
use ricemath_cubic_eos as eos;

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const THIS_FILE: &str = include_str!("uncertainty_guide.rs");

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The code blocks of one kind, in page order.
fn blocks(kind: &str) -> Vec<String> {
    let fence = format!("```{kind}\n");
    GUIDE
        .split(&fence)
        .skip(1)
        .map(|part| part.split("\n```").next().unwrap_or_default().to_string())
        .collect()
}

fn plain_example() -> Result<String, UncertainError> {
    // --- plain
    let comp = eos::Component {
        tc: 190.564,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let a = eos::pure_a(eos::Family::Pr, &comp, 300.0)?;
    let shown = format!("a = {a}");
    // --- end
    Ok(shown)
}

fn uncertain_example() -> Result<String, UncertainError> {
    // --- uncertain
    let tc = Measured::new(190.564, 0.05)?;
    let pc = Measured::new(4.5992e6, 5.0e3)?;
    let omega = Measured::new(0.011_42, 0.002)?;
    let t = Measured::new(300.0, 0.5)?;
    let a = eos::eos::pure_a_u(eos::Family::Pr, tc, pc, omega, t)?;
    let shown = format!("a = {} +/- {}", a.value, a.std_dev);
    // --- end
    Ok(shown)
}

fn warning_example() -> Result<String, UncertainError> {
    // --- warning
    let tc = Measured::exact(190.564);
    let pc = Measured::exact(4.5992e6);
    let omega = Measured::new(2.95, 0.1)?;
    let t = Measured::exact(300.0);
    let a = eos::eos::pure_a_u(eos::Family::Pr, tc, pc, omega, t)?;
    let shown = format!("{a}");
    // --- end
    Ok(shown)
}

/// The tested code between a marker and the end marker, with the print line of the page.
fn tested(marker: &str) -> String {
    let start = format!("// --- {marker}\n");
    let body = THIS_FILE.split(&start).nth(1).unwrap_or_default();
    body.split("// --- end")
        .next()
        .unwrap_or_default()
        .to_string()
}

/// The page block must be the tested code, where the page prints with `println!` instead of `format!`.
fn page_code_matches(page: &str, marker: &str) {
    let code = tested(marker);
    let code = code.replace("let shown = format!(", "println!(");
    let code = code.replace("println!(\"a = {a}\");", "println!(\"a = {a}\");");
    assert_eq!(compact(page), compact(&code), "page code differs: {marker}");
}

#[test]
fn rust_code_on_the_page_is_the_tested_code() {
    let rust = blocks("rust");
    assert_eq!(rust.len(), 3);
    page_code_matches(&rust[0], "plain");
    page_code_matches(&rust[1], "uncertain");
    page_code_matches(&rust[2], "warning");
}

#[test]
fn rust_output_on_the_page_is_the_real_output() -> Result<(), UncertainError> {
    let text = blocks("text");
    let shown = format!("{}\n{}", plain_example()?, uncertain_example()?);
    assert_eq!(text.first().map(String::as_str), Some(shown.as_str()));
    let warning = warning_example()?;
    assert!(text.iter().any(|block| *block == warning));
    Ok(())
}

#[test]
fn plain_value_and_uncertain_value_have_the_same_bits() -> Result<(), UncertainError> {
    let comp = eos::Component {
        tc: 190.564,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    let plain: f64 = eos::pure_a(eos::Family::Pr, &comp, 300.0)?;
    let exact = |x: f64| Measured::exact(x);
    let same = eos::eos::pure_a_u(
        eos::Family::Pr,
        exact(190.564),
        exact(4.5992e6),
        exact(0.011_42),
        exact(300.0),
    )?;
    assert_eq!(same.value.to_bits(), plain.to_bits());
    assert_eq!(same.std_dev, 0.0);
    assert!(same.warning.is_none());
    Ok(())
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let err = Measured::new(300.0, bad);
        assert!(err.is_err());
        assert!(
            err.err()
                .map(|e| e.to_string().contains("std_dev"))
                .unwrap_or(false)
        );
    }
}

#[test]
fn warning_names_the_input() -> Result<(), UncertainError> {
    assert!(warning_example()?.contains("near_limit: omega"));
    Ok(())
}

/// Each line of the other languages is on the page of that language, which the gate runs.
fn lines_are_in(kind: &str, index: usize, page: &str) {
    let block = &blocks(kind)[index];
    let compact_page = compact(page);
    for line in block
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("//"))
    {
        assert!(
            compact_page.contains(&compact(line)),
            "not on the language page: {line}"
        );
    }
}

#[test]
fn code_of_other_languages_is_on_their_pages() {
    lines_are_in("js", 0, include_str!("../docs/wasm.md"));
    lines_are_in("go", 0, include_str!("../docs/go.md"));
    lines_are_in("go", 1, include_str!("../docs/go.md"));
    lines_are_in("java", 0, include_str!("../java/README.md"));
    let text = blocks("text");
    let wasm = compact(include_str!("../docs/wasm.md"));
    for line in text[1].lines() {
        assert!(
            wasm.contains(&compact(line)),
            "output not on the wasm page: {line}"
        );
    }
    let java = compact(include_str!("../java/README.md"));
    for line in text[2].lines() {
        assert!(
            java.contains(&compact(line)),
            "output not on the java page: {line}"
        );
    }
}

#[test]
fn page_has_the_plain_section_second_and_is_linked() {
    let headings: Vec<&str> = GUIDE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        headings.first().copied(),
        Some("## Without uncertainty nothing changes")
    );
    assert!(include_str!("../docs/guide/index.md").contains("numbers-with-an-uncertainty.md"));
    assert!(include_str!("../docs/pages/functions.md").contains("numbers-with-an-uncertainty.md"));
    assert!(include_str!("../docs/pages/functions.md").contains("takes plain numbers only"));
    assert!(include_str!("../README.md").contains("numbers-with-an-uncertainty.md"));
}
