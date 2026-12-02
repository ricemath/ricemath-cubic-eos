//! Pure-fluid saturation: independent references and equilibrium properties.
mod common;
use ricemath_cubic_eos::fugacity::{saturation_pressure, saturation_temperature, saturation_z};
use ricemath_cubic_eos::{Component, Family, Float, GAS_CONSTANT, Reduced, pure_a, pure_b};

fn properties<T: Float>() {
    let c = Component { tc: T::from_f64(190.6), pc: T::from_f64(4.6e6), omega: T::from_f64(0.011) };
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for tr in [0.35, 0.7, 0.95, 0.995] {
            let t = c.tc * T::from_f64(tr);
            let p = saturation_pressure(family, &c, t).unwrap();
            let [zl, zv] = saturation_z(family, &c, t).unwrap();
            assert!(zl < zv && p > T::ZERO && p < c.pc);
            let rt = T::from_f64(GAS_CONSTANT) * t;
            let r = Reduced { a: pure_a(family, &c, t).unwrap() * p / (rt * rt), b: pure_b(family, &c).unwrap() * p / rt };
            let phi = |z| ((z - T::ONE) - r.ln_z_minus_b(z)) - (r.a / r.b) * r.log_term(family, z);
            assert!((phi(zl) - phi(zv)).abs() <= T::from_f64(64.0) * T::EPSILON);
            let back = saturation_temperature(family, &c, p).unwrap_or_else(|e| panic!("{family:?} tr={tr} p={p}: {e}"));
            assert!((back - t).abs() <= T::from_f64(128.0) * T::EPSILON * t);
            if tr == 0.7 && matches!(family, Family::Srk | Family::Pr) {
                let estimate = c.pc.to_f64() * 10.0_f64.powf(-1.0 - c.omega.to_f64());
                assert!((p.to_f64() / estimate - 1.0).abs() < 0.1);
            }
        }
    }
}
#[test]
fn equilibrium_f64() { properties::<f64>(); }
#[test]
fn equilibrium_f32() { properties::<f32>(); }
