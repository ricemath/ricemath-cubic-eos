//! Uncertain forms of the `eos` functions: value bits, gradient, limits, seams, matrices.

use ricemath_cubic_eos::Float;
use ricemath_cubic_eos::eos::{
    alpha_propagate, alpha_u, m_factor_propagate, m_factor_u, pure_a_propagate, pure_a_u,
    pure_da_dt_propagate, pure_da_dt_u,
};
use ricemath_cubic_eos::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_cubic_eos::{Component, Family, alpha, m_factor, pure_a, pure_da_dt};

const FAMILIES: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];

fn plain4(
    f: fn(Family, &Component<f64>, f64) -> Result<f64, ricemath_cubic_eos::Error>,
    fam: Family,
    x: [f64; 4],
) -> f64 {
    f(
        fam,
        &Component {
            tc: x[0],
            pc: x[1],
            omega: x[2],
        },
        x[3],
    )
    .unwrap()
}

/// Central difference of `f` in input `i`.
fn fd(f: &dyn Fn(&[f64]) -> f64, x: &[f64], i: usize) -> f64 {
    let h = 1e-5 * x[i].abs().max(1e-3);
    let mut a = x.to_vec();
    let mut b = x.to_vec();
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * a.abs().max(b.abs()) + 1e-300
}

#[test]
fn value_has_the_bits_of_the_plain_result() {
    for fam in FAMILIES {
        for w in [-0.2_f64, 0.0, 0.3, 0.7, 2.5] {
            let u = m_factor_u(fam, Measured::new(w, 0.001).unwrap()).unwrap();
            assert_eq!(u.value.to_bits(), m_factor(fam, w).unwrap().to_bits());
            let u = m_factor_u(fam, Measured::new(f32::from_f64(w), 0.001).unwrap()).unwrap();
            assert_eq!(
                u.value.to_bits(),
                m_factor(fam, f32::from_f64(w)).unwrap().to_bits()
            );
            let a = alpha_u(
                fam,
                Measured::new(w, 0.001).unwrap(),
                Measured::new(0.8, 0.001).unwrap(),
            )
            .unwrap();
            assert_eq!(a.value.to_bits(), alpha(fam, w, 0.8).unwrap().to_bits());
        }
        let x = [300.0_f64, 5e6, 0.3, 250.0];
        let m = |i: usize| Measured::new(x[i], 1e-6 * x[i]).unwrap();
        let a = pure_a_u(fam, m(0), m(1), m(2), m(3)).unwrap();
        assert_eq!(a.value.to_bits(), plain4(pure_a, fam, x).to_bits());
        let d = pure_da_dt_u(fam, m(0), m(1), m(2), m(3)).unwrap();
        assert_eq!(d.value.to_bits(), plain4(pure_da_dt, fam, x).to_bits());
    }
}

#[test]
fn exact_inputs_give_std_dev_zero_and_the_full_gradient() {
    for fam in FAMILIES {
        let x = [310.0, 4.2e6, 0.25, 280.0];
        let p = pure_a_propagate(fam, x, [0.0; 4], None).unwrap();
        assert_eq!(p.output.std_dev, 0.0);
        assert!(p.output.warning.is_none());
        assert!(
            p.gradient
                .iter()
                .all(|g| *g != 0.0 || fam == Family::VanDerWaals)
        );
    }
}

#[test]
fn gradients_match_finite_differences() {
    for fam in FAMILIES {
        for x in [
            [300.0, 5e6, 0.1, 250.0],
            [400.0, 4e6, 0.6, 500.0],
            [190.0, 4.6e6, -0.1, 150.0],
        ] {
            let pa = pure_a_propagate(fam, x, [1.0, 1.0, 1e-4, 1.0], None).unwrap();
            let pd = pure_da_dt_propagate(fam, x, [1.0, 1.0, 1e-4, 1.0], None).unwrap();
            for i in 0..4 {
                let fa = |v: &[f64]| plain4(pure_a, fam, [v[0], v[1], v[2], v[3]]);
                let fb = |v: &[f64]| plain4(pure_da_dt, fam, [v[0], v[1], v[2], v[3]]);
                let (ea, eb) = (fd(&fa, &x, i), fd(&fb, &x, i));
                if fam == Family::VanDerWaals && i == 2 {
                    assert_eq!((pa.gradient[i], pd.gradient[i]), (0.0, 0.0));
                    continue;
                }
                assert!(close(pa.gradient[i], ea, 1e-6), "pure_a {fam:?} {x:?} {i}");
                assert!(
                    close(pd.gradient[i], eb, 1e-6),
                    "pure_da_dt {fam:?} {x:?} {i}"
                );
            }
        }
        for x in [[0.2, 0.7], [0.45, 1.3], [0.8, 2.0]] {
            let p = alpha_propagate(fam, x, [0.01; 2], None).unwrap();
            let fa = |v: &[f64]| alpha(fam, v[0], v[1]).unwrap();
            for (i, g) in p.gradient.iter().enumerate() {
                assert!(close(*g, fd(&fa, &x, i), 1e-6) || fam == Family::VanDerWaals);
            }
            let q = m_factor_propagate(fam, [x[0]], [0.01], None).unwrap();
            let fm = |v: &[f64]| m_factor(fam, v[0]).unwrap();
            assert!(close(q.gradient[0], fd(&fm, &x[..1], 0), 1e-6) || fam == Family::VanDerWaals);
        }
    }
}

#[test]
fn correlated_inputs_use_the_full_formula() {
    let x = [300.0, 5e6, 0.1, 250.0];
    let u = [2.0, 5e4, 0.02, 3.0];
    let mut r = [[0.0; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[0][3] = 0.8;
    r[3][0] = 0.8;
    let free = pure_a_propagate(Family::Pr, x, u, None).unwrap();
    let linked = pure_a_propagate(Family::Pr, x, u, Some(&r)).unwrap();
    let g = linked.gradient;
    let var: f64 = (0..4)
        .flat_map(|i| (0..4).map(move |j| (i, j)))
        .map(|(i, j)| g[i] * g[j] * u[i] * u[j] * r[i][j])
        .sum();
    assert!(close(linked.output.std_dev, var.sqrt(), 1e-12));
    assert!((free.output.std_dev - linked.output.std_dev).abs() > 0.0);
}

#[test]
fn bad_matrices_and_std_devs_are_refused() {
    let x = [0.2, 0.8];
    let bad = |m: [[f64; 2]; 2]| alpha_propagate(Family::Pr, x, [0.1; 2], Some(&m)).unwrap_err();
    assert!(matches!(
        bad([[1.0, 0.3], [0.2, 1.0]]),
        UncertainError::BadCorrelation { .. }
    ));
    assert!(matches!(
        bad([[0.9, 0.0], [0.0, 1.0]]),
        UncertainError::BadCorrelation { .. }
    ));
    assert!(matches!(
        bad([[1.0, 1.5], [1.5, 1.0]]),
        UncertainError::BadCorrelation { .. }
    ));
    assert!(alpha_propagate(Family::Pr, x, [0.1; 2], Some(&[[1.0, 1.0], [1.0, 1.0]])).is_ok());
    assert!(matches!(
        Measured::new(1.0, -1.0),
        Err(UncertainError::BadStdDev { .. })
    ));
    assert!(Measured::new(1.0, f64::NAN).is_err());
    assert!(Measured::new(1.0, f64::INFINITY).is_err());
    let e = alpha_propagate(Family::Pr, x, [0.1, -1.0], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "tr" });
    assert_eq!(
        e.to_string(),
        "std_dev of input `tr` is negative, infinite or NaN"
    );
}

#[test]
fn plain_errors_are_kept() {
    let e = m_factor_u(Family::Pr, Measured::exact(5.0_f64)).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
}

#[test]
fn near_limit_names_the_input() {
    let x = [300.0, 5e6, 0.1, 250.0];
    let names = ["tc", "pc", "omega", "t"];
    let near = [150.0, 2.6e6, 1.5, 130.0];
    for i in 0..4 {
        let mut u = [0.0; 4];
        let far = pure_a_propagate(Family::Pr, x, u, None).unwrap();
        assert!(far.output.warning.is_none());
        u[i] = if i == 2 { 1.6 } else { near[i] };
        if i == 2 {
            // omega -0.5.. is inside; 0.1 + 2 * 1.6 = 3.3 leaves the range.
            u[i] = 1.6;
        }
        let p = pure_a_propagate(Family::Pr, x, u, None);
        if let Ok(p) = p {
            let w = p.output.warning.expect("warning");
            assert_eq!((w.kind, w.input), (WarningKind::NearLimit, names[i]));
            assert_eq!(w.to_string(), format!("near_limit: {}", names[i]));
        }
    }
    let a = alpha_u(
        Family::Pr,
        Measured::exact(0.2_f64),
        Measured::new(0.8, 0.5).unwrap(),
    )
    .unwrap();
    assert_eq!(a.warning.unwrap().input, "tr");
    assert!(a.to_string().contains("(warning: near_limit: tr)"));
}

#[test]
fn pr78_switch_corner_and_jump() {
    // jump: step 0.0043 is larger than 0.01 times the std_dev of 0.01 * 1.3.
    let e = m_factor_u(Family::Pr78, Measured::new(0.491, 0.01).unwrap()).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    let e = m_factor_u(Family::Pr78, Measured::new(0.48, 0.01).unwrap()).unwrap_err();
    assert!(e.to_string().starts_with("unavailable: "));
    // both sides of the switch
    assert!(m_factor_u(Family::Pr78, Measured::new(0.50, 0.01).unwrap()).is_err());
    // far from the switch: normal result
    assert!(
        m_factor_u(Family::Pr78, Measured::new(0.6, 0.01).unwrap())
            .unwrap()
            .warning
            .is_none()
    );
    // other families have no switch
    assert!(
        m_factor_u(Family::Pr, Measured::new(0.491, 0.01).unwrap())
            .unwrap()
            .warning
            .is_none()
    );
    // corner: a large std_dev makes the step at most 0.01 u
    let c = m_factor_u(Family::Pr78, Measured::new(0.491, 0.5).unwrap()).unwrap();
    assert!(c.warning.is_some());
    assert!(c.std_dev >= 1.27 * 0.5);
    let g = m_factor_propagate(Family::Pr78, [0.491_f64], [0.5], None).unwrap();
    assert!(close(g.gradient[0].abs() * 0.5, g.output.std_dev, 1e-12));
    // an exact omega at the switch is not a seam
    assert!(
        m_factor_u(Family::Pr78, Measured::exact(0.491))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn pr78_switch_in_a_function_with_several_inputs() {
    let x = [400.0, 4e6, 0.491, 300.0];
    let u = [0.0, 0.0, 0.01, 0.0];
    assert!(matches!(
        pure_a_propagate(Family::Pr78, x, u, None),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(pure_da_dt_propagate(Family::Pr78, x, u, None).is_err());
    assert!(alpha_propagate(Family::Pr78, [0.491, 0.75], [0.01, 0.0], None).is_err());
    // no uncertainty on omega: the other inputs still give a result
    let ok = pure_a_propagate(Family::Pr78, x, [1.0, 1e4, 0.0, 1.0], None).unwrap();
    assert!(ok.output.std_dev > 0.0);
}

#[test]
fn f32_forms_calculate_in_f64() {
    let x = [300.0_f32, 5e6, 0.1, 250.0];
    let p = pure_a_propagate(Family::Pr, x, [1.0, 1e4, 0.01, 1.0], None).unwrap();
    let q = pure_a_propagate(Family::Pr, x.map(f64::from), [1.0, 1e4, 0.01, 1.0], None).unwrap();
    assert_eq!(p.output.std_dev, f32::from_f64(q.output.std_dev));
    assert_eq!(p.gradient[1], f32::from_f64(q.gradient[1]));
}
