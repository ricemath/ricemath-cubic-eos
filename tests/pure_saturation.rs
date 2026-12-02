//! Pure-fluid saturation: independent references and equilibrium properties.
mod common;
use ricemath_cubic_eos::fugacity::{saturation_pressure, saturation_temperature, saturation_z};
use ricemath_cubic_eos::{Component, Family, Float, GAS_CONSTANT, Reduced, pure_a, pure_b};

fn properties<T: Float>() {
    let c = Component {
        tc: T::from_f64(190.6),
        pc: T::from_f64(4.6e6),
        omega: T::from_f64(0.011),
    };
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for (index, tr) in [0.35, 0.7, 0.95, 0.995].into_iter().enumerate() {
            let t = c.tc * T::from_f64(tr);
            let p = saturation_pressure(family, &c, t).unwrap();
            let [zl, zv] = saturation_z(family, &c, t).unwrap();
            assert!(zl < zv && p > T::ZERO && p < c.pc);
            let rt = T::from_f64(GAS_CONSTANT) * t;
            let r = Reduced {
                a: pure_a(family, &c, t).unwrap() * p / (rt * rt),
                b: pure_b(family, &c).unwrap() * p / rt,
            };
            let phi = |z| ((z - T::ONE) - r.ln_z_minus_b(z)) - (r.a / r.b) * r.log_term(family, z);
            assert!((phi(zl) - phi(zv)).abs() <= T::from_f64(64.0) * T::EPSILON);
            let back = saturation_temperature(family, &c, p)
                .unwrap_or_else(|e| panic!("{family:?} tr={tr} p={p}: {e}"));
            assert!((back - t).abs() <= T::from_f64(128.0) * T::EPSILON * t);
            if index == 1 && matches!(family, Family::Srk | Family::Pr) {
                let estimate = c.pc.to_f64() * 10.0_f64.powf(-1.0 - c.omega.to_f64());
                assert!((p.to_f64() / estimate - 1.0).abs() < 0.1);
            }
        }
    }
}
#[test]
fn equilibrium_f64() {
    properties::<f64>();
}
#[test]
fn equilibrium_f32() {
    properties::<f32>();
}

fn replay<T: Float>(text: &str) {
    // Keep the shared fixture replay and its negative self-checks exercised.
    assert_eq!(
        common::replay::<T, _>("wilson_pressure", |a| {
            ricemath_cubic_eos::wilson::wilson_pressure(
                &Component {
                    tc: a[0],
                    pc: a[1],
                    omega: a[2],
                },
                a[3],
            )
        })
        .counts(),
        (54, 18, 36)
    );
    let mut count = [0; 3];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let v: Vec<_> = line.split('\t').collect();
        assert_eq!(v.len(), 12);
        let c = Component {
            tc: T::from_f64(v[2].parse().unwrap()),
            pc: T::from_f64(v[3].parse().unwrap()),
            omega: T::from_f64(v[4].parse().unwrap()),
        };
        let family = common::family(v[1].parse().unwrap());
        let arg = T::from_f64(v[5].parse().unwrap());
        let (i, result) = match v[0] {
            "saturation_pressure" => (0, saturation_pressure(family, &c, arg)),
            "saturation_temperature" => (1, saturation_temperature(family, &c, arg)),
            "saturation_z" => (
                2,
                saturation_z(family, &c, arg).map(|z| z[v[6].parse::<usize>().unwrap()]),
            ),
            other => panic!("unknown function {other}"),
        };
        count[i] += 1;
        if v[7] == "-" {
            let got = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            let o: f64 = v[8].parse().unwrap();
            let scale: f64 = v[9].parse().unwrap();
            let k: f64 = v[10].parse().unwrap();
            let x: f64 = v[11].parse().unwrap();
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(k >= 16.0 && k.log2().fract() == 0.0);
            assert!((got - o).abs() <= bound, "{line}: got {got}, bound {bound}");
            assert!((x - o).abs() <= 1e-9 * o.abs());
            assert!((got - x).abs() <= bound + (x - o).abs());
        } else {
            match result.unwrap_err() {
                ricemath_cubic_eos::Error::InvalidInput { name, .. } => {
                    assert_eq!(v[7], format!("InvalidInput:{name}"));
                }
                ricemath_cubic_eos::Error::NoValue { .. } => assert_eq!(v[7], "NoValue"),
                other => panic!("unexpected {other}"),
            }
        }
    }
    assert_eq!(count, [133, 133, 253]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/pure_saturation.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/pure_saturation_f32.tsv"));
}
