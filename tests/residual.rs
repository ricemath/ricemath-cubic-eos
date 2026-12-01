//! Residual properties: fixture replay through routes O, X and P, and phase identities.
mod common;

use common::{case, family};
use ricemath_cubic_eos::residual::{residual_enthalpy, residual_entropy, residual_gibbs};
use ricemath_cubic_eos::{Error, Family, Float, GAS_CONSTANT, MIX_WORK, Mixture, mixture_params};

type Residual<T> = fn(&Mixture<'_, T>, &[T], T, T, T, &mut [T]) -> Result<T, Error>;

fn functions<T: Float>() -> [(&'static str, Residual<T>); 3] {
    [
        ("residual_enthalpy", residual_enthalpy::<T>),
        ("residual_entropy", residual_entropy::<T>),
        ("residual_gibbs", residual_gibbs::<T>),
    ]
}

fn replay_all<T: Float>() {
    for (name, function) in functions::<T>() {
        let r = common::replay::<T, _>(name, |a| {
            let c = case(a[1].to_f64());
            let comps = c.comps::<T>();
            let kij = c.kij::<T>();
            let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
            let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
            function(&mix, &c.x::<T>(), a[2], a[3], a[4], &mut work)
        });
        assert_eq!(r.counts(), (85, 17, 68), "{name}");
    }
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Given valid phases, when computing all departures, then g = h - T s and scaling x
/// by three preserves each property. For van der Waals, s = R ln(Z - B).
#[test]
fn phase_identities_and_composition_scale() {
    for code in [2.0, 4.0] {
        let c = case(code);
        let comps = c.comps::<f64>();
        let kij = c.kij::<f64>();
        let x = c.x::<f64>();
        let scaled: Vec<f64> = x.iter().map(|v| v * 3.0).collect();
        let mut work = vec![0.0; MIX_WORK * comps.len()];
        for f in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
            let mix = Mixture::new(f, &comps, &kij).unwrap();
            for (t, p) in [(250.0, 2e6), (400.0, 1e7)] {
                let r = mixture_params(&mix, &x, t, &mut work)
                    .unwrap()
                    .reduced(t, p);
                for z in [0.2, 0.8, 1.5] {
                    if z <= r.b {
                        continue;
                    }
                    let h = residual_enthalpy(&mix, &x, t, p, z, &mut work).unwrap();
                    let s = residual_entropy(&mix, &x, t, p, z, &mut work).unwrap();
                    let g = residual_gibbs(&mix, &x, t, p, z, &mut work).unwrap();
                    assert!(
                        (g - (h - t * s)).abs() <= 64.0 * f64::EPSILON * h.abs().max((t * s).abs())
                    );
                    if f == Family::VanDerWaals {
                        assert!(close(s, GAS_CONSTANT * libm::log(z - r.b), 16.0));
                    }
                    for ((name, function), value) in functions::<f64>().into_iter().zip([h, s, g]) {
                        let other = function(&mix, &scaled, t, p, z, &mut work).unwrap();
                        assert!(close(other, value, 16.0), "{name} {f:?} {code} {t} {z}");
                    }
                }
            }
        }
    }
}

/// Given low pressure, when Z = 1, then all departures approach zero.
#[test]
fn ideal_gas_limit() {
    for code in [2.0, 4.0] {
        let c = case(code);
        let comps = c.comps::<f64>();
        let kij = c.kij::<f64>();
        let x = c.x::<f64>();
        let mut work = vec![0.0; MIX_WORK * comps.len()];
        for f in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
            let mix = Mixture::new(f, &comps, &kij).unwrap();
            for t in [250.0, 400.0] {
                for (name, function) in functions::<f64>() {
                    let value = function(&mix, &x, t, 1.0, 1.0, &mut work).unwrap();
                    assert!(value.abs() < 1e-3, "{name} {f:?} {code} {t}: {value}");
                }
            }
        }
    }
}

/// Given invalid inputs, when computing departures, then the first invalid argument is
/// reported in signature order, and Z at or below B is rejected.
#[test]
fn input_checks_and_order() {
    let c = case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let x = c.x::<f64>();
    let mut work = vec![0.0; MIX_WORK * comps.len()];
    let b = mixture_params(&mix, &x, 250.0, &mut work)
        .unwrap()
        .reduced(250.0, 2e6)
        .b;
    for (_, function) in functions::<f64>() {
        for z in [0.0, b * 0.5, b, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                function(&mix, &x, 250.0, 2e6, z, &mut work),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
        for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                function(&mix, &x, t, 2e6, 1.0, &mut work),
                Err(Error::InvalidInput { name: "t", .. })
            ));
        }
        for (fractions, t, p, z, name) in [
            (&[][..], 0.0, 0.0, 0.0, "x"),
            (&x[..], 0.0, 0.0, 0.0, "t"),
            (&x[..], 250.0, 0.0, 0.0, "p"),
            (&x[..], 250.0, 2e6, 0.0, "z"),
            (&x[..], 250.0, 2e6, 1.0, "work"),
        ] {
            assert!(matches!(function(&mix, fractions, t, p, z, &mut []),
                Err(Error::InvalidInput { name: actual, .. }) if actual == name));
        }
    }
}
