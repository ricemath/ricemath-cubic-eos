//! Tests that kill mutants of `src/fugacity.rs` (row 5): saturation sweeps and stability.
use ricemath_cubic_eos::fugacity::{saturation_pressure, saturation_temperature, saturation_z};
use ricemath_cubic_eos::{Component, Family, Float, GAS_CONSTANT, Reduced, pure_a, pure_b};

const FAMILIES: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];

/// Returns `phi(Z_L) - phi(Z_V)` at pressure `p`, relative to `1 + |phi(Z_L)|`.
fn gap<T: Float>(family: Family, c: &Component<T>, t: T, p: T) -> T {
    let [zl, zv] = saturation_z(family, c, t).unwrap();
    assert!(zl < zv, "{family:?} t={t}: no two phases");
    let rt = T::from_f64(GAS_CONSTANT) * t;
    let r = Reduced {
        a: pure_a(family, c, t).unwrap() * p / (rt * rt),
        b: pure_b(family, c).unwrap() * p / rt,
    };
    let phi = |z| ((z - T::ONE) - r.ln_z_minus_b(z)) - (r.a / r.b) * r.log_term(family, z);
    (phi(zl) - phi(zv)).abs() / (T::ONE + phi(zl).abs())
}

fn sweep<T: Float>() -> Vec<String> {
    let mut log = Vec::new();
    for omega in [-0.3, 0.011, 0.5, 1.2] {
        let c = Component {
            tc: T::from_f64(190.6),
            pc: T::from_f64(4.6e6),
            omega: T::from_f64(omega),
        };
        for family in FAMILIES {
            for tr in [0.01, 0.03, 0.08, 0.2, 0.5, 0.8, 0.97, 0.999, 0.999_999] {
                let t = c.tc * T::from_f64(tr);
                match saturation_pressure(family, &c, t) {
                    Ok(p) => {
                        let g = gap(family, &c, t, p) / T::EPSILON;
                        let back = saturation_temperature(family, &c, p).map(|b| b / t);
                        log.push(format!("{omega} {family:?} {tr}: p={p} gap={g} back={back:?}"));
                    }
                    Err(e) => log.push(format!("{omega} {family:?} {tr}: ERR {e}")),
                }
            }
        }
    }
    log
}

#[test]
fn explore() {
    for l in sweep::<f64>().iter().chain(&sweep::<f32>()) {
        println!("{l}");
    }
    panic!("explore");
}
