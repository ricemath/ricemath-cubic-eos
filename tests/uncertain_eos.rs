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
        Measured::new(1.0, -1.0).map_err(UncertainError::from),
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

// ---- roots and saturation functions -------------------------------------------------------

mod roots_saturation {
    use super::{FAMILIES, close};
    use ricemath_cubic_eos::fugacity::{
        saturation_pressure, saturation_pressure_propagate, saturation_pressure_u,
        saturation_temperature, saturation_temperature_propagate, saturation_temperature_u,
        saturation_z, saturation_z_propagate, saturation_z_u,
    };
    use ricemath_cubic_eos::roots::{z_phase_propagate, z_phase_u, z_roots_propagate, z_roots_u};
    use ricemath_cubic_eos::uncertain::{Measured, UncertainError, WarningKind};
    use ricemath_cubic_eos::{Component, Family, Phase, pure_a, pure_b, z_phase, z_roots};

    const TSV: &str = include_str!("data/uncertain_reference.tsv");

    fn fam(s: &str) -> Family {
        FAMILIES[s.parse::<usize>().unwrap()]
    }

    fn nums(s: &str) -> Vec<f64> {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }

    fn comp(x: &[f64]) -> Component<f64> {
        Component {
            tc: x[0],
            pc: x[1],
            omega: x[2],
        }
    }

    /// Given the mpmath rows, when each function runs, then value and gradient match.
    #[test]
    fn the_five_functions_match_the_mpmath_reference() {
        let mut seen = 0;
        for l in TSV.lines().skip(2) {
            let c: Vec<&str> = l.split('\t').collect();
            let (f, x, out) = (fam(c[1]), nums(c[4]), c[5]);
            let (value, grad) = (c[6].parse::<f64>().unwrap(), nums(c[7]));
            let (got_v, got_g): (f64, Vec<f64>) = match c[0] {
                "z_roots" => {
                    let i: usize = c[3].parse().unwrap();
                    let p = z_roots_propagate(f, [x[0], x[1]], [0.0; 2], None).unwrap();
                    let plain = z_roots(f, x[0], x[1]).unwrap();
                    let z = p.z[i].unwrap();
                    assert_eq!(z.value.to_bits(), plain.z[i].to_bits());
                    (z.value, p.gradient[i].to_vec())
                }
                "z_phase" => {
                    let k: usize = c[3].parse().unwrap();
                    let ph = [Phase::Liquid, Phase::Vapor, Phase::Stable][k];
                    let p = z_phase_propagate(f, [x[0], x[1]], [0.0; 2], None, ph).unwrap();
                    let plain = z_phase(f, x[0], x[1], ph).unwrap();
                    assert_eq!(p.output.value.to_bits(), plain.to_bits());
                    (p.output.value, p.gradient.to_vec())
                }
                "saturation_pressure" => {
                    let p =
                        saturation_pressure_propagate(f, [x[0], x[1], x[2], x[3]], [0.0; 4], None)
                            .unwrap();
                    let plain = saturation_pressure(f, &comp(&x), x[3]).unwrap();
                    assert_eq!(p.output.value.to_bits(), plain.to_bits());
                    (p.output.value, p.gradient.to_vec())
                }
                "saturation_z" => {
                    let p = saturation_z_propagate(f, [x[0], x[1], x[2], x[3]], [0.0; 4], None)
                        .unwrap();
                    let k = usize::from(out == "z_v");
                    let plain = saturation_z(f, &comp(&x), x[3]).unwrap();
                    assert_eq!(p.z[k].unwrap().value.to_bits(), plain[k].to_bits());
                    (p.z[k].unwrap().value, p.gradient[k].to_vec())
                }
                "saturation_temperature" => {
                    let p = saturation_temperature_propagate(
                        f,
                        [x[0], x[1], x[2], x[3]],
                        [0.0; 4],
                        None,
                    )
                    .unwrap();
                    let plain = saturation_temperature(f, &comp(&x), x[3]).unwrap();
                    assert_eq!(p.output.value.to_bits(), plain.to_bits());
                    (p.output.value, p.gradient.to_vec())
                }
                _ => continue,
            };
            seen += 1;
            assert!(
                close(got_v, value, 1e-8),
                "{} value {got_v} vs {value}",
                c[0]
            );
            // The saturation slopes come from a Newton refinement of the plain root (1e-7).
            let rel = if c[0].starts_with("saturation") {
                1e-7
            } else {
                1e-9
            };
            let scale = grad.iter().fold(0.0_f64, |m, w| m.max(w.abs()));
            for (g, w) in got_g.iter().zip(&grad) {
                let ok = close(*g, *w, rel) || (g - w).abs() <= 1e-9 * scale * 1e-3;
                assert!(ok, "{} {out}: {g} vs {w}", c[0]);
            }
        }
        assert!(seen > 100);
    }

    /// Given exact inputs, when `_u` runs, then the `std_dev` is 0; bad inputs are refused.
    #[test]
    fn exact_inputs_and_bad_std_dev() {
        let e = Measured::exact;
        let r = z_roots_u(Family::Pr, e(0.3_f64), e(0.03)).unwrap();
        assert_eq!(r.count, 3);
        assert!(r.z.iter().all(|z| z.unwrap().std_dev == 0.0));
        let t =
            saturation_temperature_u(Family::Pr, e(190.6_f64), e(4.6e6), e(0.011), e(1e5)).unwrap();
        assert_eq!(t.std_dev, 0.0);
        assert!(matches!(
            Measured::new(0.1_f64, -1.0).map_err(UncertainError::from),
            Err(UncertainError::BadStdDev { .. })
        ));
        let bad = [0.3_f64, 0.03];
        assert!(z_roots_propagate(Family::Pr, bad, [f64::NAN, 0.0], None).is_err());
        let inf = [0.0, f64::INFINITY];
        assert!(z_phase_propagate(Family::Pr, bad, inf, None, Phase::Stable).is_err());
        let corr = [[1.0, 0.5], [0.4, 1.0]];
        assert!(matches!(
            z_roots_propagate(Family::Pr, bad, [0.1, 0.1], Some(&corr)),
            Err(UncertainError::BadCorrelation { .. })
        ));
        let corr = [[1.0, 1.5], [1.5, 1.0]];
        assert!(
            z_phase_propagate(Family::Pr, bad, [0.1, 0.1], Some(&corr), Phase::Liquid).is_err()
        );
        assert!(matches!(
            z_phase_u(Family::Pr, e(-1.0_f64), e(0.1), Phase::Liquid),
            Err(UncertainError::Plain(_))
        ));
        let sat =
            |t: f64| saturation_pressure_u(Family::Pr, e(190.6_f64), e(4.6e6), e(0.011), e(t));
        assert!(sat(200.0).is_err());
        assert!(saturation_z_u(Family::Pr, e(190.6_f64), e(4.6e6), e(0.011), e(200.0)).is_err());
    }

    /// Given an input within 2 `std_dev` of its range, then `near_limit` names the input.
    #[test]
    fn near_limit_names_the_input() {
        let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
        let z = z_phase_u(Family::Pr, m(0.001, 0.01), m(0.125, 0.0), Phase::Vapor).unwrap();
        assert_eq!(z.warning.unwrap().input, "a");
        let z = z_phase_u(Family::Pr, m(0.5, 0.0), m(0.125, 0.07), Phase::Vapor).unwrap();
        assert_eq!(z.warning.unwrap().input, "b");
        let p = saturation_pressure_u(
            Family::Pr,
            m(190.6, 0.0),
            m(4.6e6, 0.0),
            m(0.011, 0.0),
            m(190.0, 0.5),
        )
        .unwrap();
        let w = p.warning.unwrap();
        assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "t"));
        let t = saturation_temperature_u(
            Family::Pr,
            m(190.6, 0.0),
            m(4.6e6, 1.0),
            m(0.011, 0.0),
            m(4.59e6, 1e4),
        )
        .unwrap();
        assert_eq!(t.warning.unwrap().input, "p");
    }

    fn lcg(s: &mut u64) -> f64 {
        *s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(*s >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn normal(s: &mut u64) -> f64 {
        (-2.0 * lcg(s).ln()).sqrt() * (core::f64::consts::TAU * lcg(s)).cos()
    }

    fn mc_std(n: usize, mut f: impl FnMut(&mut u64) -> f64) -> f64 {
        let mut s = 12345_u64;
        let v: Vec<f64> = (0..n).map(|_| f(&mut s)).collect();
        let nf = f64::from(u32::try_from(n).unwrap());
        let mean = v.iter().sum::<f64>() / nf;
        (v.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / (nf - 1.0)).sqrt()
    }

    /// Given fixed-seed Monte Carlo runs through the plain function, then the `std_dev` agrees.
    #[test]
    fn monte_carlo_agrees_for_five_functions() {
        let f = Family::Pr;
        let near = |a: f64, b: f64| (a / b - 1.0).abs() < 0.04;
        let n = 20_000;
        let (x, u) = ([0.3_f64, 0.03], [0.003, 0.0003]);
        let r = z_roots_propagate(f, x, u, None).unwrap();
        let mc = mc_std(n, |s| {
            let (a, b) = (x[0] + u[0] * normal(s), x[1] + u[1] * normal(s));
            z_roots(f, a, b).unwrap().z[0]
        });
        assert!(near(r.z[0].unwrap().std_dev, mc));
        let p = z_phase_propagate(f, [0.5, 0.05], [0.01, 0.001], None, Phase::Vapor).unwrap();
        let mc = mc_std(n, |s| {
            let (a, b) = (0.5 + 0.01 * normal(s), 0.05 + 0.001 * normal(s));
            z_phase(f, a, b, Phase::Vapor).unwrap()
        });
        assert!(near(p.output.std_dev, mc));
        // tc and pc are correlated (0.8)
        let mut corr = [[0.0; 4]; 4];
        for (i, row) in corr.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        corr[0][1] = 0.8;
        corr[1][0] = 0.8;
        let draw = |s: &mut u64, x: [f64; 4], u: [f64; 4]| {
            let (g0, g1, g2, g3) = (normal(s), normal(s), normal(s), normal(s));
            let c = Component {
                tc: x[0] + u[0] * g0,
                pc: x[1] + u[1] * (0.8 * g0 + 0.6 * g1),
                omega: x[2] + u[2] * g2,
            };
            (c, x[3] + u[3] * g3)
        };
        let x = [190.6_f64, 4.6e6, 0.011, 140.0];
        let u = [0.2, 2e4, 0.001, 0.2];
        let sp = saturation_pressure_propagate(f, x, u, Some(&corr)).unwrap();
        let mc = mc_std(n, |s| {
            let (c, t) = draw(s, x, u);
            saturation_pressure(f, &c, t).unwrap()
        });
        assert!(near(sp.output.std_dev, mc), "{} {mc}", sp.output.std_dev);
        let sz = saturation_z_propagate(f, x, u, Some(&corr)).unwrap();
        for (k, field) in sz.z.iter().enumerate() {
            let mc = mc_std(n, |s| {
                let (c, t) = draw(s, x, u);
                saturation_z(f, &c, t).unwrap()[k]
            });
            let got = field.unwrap().std_dev;
            assert!(near(got, mc), "{k}: {got} {mc}");
        }
        let xt = [190.6_f64, 4.6e6, 0.011, 1.0e5];
        let ut = [0.2, 2e4, 0.001, 2e3];
        let st = saturation_temperature_propagate(f, xt, ut, Some(&corr)).unwrap();
        let mc = mc_std(n, |s| {
            let (c, p) = draw(s, xt, ut);
            saturation_temperature(f, &c, p).unwrap()
        });
        assert!(near(st.output.std_dev, mc), "{} {mc}", st.output.std_dev);
    }

    fn reduced(f: Family, c: &Component<f64>, t: f64, p: f64) -> (f64, f64) {
        let rt = ricemath_cubic_eos::GAS_CONSTANT * t;
        (
            pure_a(f, c, t).unwrap() * p / (rt * rt),
            pure_b(f, c).unwrap() * p / rt,
        )
    }

    /// Given the Gibbs tie of the stable root, when b has a `std_dev`, then the output is a jump.
    #[test]
    fn stable_root_switch_is_a_jump_and_a_fold_is_not_silent() {
        let f = Family::Pr;
        let c = Component {
            tc: 190.6_f64,
            pc: 4.6e6,
            omega: 0.011,
        };
        let p = saturation_pressure(f, &c, 140.0).unwrap();
        let (a, b) = reduced(f, &c, 140.0, p);
        assert!(matches!(
            z_phase_propagate(f, [a, b], [0.0, 1e-3 * b], None, Phase::Stable),
            Err(UncertainError::Unavailable(_))
        ));
        // a fold: the root count changes within 2 std_dev
        let (mut lo, mut hi) = (0.0_f64, 0.3_f64);
        assert_eq!(z_roots(f, lo, 0.03).unwrap().count, 1);
        assert_eq!(z_roots(f, hi, 0.03).unwrap().count, 3);
        for _ in 0..80 {
            let mid = f64::midpoint(lo, hi);
            if z_roots(f, mid, 0.03).unwrap().count == 1 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let a = Measured::new(hi * 1.001, hi * 1e-3).unwrap();
        let r = z_roots_u(f, a, Measured::exact(0.03_f64)).unwrap();
        for u in r.z.iter().take(r.count).flatten() {
            assert!(u.warning.is_some());
        }
        // the unused slot is unavailable with a reason
        let one = z_roots_u(f, Measured::exact(0.0_f64), Measured::exact(0.125)).unwrap();
        assert!(one.z[2].is_err());
    }

    /// Given the PR78 switch within 2 `std_dev` of omega, then saturation outputs warn or are unavailable.
    #[test]
    fn pr78_switch_gives_corner_or_jump_in_saturation() {
        let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
        let f = Family::Pr78;
        let at = |u: f64| {
            saturation_pressure_u(f, m(540.0, 0.0), m(2.7e6, 0.0), m(0.491, u), m(378.0, 0.0))
        };
        assert!(at(0.0).unwrap().warning.is_none());
        match at(0.01) {
            Ok(p) => assert!(p.warning.is_some()),
            Err(e) => assert!(matches!(e, UncertainError::Unavailable(_))),
        }
        let z = saturation_z_u(
            f,
            m(540.0, 0.0),
            m(2.7e6, 0.0),
            m(0.491, 0.01),
            m(378.0, 0.0),
        )
        .unwrap();
        assert!(
            z.z.iter()
                .all(|k| k.is_err() || k.unwrap().warning.is_some())
        );
        let t =
            saturation_temperature_u(f, m(540.0, 0.0), m(2.7e6, 0.0), m(0.491, 0.01), m(1e5, 0.0));
        assert!(t.is_err() || t.unwrap().warning.is_some());
    }

    /// Given f32 inputs, then the value is the plain f32 result and the `std_dev` comes from f64.
    #[test]
    fn f32_forms_round_once() {
        let x = [190.6_f32, 4.6e6, 0.011, 140.0];
        let m = |v: f32| Measured::new(v, v * 1e-4).unwrap();
        let p = saturation_pressure_u(Family::Pr, m(x[0]), m(x[1]), m(x[2]), m(x[3])).unwrap();
        let c = Component {
            tc: x[0],
            pc: x[1],
            omega: x[2],
        };
        let plain = saturation_pressure(Family::Pr, &c, x[3]).unwrap();
        assert_eq!(p.value.to_bits(), plain.to_bits());
        assert!(p.std_dev > 0.0 && p.std_dev.is_finite());
        let a = Measured::new(0.3_f32, 0.01).unwrap();
        let z = z_roots_u(Family::Pr, a, Measured::exact(0.03)).unwrap();
        assert!(z.z[0].unwrap().std_dev > 0.0);
    }
}
