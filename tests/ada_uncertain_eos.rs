//! Ada measured forms of `M_Factor`, `Alpha` and `Pure_A`: builds the example program and compares
//! each printed case with the Rust core (value, standard deviation, gradient, note, unavailable).

use ricemath_cubic_eos::Family;
use ricemath_cubic_eos::eos::{
    alpha_propagate, m_factor_propagate, pure_a_propagate, pure_b_propagate, pure_da_dt_propagate,
};
use ricemath_cubic_eos::uncertain::{Propagated, UncertainError};
use std::path::Path;
use std::process::Command;

fn have(tool: &str) -> bool {
    Command::new(tool).arg("--version").output().is_ok()
}

fn run_example() -> Option<String> {
    if !have("gprbuild") {
        return None;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let build = root.join("target").join("ada_uncertain_eos_test");
    let status = Command::new("gprbuild")
        .args(["-p", "-q", "-P", "ada/examples/uncertain_examples.gpr"])
        .env("ADA_BUILD_ROOT", &build)
        .current_dir(root)
        .status()
        .expect("run gprbuild");
    assert!(status.success(), "gprbuild failed");
    let out = Command::new(build.join("bin").join("uncertain_eos_main"))
        .output()
        .expect("run example");
    assert!(out.status.success());
    Some(String::from_utf8(out.stdout).expect("utf8"))
}

fn expect<const N: usize>(text: &str, key: &str, rust: Result<Propagated<f64, N>, UncertainError>) {
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("{key} ")))
        .unwrap_or_else(|| panic!("no {key} line"));
    let f: Vec<&str> = line.split_whitespace().collect();
    match rust {
        Err(UncertainError::Unavailable(_)) => assert_eq!(f[1], "unavailable", "{key}"),
        Err(UncertainError::BadStdDev { .. } | UncertainError::Plain(_)) => {
            assert_eq!(f[1], "invalid_input:", "{key}");
        }
        Err(e) => panic!("{key}: unexpected {e:?}"),
        Ok(p) => {
            assert_eq!(f[1], "ok", "{key}");
            let num = |i: usize| f[i].parse::<f64>().expect("number");
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-12 * b.abs().max(1e-300) + 1e-300;
            assert!(close(num(2), p.output.value), "{key} value");
            assert!(close(num(3), p.output.std_dev), "{key} std_dev");
            for (i, g) in p.gradient.iter().enumerate() {
                assert!(close(num(4 + i), *g), "{key} gradient {i}");
            }
            let note = f[4 + N];
            match p.output.warning {
                None => assert_eq!(note, "normal", "{key} note"),
                Some(w) => assert_eq!(note, format!("near_limit:{}", w.input), "{key} note"),
            }
        }
    }
}

fn pure_cases(text: &str, c4: &[[f64; 4]; 4]) {
    let (srk, pr78) = (Family::Srk, Family::Pr78);
    let (px, pu) = (
        [190.564, 4.5992e6, 0.01142, 133.0],
        [0.5, 1.0e4, 0.002, 1.0],
    );
    expect(
        text,
        "pure_da_dt_srk",
        pure_da_dt_propagate(srk, px, pu, None),
    );
    expect(
        text,
        "pure_da_dt_corr",
        pure_da_dt_propagate(srk, px, pu, Some(c4)),
    );
    let sx = [190.564, 4.5992e6, 0.491, 133.0];
    let su = [0.5, 1.0e4, 0.01, 1.0];
    expect(
        text,
        "pure_da_dt_seam",
        pure_da_dt_propagate(pr78, sx, su, None),
    );
    let ex = [190.564, 4.5992e6, 2.9, 133.0];
    let eu = [0.5, 1.0e4, 0.1, 1.0];
    expect(
        text,
        "pure_da_dt_edge",
        pure_da_dt_propagate(srk, ex, eu, None),
    );
    let (bx, bu) = ([190.564, 4.5992e6, 0.01142], [0.5, 1.0e4, 0.002]);
    expect(text, "pure_b_srk", pure_b_propagate(srk, bx, bu, None));
    let mut c3 = [[0.0; 3]; 3];
    for (i, row) in c3.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c3[0][1] = 0.3;
    c3[1][0] = 0.3;
    expect(
        text,
        "pure_b_corr",
        pure_b_propagate(srk, bx, bu, Some(&c3)),
    );
    expect(
        text,
        "pure_b_edge",
        pure_b_propagate(srk, [190.564, 4.5992e6, 2.9], [0.5, 1.0e4, 0.1], None),
    );
}

#[test]
fn given_measured_inputs_when_ada_runs_then_each_case_matches_the_rust_core() {
    let Some(text) = run_example() else { return };
    let (srk, pr, pr78) = (Family::Srk, Family::Pr, Family::Pr78);
    expect(&text, "m_srk", m_factor_propagate(srk, [0.2], [0.01], None));
    expect(
        &text,
        "m_pr78_seam",
        m_factor_propagate(pr78, [0.491], [1.0e-9], None),
    );
    expect(
        &text,
        "m_pr78_wide",
        m_factor_propagate(pr78, [0.491], [0.01], None),
    );
    expect(&text, "m_edge", m_factor_propagate(srk, [2.9], [0.1], None));
    expect(
        &text,
        "bad_dev",
        m_factor_propagate(srk, [0.2], [-1.0], None),
    );
    expect(
        &text,
        "bad_plain",
        m_factor_propagate(srk, [7.0], [0.1], None),
    );
    let (x, u) = ([0.2, 0.8], [0.01, 0.01]);
    expect(&text, "alpha_pr", alpha_propagate(pr, x, u, None));
    let c2 = [[1.0, 0.5], [0.5, 1.0]];
    expect(&text, "alpha_corr", alpha_propagate(pr, x, u, Some(&c2)));
    expect(
        &text,
        "alpha_edge",
        alpha_propagate(pr, [0.2, 1.0], [0.01, 0.6], None),
    );
    let (px, pu) = (
        [190.564, 4.5992e6, 0.01142, 133.0],
        [0.5, 1.0e4, 0.002, 1.0],
    );
    expect(&text, "pure_a_srk", pure_a_propagate(srk, px, pu, None));
    let mut c4 = [[0.0; 4]; 4];
    for (i, row) in c4.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c4[0][1] = 0.3;
    c4[1][0] = 0.3;
    expect(
        &text,
        "pure_a_corr",
        pure_a_propagate(srk, px, pu, Some(&c4)),
    );
    pure_cases(&text, &c4);
    assert!(
        text.contains("same_value TRUE"),
        "value bits differ from the plain call"
    );
}
