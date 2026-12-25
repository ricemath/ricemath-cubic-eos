//! Ada measured forms of `Alpha_Derivs` and `Pure_A_Derivs`: builds the example program and compares
//! each printed case with the Rust core (value, standard deviation, gradient, note, unavailable).

use ricemath_cubic_eos::Family;
use ricemath_cubic_eos::alpha::{
    AlphaDerivsPropagated, AlphaForm, alpha_derivs_propagate, pure_a_derivs_propagate,
};
use ricemath_cubic_eos::uncertain::UncertainError;
use std::path::Path;
use std::process::Command;

mod tool_present;

fn run_example() -> Option<String> {
    if !tool_present::tool_present("gprbuild", "--version") {
        return None;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let build = root.join("target").join("ada_uncertain_alpha_test");
    let status = Command::new("gprbuild")
        .args(["-p", "-q", "-P", "ada/examples/uncertain_examples.gpr"])
        .env("ADA_BUILD_ROOT", &build)
        .current_dir(root)
        .status()
        .expect("run gprbuild");
    assert!(status.success(), "gprbuild failed");
    let out = Command::new(build.join("bin").join("uncertain_alpha_main"))
        .output()
        .expect("run example");
    assert!(out.status.success());
    Some(String::from_utf8(out.stdout).expect("utf8"))
}

fn expect<const N: usize>(
    text: &str,
    key: &str,
    rust: &Result<AlphaDerivsPropagated<f64, N>, UncertainError>,
) {
    for (suffix, pick) in [("v", 0), ("d1", 1), ("d2", 2)] {
        let key = format!("{key}_{suffix}");
        let line = text
            .lines()
            .find(|l| l.starts_with(&format!("{key} ")))
            .unwrap_or_else(|| panic!("no {key} line"));
        let f: Vec<&str> = line.split_whitespace().collect();
        let field = match rust {
            Err(UncertainError::BadStdDev { .. } | UncertainError::Plain(_)) => {
                assert_eq!(f[1], "invalid_input:", "{key}");
                continue;
            }
            Err(e) => panic!("{key}: unexpected {e:?}"),
            Ok(p) => [&p.value, &p.d1, &p.d2][pick],
        };
        match field {
            Err(_) => assert_eq!(f[1], "unavailable", "{key}"),
            Ok(p) => {
                assert_eq!(f[1], "ok", "{key}");
                let num = |i: usize| f[i].parse::<f64>().expect("number");
                let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1e-300) + 1e-300;
                assert!(close(num(2), p.output.value), "{key} value");
                assert!(
                    close(num(3), p.output.std_dev),
                    "{key} std_dev {} {}",
                    num(3),
                    p.output.std_dev
                );
                for (i, g) in p.gradient.iter().enumerate() {
                    assert!(
                        close(num(4 + i), *g),
                        "{key} gradient {i}: {} {g}",
                        num(4 + i)
                    );
                }
                match p.output.warning {
                    None => assert_eq!(f[4 + N], "normal", "{key} note"),
                    Some(w) => {
                        assert_eq!(f[4 + N], format!("near_limit:{}", w.input), "{key} note");
                    }
                }
            }
        }
    }
}

#[test]
fn given_measured_inputs_when_ada_runs_then_each_case_matches_the_rust_core() {
    let Some(text) = run_example() else { return };
    let rk = AlphaForm::Rk1949;
    let twu = AlphaForm::Twu {
        l: 0.9,
        m: 0.85,
        n: 2.0,
    };
    let mc = AlphaForm::MathiasCopeman {
        c1: 0.8,
        c2: -0.2,
        c3: 0.5,
    };
    let c2 = [[1.0, 0.5], [0.5, 1.0]];
    let a = |f, x, u, c| alpha_derivs_propagate(f, x, u, c);
    expect(&text, "rk", &a(rk, [190.0, 150.0], [0.5, 1.0], None));
    expect(
        &text,
        "rk_corr",
        &a(rk, [190.0, 150.0], [0.5, 1.0], Some(&c2)),
    );
    expect(&text, "twu", &a(twu, [190.0, 150.0], [0.5, 1.0], None));
    expect(&text, "mc", &a(mc, [190.0, 150.0], [0.5, 1.0], None));
    expect(&text, "mc_seam", &a(mc, [190.0, 190.0], [0.0, 0.001], None));
    expect(
        &text,
        "mc_seam_wide",
        &a(mc, [190.0, 190.0], [0.5, 1.0], None),
    );
    expect(&text, "rk_edge", &a(rk, [190.0, 1.0], [0.5, 0.6], None));
    expect(
        &text,
        "rk_bad_dev",
        &a(rk, [190.0, 150.0], [-0.5, 1.0], None),
    );
    let (px, pu) = (
        [190.564, 4.5992e6, 0.01142, 133.0],
        [0.5, 1.0e4, 0.002, 1.0],
    );
    let mut c4 = [[0.0; 4]; 4];
    for (i, row) in c4.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c4[0][1] = 0.3;
    c4[1][0] = 0.3;
    expect(
        &text,
        "pure_rk",
        &pure_a_derivs_propagate(Family::Srk, rk, px, pu, None),
    );
    expect(
        &text,
        "pure_twu_corr",
        &pure_a_derivs_propagate(Family::Pr, twu, px, pu, Some(&c4)),
    );
    expect(
        &text,
        "pure_mc_seam",
        &pure_a_derivs_propagate(
            Family::Srk,
            mc,
            [190.0, 4.5992e6, 0.0114, 190.0],
            [0.0, 1.0e4, 0.0, 0.001],
            None,
        ),
    );
}
