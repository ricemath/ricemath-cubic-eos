//! Tests of the Redlich-Kwong 1949, Twu and Mathias-Copeman alpha functions.
//!
//! Reference rows: `tests/data/alpha.tsv`, made by `tools/oracle/gen_alpha.py` (mpmath).

use ricemath_cubic_eos::alpha::{
    ALPHA_WORK, AlphaDerivs, AlphaForm, Conditions, alpha_derivs, ln_phi_alpha,
    mixture_ln_phi_alpha, mixture_pressure_alpha, mixture_z_alpha, pressure_alpha, pure_a_derivs,
    z_alpha,
};
use ricemath_cubic_eos::{
    Component, Error, Family, Float, Mixture, Phase, m_factor, pure_a, pure_da_dt,
};

fn form<T: Float>(name: &str, p: &[f64]) -> AlphaForm<T> {
    let f = |i: usize| T::from_f64(p[i]);
    match name {
        "rk" => AlphaForm::Rk1949,
        "twu" => AlphaForm::Twu {
            l: f(0),
            m: f(1),
            n: f(2),
        },
        _ => AlphaForm::MathiasCopeman {
            c1: f(0),
            c2: f(1),
            c3: f(2),
        },
    }
}

fn family(name: &str) -> Family {
    if name == "Srk" {
        Family::Srk
    } else {
        Family::Pr
    }
}

fn close(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs().max(1e-3)
}

fn replay<T: Float>(tol: f64) -> usize {
    let mut rows = 0;
    for line in include_str!("data/alpha.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 14, "{line}");
        let par: Vec<f64> = c[3..6].iter().map(|v| v.parse().unwrap()).collect();
        let fam = family(c[1]);
        let fm = form::<T>(c[2], &par);
        let comps: Vec<Component<T>> = c[6]
            .split(';')
            .map(|s| {
                let v: Vec<f64> = s.split(':').map(|q| q.parse().unwrap()).collect();
                Component {
                    tc: T::from_f64(v[0]),
                    pc: T::from_f64(v[1]),
                    omega: T::from_f64(v[2]),
                }
            })
            .collect();
        let x: Vec<T> = c[7]
            .split(';')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let kij: f64 = c[8].parse().unwrap();
        let t = T::from_f64(c[9].parse().unwrap());
        let arg = T::from_f64(c[10].parse().unwrap());
        let phase = if c[11] == "Liquid" {
            Phase::Liquid
        } else {
            Phase::Vapor
        };
        let idx: usize = c[12].parse().unwrap();
        let want: f64 = c[13].parse().unwrap();
        let n = comps.len();
        let mut k = vec![T::ZERO; n * n];
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    k[i * n + j] = T::from_f64(kij);
                }
            }
        }
        let mix = Mixture::new(fam, &comps, &k).unwrap();
        let mut work = vec![T::ZERO; ALPHA_WORK * n];
        let forms = vec![fm; n];
        let cond = Conditions { t, p: arg, phase };
        let al = || alpha_derivs(fm, comps[0].tc, t).unwrap();
        let pa = || pure_a_derivs(fam, fm, &comps[0], t).unwrap();
        let pick = |d: AlphaDerivs<T>| [d.value, d.d1, d.d2][idx];
        let got = match c[0] {
            "alpha_derivs" => pick(al()),
            "pure_a_derivs" => pick(pa()),
            "pressure_alpha" => pressure_alpha(fam, fm, &comps[0], t, arg).unwrap(),
            "z_alpha" => z_alpha(fam, fm, &comps[0], t, arg, phase).unwrap(),
            "ln_phi_alpha" => ln_phi_alpha(fam, fm, &comps[0], t, arg, phase).unwrap().0,
            "mixture_pressure_alpha" => {
                mixture_pressure_alpha(&mix, &forms, &x, t, arg, &mut work).unwrap()
            }
            "mixture_z_alpha" => mixture_z_alpha(&mix, &forms, &x, &cond, &mut work).unwrap(),
            "mixture_ln_phi_alpha" => {
                let mut out = vec![T::ZERO; n];
                mixture_ln_phi_alpha(&mix, &forms, &x, &cond, &mut work, &mut out).unwrap();
                out[idx]
            }
            other => panic!("unknown op {other}"),
        };
        assert!(
            close(got.to_f64(), want, tol),
            "{line}: got {}",
            got.to_f64()
        );
        rows += 1;
    }
    rows
}

#[test]
fn given_oracle_rows_when_replayed_in_f64_then_values_agree() {
    assert!(replay::<f64>(1e-9) > 500);
}

#[test]
fn given_oracle_rows_when_replayed_in_f32_then_values_agree() {
    assert!(replay::<f32>(2e-3) > 500);
}

const C: Component<f64> = Component {
    tc: 190.6,
    pc: 4.6e6,
    omega: 0.011,
};

#[test]
fn given_mc_with_c2_c3_zero_when_evaluated_then_it_is_the_soave_form() {
    let m = m_factor(Family::Srk, C.omega).unwrap();
    let form = AlphaForm::MathiasCopeman {
        c1: m,
        c2: 0.0,
        c3: 0.0,
    };
    for t in [100.0, 150.0, 190.6, 250.0, 400.0] {
        let d = pure_a_derivs(Family::Srk, form, &C, t).unwrap();
        let a = pure_a(Family::Srk, &C, t).unwrap();
        let da = pure_da_dt(Family::Srk, &C, t).unwrap();
        assert!((d.value - a).abs() <= 1e-12 * a);
        assert!((d.d1 - da).abs() <= 1e-10 * da.abs());
    }
}

#[test]
fn given_any_form_when_t_is_tc_then_alpha_is_one() {
    for f in [
        AlphaForm::Rk1949,
        AlphaForm::Twu {
            l: 0.3,
            m: 0.9,
            n: 2.0,
        },
        AlphaForm::MathiasCopeman {
            c1: 0.5,
            c2: -0.1,
            c3: 0.2,
        },
    ] {
        assert!((alpha_derivs(f, 190.6, 190.6).unwrap().value - 1.0).abs() < 1e-14);
    }
}

#[test]
fn given_invalid_arguments_when_called_then_the_argument_is_named() {
    let named = |r: Result<_, Error>, want: &str| match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, want),
        other => panic!("expected {want}: {other:?}"),
    };
    let rk = AlphaForm::Rk1949;
    named(alpha_derivs(rk, 0.0, 300.0).map(|_| ()), "tc");
    named(alpha_derivs(rk, 190.0, -1.0).map(|_| ()), "t");
    named(alpha_derivs(rk, 190.0, f64::NAN).map(|_| ()), "t");
    named(
        alpha_derivs(
            AlphaForm::Twu {
                l: f64::NAN,
                m: 1.0,
                n: 1.0,
            },
            190.0,
            200.0,
        )
        .map(|_| ()),
        "l",
    );
    named(
        alpha_derivs(
            AlphaForm::Twu {
                l: 1.0,
                m: f64::INFINITY,
                n: 1.0,
            },
            190.0,
            200.0,
        )
        .map(|_| ()),
        "m",
    );
    named(
        alpha_derivs(
            AlphaForm::Twu {
                l: 1.0,
                m: 1.0,
                n: f64::NAN,
            },
            190.0,
            200.0,
        )
        .map(|_| ()),
        "n",
    );
    let mc = |c1, c2, c3| AlphaForm::MathiasCopeman { c1, c2, c3 };
    named(
        alpha_derivs(mc(f64::NAN, 0.0, 0.0), 190.0, 200.0).map(|_| ()),
        "c1",
    );
    named(
        alpha_derivs(mc(0.0, f64::NAN, 0.0), 190.0, 200.0).map(|_| ()),
        "c2",
    );
    named(
        alpha_derivs(mc(0.0, 0.0, f64::NAN), 190.0, 200.0).map(|_| ()),
        "c3",
    );
    named(
        alpha_derivs(mc(-5.0, 0.0, 0.0), 190.0, 100.0).map(|_| ()),
        "t",
    );
}
#[test]
fn given_invalid_pressure_inputs_when_called_then_the_argument_is_named() {
    let named = |r: Result<_, Error>, want: &str| match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, want),
        other => panic!("expected {want}: {other:?}"),
    };
    let rk = AlphaForm::Rk1949;
    named(
        pressure_alpha(Family::Srk, rk, &C, 250.0, 1e-3 * 1e-3).map(|_| ()),
        "v",
    );
    named(
        pressure_alpha(Family::Srk, rk, &C, 250.0, 0.0).map(|_| ()),
        "v",
    );
    named(
        z_alpha(Family::Srk, rk, &C, 250.0, -1.0, Phase::Vapor).map(|_| ()),
        "p",
    );
    let bad = Component { tc: -1.0, ..C };
    named(
        pure_a_derivs(Family::Srk, rk, &bad, 250.0).map(|_| ()),
        "tc",
    );
    let comps = [C];
    let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
    let mut work = [0.0; ALPHA_WORK];
    let cond = Conditions {
        t: 300.0,
        p: 1e5,
        phase: Phase::Vapor,
    };
    named(
        mixture_z_alpha(&mix, &[rk], &[-1.0], &cond, &mut work).map(|_| ()),
        "x",
    );
    named(
        mixture_z_alpha(&mix, &[], &[1.0], &cond, &mut work).map(|_| ()),
        "forms",
    );
    named(
        mixture_z_alpha(&mix, &[rk], &[1.0], &cond, &mut work[..1]).map(|_| ()),
        "work",
    );
    let mut out: [f64; 0] = [];
    named(
        mixture_ln_phi_alpha(&mix, &[rk], &[1.0], &cond, &mut work, &mut out).map(|_| ()),
        "out",
    );
}
