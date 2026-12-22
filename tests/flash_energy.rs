//! Given caloric targets, recover temperature and phase equilibrium without allocation.
use ricemath_cubic_eos::flash_energy::{EnergyFlashInput, IdealGasCp, ph_flash, ps_flash};
use ricemath_cubic_eos::{Component, Family, Mixture};

#[test]
fn given_unreachable_target_when_flashing_then_no_value() {
    let comps = [Component {
        tc: 190.6_f64,
        pc: 4.6e6,
        omega: 0.011,
    }];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let cp = [IdealGasCp {
        coefficients: &[30.0],
        t_ref: 300.0,
        p_ref: 1e5,
        h_ref: 0.0,
        s_ref: 0.0,
    }];
    let input = EnergyFlashInput {
        p: 1e5,
        target: 1e20,
        t_min: 250.0,
        t_max: 400.0,
    };
    for solve in [ph_flash, ps_flash] {
        assert!(
            solve(
                &mix,
                &[1.0],
                &cp,
                input,
                &mut [0.0; 6],
                &mut [0.0],
                &mut [0.0]
            )
            .is_err()
        );
    }
}

mod common;
use ricemath_cubic_eos::{Error, FlashPhase, Float, pt_flash, residual_enthalpy, residual_entropy};

fn close<T: Float>(got: T, want: f64) {
    let (relative, absolute) = if T::MANTISSA_DIGITS == 53 {
        (2e-8, 1e-8)
    } else {
        (3e-3, 3e-4)
    };
    assert!(
        (got.to_f64() - want).abs() <= absolute + relative * want.abs(),
        "got {} expected {want}",
        got.to_f64()
    );
}

fn phase_total<T: Float>(mix: &Mixture<'_, T>, q: &[T], t: T, p: T, root: T, entropy: bool) -> T {
    let mut work = vec![T::ZERO; 6 * q.len()];
    let mut total = if entropy {
        residual_entropy(mix, q, t, p, root, &mut work).unwrap()
    } else {
        residual_enthalpy(mix, q, t, p, root, &mut work).unwrap()
    }
    .to_f64();
    // Independent test expression in f64 also checks the f32 inversion target.
    for (i, qi) in q.iter().enumerate() {
        let fraction = qi.to_f64();
        if fraction == 0.0 {
            continue;
        }
        let tt = t.to_f64();
        let c0 = 30.0 + 5.0 * f64::from(u32::try_from(i).unwrap());
        let c1 = T::from_f64(0.01).to_f64();
        let c2 = T::from_f64(0.00001).to_f64();
        let index = f64::from(u32::try_from(i).unwrap());
        let term = if entropy {
            index + c0 * (tt / 300.0).ln() + c1 * (tt - 300.0) + c2 * (tt * tt - 90000.0) / 2.0
                - ricemath_cubic_eos::GAS_CONSTANT * (fraction * p.to_f64() / 1e5).ln()
        } else {
            100.0 * index
                + c0 * (tt - 300.0)
                + c1 * (tt * tt - 90000.0) / 2.0
                + c2 * (tt * tt * tt - 27000000.0) / 3.0
        };
        total += fraction * term;
    }
    T::from_f64(total)
}

fn replay<T: Float>() {
    let data = if T::MANTISSA_DIGITS == 53 {
        include_str!("data/flash_energy.tsv")
    } else {
        include_str!("data/flash_energy_f32.tsv")
    };
    let mut checked = 0;
    for line in data.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let c = common::case(num(2));
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(common::family(num(1)), &comps, &kij).unwrap();
        let n = comps.len();
        let coeffs: Vec<_> = (0..n)
            .map(|i| {
                [
                    T::from_f64(30.0 + 5.0 * f64::from(u32::try_from(i).unwrap())),
                    T::from_f64(0.01),
                    T::from_f64(0.00001),
                ]
            })
            .collect();
        let cp: Vec<_> = coeffs
            .iter()
            .enumerate()
            .map(|(i, coefficients)| IdealGasCp {
                coefficients,
                t_ref: T::from_f64(300.0),
                p_ref: T::from_f64(1e5),
                h_ref: T::from_f64(100.0 * f64::from(u32::try_from(i).unwrap())),
                s_ref: T::from_f64(f64::from(u32::try_from(i).unwrap())),
            })
            .collect();
        let t = num(4);
        let input = EnergyFlashInput {
            p: T::from_f64(num(5)),
            target: T::from_f64(num(6)),
            t_min: T::from_f64(t * 0.95),
            t_max: T::from_f64(t * 1.05),
        };
        let mut work = vec![T::ZERO; 6 * n];
        let mut x = vec![T::from_f64(-1.0); n + 1];
        let mut y = x.clone();
        let z = c.x::<T>();
        let entropy = f[0] == "ps_flash";
        let solve = if entropy { ps_flash } else { ph_flash };
        let result = solve(&mix, &z, &cp, input, &mut work, &mut x, &mut y)
            .unwrap_or_else(|e| panic!("{line}: {e}"));
        close(result.t, t);
        close(result.flash.v, num(8));
        close(result.flash.z_liquid, num(9));
        close(result.flash.z_vapor, num(10));
        for (actual, column) in [(&x, 11), (&y, 12)] {
            for (&got, want) in actual.iter().zip(f[column].split('~')) {
                close(got, want.parse().unwrap());
            }
            assert_eq!(actual[n], T::from_f64(-1.0));
        }
        let h = phase_total(
            &mix,
            &x[..n],
            result.t,
            input.p,
            result.flash.z_liquid,
            entropy,
        );
        let v = phase_total(
            &mix,
            &y[..n],
            result.t,
            input.p,
            result.flash.z_vapor,
            entropy,
        );
        let total = (T::ONE - result.flash.v) * h + result.flash.v * v;
        close(total, num(6));
        close(total, num(7));
        if f[3] == "pt" {
            let forward = pt_flash(&mix, &z, result.t, input.p, &mut work, &mut x, &mut y).unwrap();
            close(forward.v, result.flash.v.to_f64());
        } else {
            assert_eq!(result.flash.phase, FlashPhase::TwoPhase);
        }
        let scaled: Vec<_> = z.iter().map(|&zi| zi * T::from_f64(4.0)).collect();
        let other = solve(&mix, &scaled, &cp, input, &mut work, &mut x, &mut y).unwrap();
        close(other.t, result.t.to_f64());
        for i in 0..n {
            close(
                (T::ONE - other.flash.v) * x[i] + other.flash.v * y[i],
                z[i].to_f64() / z.iter().map(|v| v.to_f64()).sum::<f64>(),
            );
        }
        checked += 1;
    }
    assert_eq!(checked, 64);
    // The shared replay helper also proves that pre-existing residual reference values remain unchanged.
    let report = common::replay::<T, _>("residual_enthalpy", |a| {
        let c = common::case(a[1].to_f64());
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(common::family(a[0].to_f64()), &comps, &kij)?;
        residual_enthalpy(
            &mix,
            &c.x::<T>(),
            a[2],
            a[3],
            a[4],
            &mut vec![T::ZERO; 6 * comps.len()],
        )
    });
    assert!(report.counts().0 > 0);
}

#[test]
fn given_reference_targets_when_flashing_f64_then_routes_o_x_p_agree() {
    replay::<f64>();
}
#[test]
fn given_reference_targets_when_flashing_f32_then_routes_o_x_p_agree() {
    replay::<f32>();
}

#[test]
fn given_invalid_arguments_when_flashing_then_named_errors() {
    let comps = [Component {
        tc: 190.6_f64,
        pc: 4.6e6,
        omega: 0.011,
    }];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let good_cp = IdealGasCp {
        coefficients: &[30.0],
        t_ref: 300.0,
        p_ref: 1e5,
        h_ref: 0.0,
        s_ref: 0.0,
    };
    let good = EnergyFlashInput {
        p: 1e5,
        target: 0.0,
        t_min: 250.0,
        t_max: 400.0,
    };
    for solve in [ph_flash, ps_flash] {
        let check =
            |cp: &[IdealGasCp<'_, f64>], input, z: &[f64], lengths: [usize; 3], expected| {
                let result = solve(
                    &mix,
                    z,
                    cp,
                    input,
                    &mut vec![0.0; lengths[0]],
                    &mut vec![0.0; lengths[1]],
                    &mut vec![0.0; lengths[2]],
                );
                assert!(
                    matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected),
                    "{expected}: {result:?}"
                );
            };
        check(&[], good, &[1.0], [6, 1, 1], "ideal");
        for z in [&[][..], &[0.0], &[-1.0], &[f64::NAN], &[f64::INFINITY]] {
            check(&[good_cp], good, z, [6, 1, 1], "z");
        }
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            check(
                &[good_cp],
                EnergyFlashInput { p: bad, ..good },
                &[1.0],
                [6, 1, 1],
                "p",
            );
            check(
                &[good_cp],
                EnergyFlashInput { t_min: bad, ..good },
                &[1.0],
                [6, 1, 1],
                "t_min",
            );
            check(
                &[good_cp],
                EnergyFlashInput { t_max: bad, ..good },
                &[1.0],
                [6, 1, 1],
                "t_max",
            );
            check(
                &[IdealGasCp {
                    t_ref: bad,
                    ..good_cp
                }],
                good,
                &[1.0],
                [6, 1, 1],
                "t_ref",
            );
            check(
                &[IdealGasCp {
                    p_ref: bad,
                    ..good_cp
                }],
                good,
                &[1.0],
                [6, 1, 1],
                "p_ref",
            );
        }
        for bad in [f64::NAN, f64::INFINITY] {
            check(
                &[good_cp],
                EnergyFlashInput {
                    target: bad,
                    ..good
                },
                &[1.0],
                [6, 1, 1],
                "target",
            );
            check(
                &[IdealGasCp {
                    h_ref: bad,
                    ..good_cp
                }],
                good,
                &[1.0],
                [6, 1, 1],
                "h_ref",
            );
            check(
                &[IdealGasCp {
                    s_ref: bad,
                    ..good_cp
                }],
                good,
                &[1.0],
                [6, 1, 1],
                "s_ref",
            );
            check(
                &[IdealGasCp {
                    coefficients: &[bad],
                    ..good_cp
                }],
                good,
                &[1.0],
                [6, 1, 1],
                "coefficients",
            );
        }
        check(
            &[IdealGasCp {
                coefficients: &[],
                ..good_cp
            }],
            good,
            &[1.0],
            [6, 1, 1],
            "coefficients",
        );
        check(
            &[good_cp],
            EnergyFlashInput {
                t_max: good.t_min,
                ..good
            },
            &[1.0],
            [6, 1, 1],
            "t_max",
        );
        check(
            &[good_cp],
            EnergyFlashInput {
                t_max: good.t_min - 1.0,
                ..good
            },
            &[1.0],
            [6, 1, 1],
            "t_max",
        );
        for (lengths, name) in [([5, 1, 1], "work"), ([6, 0, 1], "x"), ([6, 1, 0], "y")] {
            check(&[good_cp], good, &[1.0], lengths, name);
        }
    }
}
