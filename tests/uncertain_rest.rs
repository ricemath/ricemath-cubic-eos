//! Uncertain forms of `pure_b`, the alpha functions, `ln_phi_shift` and the Wilson functions.
//!
//! Reference rows: `tests/data/uncertain_reference.tsv`, made by
//! `tools/oracle/uncertain_reference.py` (mpmath, 50 digits).

use ricemath_cubic_eos::alpha::{
    AlphaForm, alpha_derivs, alpha_derivs_propagate, alpha_derivs_u, ln_phi_alpha,
    ln_phi_alpha_propagate, ln_phi_alpha_u, pressure_alpha, pressure_alpha_propagate,
    pressure_alpha_u, pure_a_derivs, pure_a_derivs_propagate, pure_a_derivs_u, z_alpha,
    z_alpha_propagate, z_alpha_u,
};
use ricemath_cubic_eos::eos::{pure_b_propagate, pure_b_u};
use ricemath_cubic_eos::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_cubic_eos::volume::{ln_phi_shift, ln_phi_shift_propagate, ln_phi_shift_u};
use ricemath_cubic_eos::wilson::{
    wilson_k, wilson_k_propagate, wilson_k_u, wilson_ln_k, wilson_ln_k_propagate, wilson_pressure,
    wilson_pressure_propagate,
};
use ricemath_cubic_eos::{Component, Family, Phase, pure_b};

const TSV: &str = include_str!("data/uncertain_reference.tsv");

struct Row {
    function: String,
    family: Family,
    form: AlphaForm<f64>,
    phase: Phase,
    x: Vec<f64>,
    output: String,
    value: f64,
    grad: Vec<f64>,
}

fn nums(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn rows() -> Vec<Row> {
    TSV.lines()
        .skip(2)
        // z_roots, z_phase and the saturation rows are replayed by tests/uncertain_eos.rs.
        .filter(|l| {
            !l.starts_with("z_roots") && !l.starts_with("z_phase") && !l.starts_with("saturation_")
        })
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let family = match c[1] {
                "0" => Family::VanDerWaals,
                "1" => Family::Srk,
                "2" => Family::Pr,
                _ => Family::Pr78,
            };
            let (kind, par) = c[2].split_once(':').unwrap_or((c[2], ""));
            let p = if par.is_empty() { vec![] } else { nums(par) };
            let form = match kind {
                "twu" => AlphaForm::Twu {
                    l: p[0],
                    m: p[1],
                    n: p[2],
                },
                "mc" => AlphaForm::MathiasCopeman {
                    c1: p[0],
                    c2: p[1],
                    c3: p[2],
                },
                _ => AlphaForm::Rk1949,
            };
            Row {
                function: c[0].to_string(),
                family,
                form,
                phase: if c[3] == "0" {
                    Phase::Liquid
                } else {
                    Phase::Vapor
                },
                x: nums(c[4]),
                output: c[5].to_string(),
                value: c[6].parse().unwrap(),
                grad: nums(c[7]),
            }
        })
        .collect()
}

fn comp(x: &[f64]) -> Component<f64> {
    Component {
        tc: x[0],
        pc: x[1],
        omega: x[2],
    }
}

fn arr<const N: usize>(x: &[f64]) -> [f64; N] {
    core::array::from_fn(|i| x[i])
}

fn near(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * a.abs().max(b.abs()) + 1e-300
}

fn check(r: &Row, value: f64, grad: &[f64]) {
    let what = format!(
        "{} {:?} {:?} {:?} {}",
        r.function, r.family, r.form, r.x, r.output
    );
    assert!(
        near(value, r.value, 1e-9),
        "value {what}: {value} {}",
        r.value
    );
    assert_eq!(grad.len(), r.grad.len(), "{what}");
    for (i, (g, e)) in grad.iter().zip(&r.grad).enumerate() {
        if *e == 0.0 {
            assert_eq!(*g, 0.0, "gradient {i} {what}");
        } else {
            assert!(near(*g, *e, 1e-9), "gradient {i} {what}: {g} {e}");
        }
    }
}

type Prop<const N: usize> = Result<
    ricemath_cubic_eos::uncertain::Propagated<f64, N>,
    ricemath_cubic_eos::uncertain::Unavailable,
>;

fn pick<const N: usize>(name: &str, v: &Prop<N>, d1: &Prop<N>, d2: &Prop<N>) -> (f64, Vec<f64>) {
    let p = match name {
        "value" => v,
        "d1" => d1,
        _ => d2,
    }
    .as_ref()
    .unwrap();
    (p.output.value, p.gradient.to_vec())
}

fn simple(r: &Row) -> (f64, Vec<f64>) {
    let x = &r.x;
    match r.function.as_str() {
        "ln_phi_shift" => {
            let p = ln_phi_shift_propagate(arr::<3>(x), [0.0; 3], None).unwrap();
            assert_eq!(
                p.output.value.to_bits(),
                ln_phi_shift(x[0], x[1], x[2]).unwrap().to_bits()
            );
            (p.output.value, p.gradient.to_vec())
        }
        "wilson_k" => {
            let p = wilson_k_propagate(arr::<5>(x), [0.0; 5], None).unwrap();
            let plain = wilson_k(&comp(x), x[3], x[4]).unwrap();
            assert_eq!(p.output.value.to_bits(), plain.to_bits());
            (p.output.value, p.gradient.to_vec())
        }
        "wilson_ln_k" => {
            let p = wilson_ln_k_propagate(arr::<5>(x), [0.0; 5], None).unwrap();
            let plain = wilson_ln_k(&comp(x), x[3], x[4]).unwrap();
            assert_eq!(p.output.value.to_bits(), plain.to_bits());
            (p.output.value, p.gradient.to_vec())
        }
        "wilson_pressure" => {
            let p = wilson_pressure_propagate(arr::<4>(x), [0.0; 4], None).unwrap();
            let plain = wilson_pressure(&comp(x), x[3]).unwrap();
            assert_eq!(p.output.value.to_bits(), plain.to_bits());
            (p.output.value, p.gradient.to_vec())
        }
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn every_function_matches_the_mpmath_reference() {
    let all = rows();
    assert!(all.len() > 200);
    for r in &all {
        let (fam, form, x) = (r.family, r.form, &r.x);
        let (value, grad) = match r.function.as_str() {
            "pure_b" => {
                let p = pure_b_propagate(fam, arr::<3>(x), [0.0; 3], None).unwrap();
                assert_eq!(
                    p.output.value.to_bits(),
                    pure_b(fam, &comp(x)).unwrap().to_bits()
                );
                (p.output.value, p.gradient.to_vec())
            }
            "alpha_derivs" => {
                let p = alpha_derivs_propagate(form, arr::<2>(x), [0.0; 2], None).unwrap();
                let plain = alpha_derivs(form, x[0], x[1]).unwrap();
                assert_eq!(
                    p.value.unwrap().output.value.to_bits(),
                    plain.value.to_bits()
                );
                assert_eq!(p.d1.unwrap().output.value.to_bits(), plain.d1.to_bits());
                assert_eq!(p.d2.unwrap().output.value.to_bits(), plain.d2.to_bits());
                pick(&r.output, &p.value, &p.d1, &p.d2)
            }
            "pure_a_derivs" => {
                let p = pure_a_derivs_propagate(fam, form, arr::<4>(x), [0.0; 4], None).unwrap();
                let plain = pure_a_derivs(fam, form, &comp(x), x[3]).unwrap();
                assert_eq!(p.d2.unwrap().output.value.to_bits(), plain.d2.to_bits());
                pick(&r.output, &p.value, &p.d1, &p.d2)
            }
            "pressure_alpha" => {
                let p = pressure_alpha_propagate(fam, form, arr::<5>(x), [0.0; 5], None).unwrap();
                let plain = pressure_alpha(fam, form, &comp(x), x[3], x[4]).unwrap();
                assert_eq!(p.output.value.to_bits(), plain.to_bits());
                (p.output.value, p.gradient.to_vec())
            }
            "z_alpha" => {
                let p = z_alpha_propagate(fam, form, arr::<5>(x), [0.0; 5], r.phase, None).unwrap();
                let plain = z_alpha(fam, form, &comp(x), x[3], x[4], r.phase).unwrap();
                assert_eq!(p.output.value.to_bits(), plain.to_bits());
                (p.output.value, p.gradient.to_vec())
            }
            "ln_phi_alpha" => {
                let p = ln_phi_alpha_propagate(fam, form, arr::<5>(x), [0.0; 5], r.phase, None)
                    .unwrap();
                let plain = ln_phi_alpha(fam, form, &comp(x), x[3], x[4], r.phase).unwrap();
                assert_eq!(p.ln_phi.unwrap().output.value.to_bits(), plain.0.to_bits());
                assert_eq!(p.z.unwrap().output.value.to_bits(), plain.1.to_bits());
                let q = if r.output == "z" { p.z } else { p.ln_phi }.unwrap();
                (q.output.value, q.gradient.to_vec())
            }
            _ => simple(r),
        };
        check(r, value, &grad);
    }
}

#[test]
fn std_dev_is_the_root_of_the_quadratic_form_and_exact_inputs_give_zero() {
    let x = [369.89, 4.2512e6, 0.1521, 300.0, 1e6];
    let u = [0.5, 1e4, 0.0, 0.3, 1e3];
    let p = z_alpha_propagate(Family::Pr, AlphaForm::Rk1949, x, u, Phase::Vapor, None).unwrap();
    let var: f64 = p
        .gradient
        .iter()
        .zip(u)
        .map(|(g, u)| (g * u) * (g * u))
        .sum();
    assert!(near(p.output.std_dev, var.sqrt(), 1e-12));
    let m = |i: usize| Measured::new(x[i], u[i]).unwrap();
    let z = z_alpha_u(
        Family::Pr,
        AlphaForm::Rk1949,
        m(0),
        m(1),
        m(2),
        m(3),
        m(4),
        Phase::Vapor,
    )
    .unwrap();
    assert_eq!(z.value.to_bits(), p.output.value.to_bits());
    assert_eq!(z.std_dev.to_bits(), p.output.std_dev.to_bits());
    let e = Measured::exact;
    let exact = ln_phi_alpha_u(
        Family::Pr,
        AlphaForm::Rk1949,
        e(x[0]),
        e(x[1]),
        e(x[2]),
        e(x[3]),
        e(x[4]),
        Phase::Vapor,
    )
    .unwrap();
    assert_eq!(exact.ln_phi.unwrap().std_dev, 0.0);
    assert_eq!(exact.z.unwrap().std_dev, 0.0);
}

#[test]
fn f32_forms_calculate_in_f64() {
    let x = [190.564_f32, 4.5992e6, 0.01142, 150.0, 1e5];
    let u = [0.5, 1e4, 0.0, 0.3, 100.0];
    let p = wilson_k_propagate(x, u, None).unwrap();
    let q = wilson_k_propagate(x.map(f64::from), u.map(f64::from), None).unwrap();
    assert_eq!(
        p.gradient[3],
        ricemath_cubic_eos::Float::from_f64(q.gradient[3])
    );
    assert_eq!(
        p.output.value,
        wilson_k(
            &Component {
                tc: x[0],
                pc: x[1],
                omega: x[2]
            },
            x[3],
            x[4]
        )
        .unwrap()
    );
    let b = pure_b_u(
        Family::Pr,
        Measured::new(190.564_f32, 0.5).unwrap(),
        Measured::new(4.5992e6, 1e4).unwrap(),
        Measured::exact(0.01142),
    )
    .unwrap();
    assert!(b.std_dev > 0.0);
}

#[test]
fn bad_inputs_are_refused_as_in_the_plain_call() {
    let bad = wilson_k_propagate(
        [190.0, 4e6, 0.1, 150.0, 1e5],
        [1.0, 1.0, 0.0, -1.0, 1.0],
        None,
    );
    assert_eq!(bad.unwrap_err(), UncertainError::BadStdDev { input: "t" });
    let e = ln_phi_shift_propagate([1e-5, -300.0, 1e5], [0.0; 3], None).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
    let e = pressure_alpha_propagate(
        Family::Pr,
        AlphaForm::Rk1949,
        [190.0, 4.6e6, 0.01, 250.0, 1e-9],
        [0.0; 5],
        None,
    )
    .unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
    let r = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let e = pure_b_propagate(Family::Pr, [190.0, 4.6e6, 0.01], [1.0; 3], Some(&r)).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
}

#[test]
fn near_limit_names_the_input() {
    let w = wilson_pressure_propagate([190.0, 4.6e6, 0.01, 150.0], [1.0, 1.0, 0.0, 80.0], None)
        .unwrap();
    let warn = w.output.warning.unwrap();
    assert_eq!((warn.kind, warn.input), (WarningKind::NearLimit, "t"));
    let s = ln_phi_shift_u(
        Measured::new(1e-5, 1e-4).unwrap(),
        Measured::exact(300.0),
        Measured::new(1e5, 6e4).unwrap(),
    )
    .unwrap();
    assert_eq!(s.warning.unwrap().input, "p");
    assert!(
        wilson_k_u(
            Measured::exact(190.0),
            Measured::exact(4e6),
            Measured::exact(0.1),
            Measured::exact(150.0),
            Measured::exact(1e5)
        )
        .unwrap()
        .warning
        .is_none()
    );
}

#[test]
fn mathias_copeman_switch_gives_a_corner_or_a_jump_per_output() {
    let form = AlphaForm::MathiasCopeman {
        c1: 0.7,
        c2: 0.2,
        c3: 0.1,
    };
    // the values agree at T = Tc (corner); the second derivative steps (jump)
    let a = alpha_derivs_u(
        form,
        Measured::exact(190.0),
        Measured::new(190.0, 0.5).unwrap(),
    )
    .unwrap();
    assert!(a.value.is_ok());
    assert!(a.d2.is_err());
    assert!(a.d2.unwrap_err().to_string().starts_with("unavailable: "));
    let v = a.value.unwrap();
    assert!(v.warning.is_some());
    // far from the switch: all outputs are normal
    let far = alpha_derivs_u(
        form,
        Measured::exact(190.0),
        Measured::new(150.0, 0.5).unwrap(),
    )
    .unwrap();
    assert!(far.value.is_ok() && far.d1.is_ok() && far.d2.is_ok());
    // other forms have no seam
    let rk = alpha_derivs_u(
        AlphaForm::Rk1949,
        Measured::exact(190.0),
        Measured::new(190.0, 0.5).unwrap(),
    )
    .unwrap();
    assert!(rk.d2.is_ok() && rk.value.unwrap().warning.is_none());
    // pure_a_derivs, pressure, z and ln_phi give a result with the near_limit warning
    let e = Measured::exact;
    let t = Measured::new(190.0, 0.5).unwrap();
    let pa = pure_a_derivs_u(Family::Pr, form, e(190.0), e(4.6e6), e(0.01), t).unwrap();
    assert!(pa.value.unwrap().warning.is_some());
    let p = pressure_alpha_u(Family::Pr, form, e(190.0), e(4.6e6), e(0.01), t, e(1e-3)).unwrap();
    assert_eq!(p.warning.unwrap().input, "t");
    let z = z_alpha_u(
        Family::Pr,
        form,
        e(190.0),
        e(4.6e6),
        e(0.01),
        t,
        e(1e6),
        Phase::Vapor,
    )
    .unwrap();
    assert_eq!(z.warning.unwrap().input, "t");
    let l = ln_phi_alpha_u(
        Family::Pr,
        form,
        e(190.0),
        e(4.6e6),
        e(0.01),
        t,
        e(1e6),
        Phase::Vapor,
    )
    .unwrap();
    assert!(l.ln_phi.unwrap().warning.is_some());
}
