//! Tests that kill mutants of `src/fugacity.rs` (row 5): saturation sweeps and trivial stability.
use ricemath_cubic_eos::fugacity::{
    saturation_pressure, saturation_temperature, saturation_z, stability_test,
};
use ricemath_cubic_eos::{
    Component, Family, Float, GAS_CONSTANT, Mixture, Reduced, pure_a, pure_b,
};

const FAMILIES: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];

/// Returns `|phi(Z_L) - phi(Z_V)| / (1 + |phi(Z_L)|)` in units of epsilon at pressure `p`.
fn gap<T: Float>(family: Family, c: &Component<T>, t: T, p: T) -> T {
    let [zl, zv] = saturation_z(family, c, t).unwrap();
    assert!(zl < zv, "{family:?} t={t}: no two phases");
    let rt = T::from_f64(GAS_CONSTANT) * t;
    let r = Reduced {
        a: pure_a(family, c, t).unwrap() * p / (rt * rt),
        b: pure_b(family, c).unwrap() * p / rt,
    };
    let phi = |z| ((z - T::ONE) - r.ln_z_minus_b(z)) - (r.a / r.b) * r.log_term(family, z);
    (phi(zl) - phi(zv)).abs() / (T::ONE + phi(zl).abs()) / T::EPSILON
}

fn component<T: Float>(omega: f64) -> Component<T> {
    Component {
        tc: T::from_f64(190.6),
        pc: T::from_f64(4.6e6),
        omega: T::from_f64(omega),
    }
}

/// Checks equal fugacity and the round trip over a grid; returns the failures.
fn sweep<T: Float>(trs: &[f64], round_trip: f64) -> Vec<String> {
    let mut fails = Vec::new();
    for omega in [-0.3, 0.011, 0.5, 1.2] {
        let c = component::<T>(omega);
        for family in FAMILIES {
            let mut last = T::ZERO;
            for &tr in trs {
                let t = c.tc * T::from_f64(tr);
                let p = match saturation_pressure(family, &c, t) {
                    Ok(p) => p,
                    Err(e) => {
                        fails.push(format!("{omega} {family:?} {tr}: {e}"));
                        continue;
                    }
                };
                let g = gap(family, &c, t, p);
                let back = saturation_temperature(family, &c, p).map(|b| (b / t).to_f64() - 1.0);
                let ok_back = back.as_ref().is_ok_and(|d| d.abs() <= round_trip);
                if g > T::from_f64(128.0) || !ok_back || p <= last || p >= c.pc {
                    fails.push(format!(
                        "{omega} {family:?} {tr}: p={p} gap={g} back={back:?}"
                    ));
                }
                last = p;
            }
        }
    }
    fails
}

/// Given four families and four omegas, when `t` sweeps 0.08 to 0.999 of `tc` in f64,
/// then `p` rises, the fugacities are equal within 128 eps and `t` comes back within 1e-13.
#[test]
fn saturation_sweep_f64() {
    let fails = sweep::<f64>(&[0.08, 0.2, 0.5, 0.8, 0.97, 0.999], 1e-13);
    assert!(fails.is_empty(), "{fails:#?}");
}

/// Given the same grid in f32 from 0.5 of `tc`, then the same checks hold with a 1e-5 round trip.
#[test]
fn saturation_sweep_f32() {
    let fails = sweep::<f32>(&[0.5, 0.8, 0.97, 0.999], 1e-5);
    assert!(fails.is_empty(), "{fails:#?}");
}

/// Given van der Waals (alpha has no omega) and `omega` -1, when the start estimate is `tc / inf = 0` (outside `(0, tc)`), then the guard
/// start `tc / 2` still gives the temperature of the forward pressure.
#[test]
fn saturation_temperature_guarded_start() {
    for family in [Family::VanDerWaals] {
        for omega in [-1.0] {
            let c = component::<f64>(omega);
            for tr in [0.5, 0.8, 0.95] {
                let t = c.tc * tr;
                let p = saturation_pressure(family, &c, t)
                    .unwrap_or_else(|e| panic!("{family:?} {omega} {tr}: {e}"));
                let back = saturation_temperature(family, &c, p).unwrap();
                assert!(
                    (back / t - 1.0).abs() < 1e-12,
                    "{family:?} {omega} {tr}: {back}"
                );
            }
        }
    }
}

/// Given hot, low-pressure mixtures of three synthetic components and unnormalized feeds,
/// when tested, then the result is exactly zero and `out` is exactly the normalized feed.
#[test]
fn stable_three_component_feeds_are_exactly_trivial() {
    let comps = [component::<f64>(0.011), component(0.2), component(0.6)];
    let comps = [
        comps[0],
        Component {
            tc: 305.3,
            ..comps[1]
        },
        Component {
            tc: 507.6,
            pc: 3.0e6,
            ..comps[2]
        },
    ];
    for family in FAMILIES {
        let mix = Mixture::new(family, &comps, &[]).unwrap();
        for (t, p) in [(800.0, 1e5), (600.0, 5e4), (1200.0, 1e6), (700.0, 2e5)] {
            for z in [[3.0, 2.0, 1.0], [0.7, 2.9, 0.4], [1.0, 1.0, 5.0]] {
                let mut out = [0.0; 3];
                let r = stability_test(&mix, &z, t, p, &mut [0.0; 18], &mut out).unwrap();
                assert_eq!(r.to_bits(), 0.0_f64.to_bits(), "{family:?} {t} {p} {z:?}");
                let sz: f64 = z.iter().sum();
                for (o, zi) in out.iter().zip(z) {
                    assert_eq!(o.to_bits(), (zi / sz).to_bits());
                }
            }
        }
    }
}
