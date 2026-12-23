//! Given tests/data/uncertain_reference.tsv, the C propagation exports of the other functions
//! reproduce the reference values, gradients and deviations, for independent and linked inputs.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_cubic_eos_capi::propagate as p;

const SENT: f64 = 123.456;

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

#[test]
fn replay_reference_file_for_the_fifteen_functions() {
    let root = env!("CARGO_MANIFEST_DIR");
    let text =
        std::fs::read_to_string(format!("{root}/../tests/data/uncertain_reference.tsv")).unwrap();
    let mut rows = 0;
    let mut lines = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        lines += 1;
        let f: Vec<&str> = line.split('\t').collect();
        let (name, fam, form, phase) = (f[0], f[1].parse::<i32>().unwrap(), f[2], f[3]);
        let x: Vec<f64> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
        let value: f64 = f[6].parse().unwrap();
        let grad: Vec<f64> = f[7].split(',').map(|v| v.parse().unwrap()).collect();
        let n = x.len();
        assert_eq!(grad.len(), n, "{line}");
        let (fm, f1, f2, f3) = match form.split_once(':') {
            None => (0, 0.0, 0.0, 0.0),
            Some((k, v)) => {
                let v: Vec<f64> = v.split(',').map(|s| s.parse().unwrap()).collect();
                (if k == "twu" { 1 } else { 2 }, v[0], v[1], v[2])
            }
        };
        let ph: i32 = phase.parse().unwrap_or(0);
        let k = slot_of(name, f[5], phase);
        let u: Vec<f64> = x.iter().map(|v| 1e-3 * v.abs()).collect();
        let (xp, up) = (x.as_ptr(), u.as_ptr());
        for linked in [false, true] {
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
            let cp = if linked { cm.as_ptr() } else { null() };
            let (mut vo, mut so, mut go, mut no) = ([SENT; 3], [SENT; 3], [SENT; 15], [7_i32; 3]);
            let (vp, sp, gp, np) = (
                vo.as_mut_ptr(),
                so.as_mut_ptr(),
                go.as_mut_ptr(),
                no.as_mut_ptr(),
            );
            macro_rules! call {
                ($f:path $(, $e:expr)*) => {
                    // SAFETY: the arrays are valid for the inputs and outputs of the function.
                    unsafe { $f($($e,)* xp, up, cp, vp, sp, gp, np, null_mut()) }
                };
            }
            let code = match name {
                "pure_b" => call!(p::rm_cubiceos_pure_b_propagate, fam),
                "wilson_k" => call!(p::rm_cubiceos_wilson_k_propagate),
                "wilson_ln_k" => call!(p::rm_cubiceos_wilson_ln_k_propagate),
                "wilson_pressure" => call!(p::rm_cubiceos_wilson_pressure_propagate),
                "ln_phi_shift" => call!(p::rm_cubiceos_ln_phi_shift_propagate),
                "z_roots" => call!(p::rm_cubiceos_z_roots_propagate, fam),
                "z_phase" => call!(p::rm_cubiceos_z_phase_propagate, fam, ph),
                "alpha_derivs" => call!(p::rm_cubiceos_alpha_derivs_propagate, fm, f1, f2, f3),
                "pure_a_derivs" => {
                    call!(p::rm_cubiceos_pure_a_derivs_propagate, fam, fm, f1, f2, f3)
                }
                "pressure_alpha" => {
                    call!(p::rm_cubiceos_pressure_alpha_propagate, fam, fm, f1, f2, f3)
                }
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
                "saturation_temperature" => {
                    call!(p::rm_cubiceos_saturation_temperature_propagate, fam)
                }
                other => panic!("unknown function {other}"),
            };
            assert_eq!(code, 0, "{line}");
            assert!(
                (vo[k] - value).abs() <= 1e-8 * value.abs(),
                "value {line}: {}",
                vo[k]
            );
            let gmax = grad.iter().fold(0.0_f64, |m, g| m.max(g.abs()));
            for i in 0..n {
                let g = go[k * n + i];
                assert!(
                    (g - grad[i]).abs() <= 1e-6 * grad[i].abs() + 1e-9 * gmax,
                    "grad {i} {line}: {g}"
                );
            }
            let mut var = 0.0;
            for i in 0..n {
                for j in 0..n {
                    var += grad[i] * grad[j] * u[i] * u[j] * cm[i * n + j];
                }
            }
            let sd = var.sqrt();
            assert!(
                (so[k] - sd).abs() <= 1e-5 * sd,
                "std {line}: {} vs {sd}",
                so[k]
            );
            rows += 1;
        }
    }
    assert_eq!(rows, 2 * lines);
    assert_eq!(lines, 384);
}

#[test]
fn unavailable_slots_are_nan_and_all_exact_inputs_give_zero() {
    // z_roots with one real root: slots 1 and 2 are NaN with note kind 2.
    let (x, u) = ([0.0_f64, 0.125], [0.0_f64, 0.0]);
    let (mut vo, mut so, mut go, mut no) = ([SENT; 3], [SENT; 3], [SENT; 6], [7_i32; 3]);
    // SAFETY: all arrays are valid for the sizes of z_roots (2 inputs, 3 outputs).
    let code = unsafe {
        p::rm_cubiceos_z_roots_propagate(
            0,
            x.as_ptr(),
            u.as_ptr(),
            null(),
            vo.as_mut_ptr(),
            so.as_mut_ptr(),
            go.as_mut_ptr(),
            no.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!((vo[0], so[0], no[0]), (1.125, 0.0, 0));
    for k in 1..3 {
        assert!(vo[k].is_nan() && so[k].is_nan());
        assert_eq!(no[k], p::RM_CUBICEOS_NOTE_UNAVAILABLE);
    }
}

#[test]
fn bad_inputs_keep_sentinels_for_a_multi_output_call() {
    let x = [0.0_f64, 0.125];
    for u in [[-1.0_f64, 0.0], [f64::INFINITY, 0.0], [f64::NAN, 0.0]] {
        let (mut vo, mut so, mut go, mut no) = ([SENT; 3], [SENT; 3], [SENT; 6], [7_i32; 3]);
        // SAFETY: all arrays are valid for the sizes of z_roots.
        let code = unsafe {
            p::rm_cubiceos_z_roots_propagate(
                0,
                x.as_ptr(),
                u.as_ptr(),
                null(),
                vo.as_mut_ptr(),
                so.as_mut_ptr(),
                go.as_mut_ptr(),
                no.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(code & 255, p::RM_CUBICEOS_BAD_STD_DEV);
        assert_eq!(
            (vo, so, go, no),
            ([SENT; 3], [SENT; 3], [SENT; 6], [7_i32; 3])
        );
    }
}
