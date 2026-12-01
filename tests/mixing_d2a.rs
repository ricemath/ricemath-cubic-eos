//! Tests of the second temperature derivative of the mixture parameter.

use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
use ricemath_cubic_eos::{Component, Error, Family, Float, MIX_WORK, Mixture, mixture_params};

fn data<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        include_str!("data/mixing_d2a.tsv")
    } else {
        include_str!("data/mixing_d2a_f32.tsv")
    }
}

fn replay<T: Float>() {
    let text = data::<T>();
    let mut values = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 7);
        if fields[0] == "error" {
            errors += 1;
            let cid: usize = fields[2].parse().unwrap();
            let comps = components(cid)
                .iter()
                .map(|c| Component {
                    tc: T::from_f64(c.tc),
                    pc: T::from_f64(c.pc),
                    omega: T::from_f64(c.omega),
                })
                .collect::<Vec<_>>();
            let interactions = kij(cid).iter().map(|&v| T::from_f64(v)).collect::<Vec<_>>();
            let result = match Mixture::new(family(fields[1]), &comps, &interactions) {
                Err(error) => Err(error),
                Ok(mix) => {
                    let x = fractions(cid)
                        .iter()
                        .map(|&v| T::from_f64(v))
                        .collect::<Vec<_>>();
                    let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
                    mixture_d2a_dt2(&mix, &x, T::from_f64(fields[3].parse().unwrap()), &mut work)
                }
            };
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == fields[4].split(':').nth(1).unwrap())
            );
            continue;
        }
        values += 1;
        let fam = family(fields[1]);
        let cid: usize = fields[2].parse().unwrap();
        let temp = T::from_f64(fields[3].parse().unwrap());
        let expected: f64 = fields[4].parse().unwrap();
        let scale: f64 = fields[5].parse().unwrap();
        let k: f64 = fields[6].parse().unwrap();
        let comps = components(cid)
            .iter()
            .map(|c| Component {
                tc: T::from_f64(c.tc),
                pc: T::from_f64(c.pc),
                omega: T::from_f64(c.omega),
            })
            .collect::<Vec<_>>();
        let interactions = kij(cid).iter().map(|&v| T::from_f64(v)).collect::<Vec<_>>();
        let mix = Mixture::new(fam, &comps, &interactions).unwrap();
        let x = fractions(cid)
            .iter()
            .map(|&v| T::from_f64(v))
            .collect::<Vec<_>>();
        let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
        let got = mixture_d2a_dt2(&mix, &x, temp, &mut work).unwrap().to_f64();
        assert!(
            (got - expected).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {got}"
        );
    }
    assert_eq!(values, 160);
    assert_eq!(errors, 5);
}

fn family(code: &str) -> Family {
    match code.parse::<usize>().unwrap() {
        0 => Family::VanDerWaals,
        1 => Family::Srk,
        2 => Family::Pr,
        3 => Family::Pr78,
        _ => unreachable!(),
    }
}

fn components(code: usize) -> Vec<Component<f64>> {
    use crate::common::case;
    let c = case(code as f64);
    c.comps()
}

fn fractions(code: usize) -> Vec<f64> {
    use crate::common::case;
    case(code as f64).x()
}

fn kij(code: usize) -> Vec<f64> {
    use crate::common::case;
    case(code as f64).kij()
}

mod common;

#[test]
fn derivative_is_finite_and_checks_work() {
    let components = [Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.01142,
    }];
    let mix = Mixture::new(Family::Pr, &components, &[]).unwrap();
    assert!(
        mixture_d2a_dt2(&mix, &[1.0], 250.0, &mut [0.0; 3])
            .unwrap()
            .is_finite()
    );
    assert!(matches!(
        mixture_d2a_dt2(&mix, &[1.0], 250.0, &mut []),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn route_o_f64() {
    replay::<f64>();
}

#[test]
fn route_o_f32() {
    replay::<f32>();
}

#[test]
fn route_x_central_difference_and_properties() {
    let comps = [
        Component {
            tc: 190.564_f64,
            pc: 4.5992e6,
            omega: 0.01142,
        },
        Component {
            tc: 369.89,
            pc: 4.2512e6,
            omega: 0.1521,
        },
    ];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let x = [0.4, 0.6];
    let t = 300.0;
    let h = 0.01;
    let mut w = [0.0; 6];
    let second = mixture_d2a_dt2(&mix, &x, t, &mut w).unwrap();
    let before = mixture_params(&mix, &x, t - h, &mut w).unwrap().da_dt;
    let after = mixture_params(&mix, &x, t + h, &mut w).unwrap().da_dt;
    assert!((second - (after - before) / (2.0 * h)).abs() < 1.0e-9);
    let scaled = mixture_d2a_dt2(&mix, &[4.0 * x[0], 4.0 * x[1]], t, &mut w).unwrap();
    assert!((second - scaled).abs() < 1.0e-12);
    let vdw = Mixture::new(Family::VanDerWaals, &comps, &[]).unwrap();
    assert_eq!(mixture_d2a_dt2(&vdw, &x, t, &mut w).unwrap(), 0.0);
}
