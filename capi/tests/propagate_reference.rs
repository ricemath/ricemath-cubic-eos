//! Given `tests/data/uncertain_reference.tsv`, the C propagation exports of the other functions
//! reproduce the reference values, gradients and deviations, for independent and linked inputs.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_cubic_eos_capi::propagate as p;

const SENT: f64 = 123.456;

/// The staged output arrays of a call: values, deviations, gradients and notes.
struct Outs {
    v: [f64; 3],
    s: [f64; 3],
    g: [f64; 15],
    n: [i32; 3],
}

impl Outs {
    fn sentinel() -> Self {
        Self {
            v: [SENT; 3],
            s: [SENT; 3],
            g: [SENT; 15],
            n: [7; 3],
        }
    }
}

/// One reference row: the function and its exact arguments.
struct Case<'a> {
    name: &'a str,
    fam: i32,
    form: (i32, f64, f64, f64),
    ph: i32,
}

fn slot_of(function: &str, output: &str, phase: &str) -> usize {
    match (function, output) {
        ("z_roots", _) => phase.parse().unwrap(),
        ("alpha_derivs" | "pure_a_derivs", "d1")
        | ("ln_phi_alpha", "z")
        | ("saturation_z", "z_v") => 1,
        ("alpha_derivs" | "pure_a_derivs", "d2") => 2,
        _ => 0,
    }
}

fn call_export(c: &Case<'_>, x: &[f64], u: &[f64], cp: *const f64, o: &mut Outs) -> i32 {
    let (fam, (fm, f1, f2, f3), ph) = (c.fam, c.form, c.ph);
    let (xp, up) = (x.as_ptr(), u.as_ptr());
    let (vp, sp, gp, np) = (
        o.v.as_mut_ptr(),
        o.s.as_mut_ptr(),
        o.g.as_mut_ptr(),
        o.n.as_mut_ptr(),
    );
    macro_rules! call {
        ($f:path $(, $e:expr)*) => {
            // SAFETY: the arrays are valid for the inputs and outputs of the function.
            unsafe { $f($($e,)* xp, up, cp, vp, sp, gp, np, null_mut()) }
        };
    }
    match c.name {
        "pure_b" => call!(p::rm_cubiceos_pure_b_propagate, fam),
        "wilson_k" => call!(p::rm_cubiceos_wilson_k_propagate),
        "wilson_ln_k" => call!(p::rm_cubiceos_wilson_ln_k_propagate),
        "wilson_pressure" => call!(p::rm_cubiceos_wilson_pressure_propagate),
        "ln_phi_shift" => call!(p::rm_cubiceos_ln_phi_shift_propagate),
        "z_roots" => call!(p::rm_cubiceos_z_roots_propagate, fam),
        "z_phase" => call!(p::rm_cubiceos_z_phase_propagate, fam, ph),
        "alpha_derivs" => call!(p::rm_cubiceos_alpha_derivs_propagate, fm, f1, f2, f3),
        "pure_a_derivs" => call!(p::rm_cubiceos_pure_a_derivs_propagate, fam, fm, f1, f2, f3),
        "pressure_alpha" => call!(p::rm_cubiceos_pressure_alpha_propagate, fam, fm, f1, f2, f3),
        "z_alpha" => call!(p::rm_cubiceos_z_alpha_propagate, fam, fm, f1, f2, f3, ph),
        "ln_phi_alpha" => call!(
            p::rm_cubiceos_ln_phi_alpha_propagate,
            fam,
            fm,
            f1,
            f2,
            f3,
            ph
        ),
        "saturation_pressure" => call!(p::rm_cubiceos_saturation_pressure_propagate, fam),
        "saturation_z" => call!(p::rm_cubiceos_saturation_z_propagate, fam),
        "saturation_temperature" => call!(p::rm_cubiceos_saturation_temperature_propagate, fam),
        other => panic!("unknown function {other}"),
    }
}

fn parse_form(form: &str) -> (i32, f64, f64, f64) {
    match form.split_once(':') {
        None => (0, 0.0, 0.0, 0.0),
        Some((k, v)) => {
            let v: Vec<f64> = v.split(',').map(|s| s.parse().unwrap()).collect();
            (if k == "twu" { 1 } else { 2 }, v[0], v[1], v[2])
        }
    }
}

fn corr_matrix(n: usize, linked: bool) -> Vec<f64> {
    let mut cm = vec![0.0_f64; n * n];
    for (i, d) in cm.iter_mut().enumerate() {
        *d = if i / n == i % n {
            1.0
        } else if linked {
            0.2
        } else {
            0.0
        };
    }
    cm
}

/// The reference row: inputs, value and gradient.
struct Row {
    x: Vec<f64>,
    value: f64,
    grad: Vec<f64>,
}

fn check_row(line: &str, case: &Case<'_>, row: &Row, k: usize, linked: bool) {
    let n = row.x.len();
    let u: Vec<f64> = row.x.iter().map(|v| 1e-3 * v.abs()).collect();
    let cm = corr_matrix(n, linked);
    let cp = if linked { cm.as_ptr() } else { null() };
    let mut o = Outs::sentinel();
    assert_eq!(call_export(case, &row.x, &u, cp, &mut o), 0, "{line}");
    assert!(
        (o.v[k] - row.value).abs() <= 1e-8 * row.value.abs(),
        "value {line}: {}",
        o.v[k]
    );
    let gmax = row.grad.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
    for (i, gi) in row.grad.iter().enumerate() {
        let g = o.g[k * n + i];
        assert!(
            (g - gi).abs() <= 1e-6 * gi.abs() + 1e-9 * gmax,
            "grad {i} {line}: {g}"
        );
    }
    let mut var = 0.0;
    for i in 0..n {
        for j in 0..n {
            var += row.grad[i] * row.grad[j] * u[i] * u[j] * cm[i * n + j];
        }
    }
    let sd = var.sqrt();
    assert!(
        (o.s[k] - sd).abs() <= 1e-5 * sd,
        "std {line}: {} vs {sd}",
        o.s[k]
    );
}

#[test]
fn replay_reference_file_for_the_fifteen_functions() {
    let root = env!("CARGO_MANIFEST_DIR");
    let text =
        std::fs::read_to_string(format!("{root}/../tests/data/uncertain_reference.tsv")).unwrap();
    let mut lines = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        lines += 1;
        let f: Vec<&str> = line.split('\t').collect();
        let case = Case {
            name: f[0],
            fam: f[1].parse().unwrap(),
            form: parse_form(f[2]),
            ph: f[3].parse().unwrap_or(0),
        };
        let row = Row {
            x: f[4].split(',').map(|v| v.parse().unwrap()).collect(),
            value: f[6].parse().unwrap(),
            grad: f[7].split(',').map(|v| v.parse().unwrap()).collect(),
        };
        assert_eq!(row.grad.len(), row.x.len(), "{line}");
        let k = slot_of(case.name, f[5], f[3]);
        check_row(line, &case, &row, k, false);
        check_row(line, &case, &row, k, true);
    }
    assert_eq!(lines, 384);
}

#[test]
fn unavailable_slots_are_nan_and_all_exact_inputs_give_zero() {
    // z_roots with one real root: slots 1 and 2 are NaN with note kind 2.
    let (x, u) = ([0.0_f64, 0.125], [0.0_f64, 0.0]);
    let case = Case {
        name: "z_roots",
        fam: 0,
        form: (0, 0.0, 0.0, 0.0),
        ph: 0,
    };
    let mut o = Outs::sentinel();
    assert_eq!(call_export(&case, &x, &u, null(), &mut o), 0);
    assert_eq!((o.v[0], o.s[0], o.n[0]), (1.125, 0.0, 0));
    for k in 1..3 {
        assert!(o.v[k].is_nan() && o.s[k].is_nan());
        assert_eq!(o.n[k], p::RM_CUBICEOS_NOTE_UNAVAILABLE);
    }
}

#[test]
fn bad_inputs_keep_sentinels_for_a_multi_output_call() {
    let x = [0.0_f64, 0.125];
    let case = Case {
        name: "z_roots",
        fam: 0,
        form: (0, 0.0, 0.0, 0.0),
        ph: 0,
    };
    for u in [[-1.0_f64, 0.0], [f64::INFINITY, 0.0], [f64::NAN, 0.0]] {
        let mut o = Outs::sentinel();
        let code = call_export(&case, &x, &u, null(), &mut o);
        assert_eq!(code & 255, p::RM_CUBICEOS_BAD_STD_DEV);
        let s = Outs::sentinel();
        assert_eq!((o.v, o.s, o.g, o.n), (s.v, s.s, s.g, s.n));
    }
}
