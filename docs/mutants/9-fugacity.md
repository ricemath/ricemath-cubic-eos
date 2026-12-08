//! Temporary probe, removed before the end of the row.
use ricemath_cubic_eos::fugacity::*;
use ricemath_cubic_eos::{Component, Family, Float, Mixture};
const F: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];
fn c<T: Float>(a: f64, b: f64, w: f64) -> Component<T> { Component { tc: T::from_f64(a), pc: T::from_f64(b), omega: T::from_f64(w) } }
fn pure<T: Float>(tag: &str, tcs: &[f64], pcs: &[f64]) {
    for (fi, f) in F.into_iter().enumerate() {
        for &tc in tcs { for &pc in pcs { for w in [-0.9, -0.5, -0.2, 0.0, 0.011, 0.2, 0.5, 1.2, 2.0, 3.0] {
            let k = c::<T>(tc, pc, w);
            for tr in [0.005,0.01,0.02,0.04,0.08,0.1,0.12,0.2,0.3,0.5,0.7,0.9,0.95,0.99,0.999,0.9999,0.99999,0.999999,0.9999999] {
                println!("P {tag} {fi} {tc} {pc} {w} {tr} {:?}", saturation_pressure(f, &k, k.tc * T::from_f64(tr)));
            }
            for pr in [1e-300,1e-100,1e-37,1e-30,1e-20,1e-12,1e-8,1e-5,1e-3,0.03,0.2,0.5,0.8,0.95,0.99,0.999,0.99999,0.9999999] {
                println!("T {tag} {fi} {tc} {pc} {w} {pr} {:?}", saturation_temperature(f, &k, k.pc * T::from_f64(pr)));
            }
        }}}
    }
}
fn mixes<T: Float>(tag: &str) {
    let sets = [[(190.6,4.6e6,0.011),(305.3,4.9e6,0.1)], [(190.6,4.6e6,0.011),(507.6,3.0e6,0.3)], [(304.1,7.4e6,0.22),(305.3,4.9e6,0.1)], [(300.0,4e6,0.1),(300.0,4e6,0.1)]];
    for (fi, f) in F.into_iter().enumerate() {
        for (si, s) in sets.iter().enumerate() {
            let cs = s.map(|v| c::<T>(v.0, v.1, v.2));
            for kij in [0.0, 0.1, 0.5] {
                let k = [T::ZERO, T::from_f64(kij), T::from_f64(kij), T::ZERO];
                let m = Mixture::new(f, &cs, &k).unwrap();
                for x in [0.001, 0.05, 0.3, 0.5, 0.8, 0.999] {
                    let z = [T::from_f64(x), T::from_f64(1.0 - x)];
                    for t in [100.0, 150.0, 180.0, 200.0, 230.0, 270.0, 290.0, 300.0, 350.0] {
                        let t = T::from_f64(t);
                        let mut w = [T::ZERO; 40];
                        let mut o = [T::ZERO; 2];
                        let r = bubble_pressure(&m, &z, t, &mut w, &mut o);
                        println!("B {tag} {fi} {si} {kij} {x} {t} {r:?} {:?}", r.is_ok().then_some(o));
                        let r = dew_pressure(&m, &z, t, &mut w, &mut o);
                        println!("D {tag} {fi} {si} {kij} {x} {t} {r:?} {:?}", r.is_ok().then_some(o));
                        for p in [1e4, 1e6, 3e6, 6e6, 2e7] {
                            let r = stability_test(&m, &z, t, T::from_f64(p), &mut w, &mut o);
                            println!("S {tag} {fi} {si} {kij} {x} {t} {p} {r:?} {:?}", r.is_ok().then_some(o));
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn probe() {
    pure::<f64>("d", &[190.6, 1e-150, 1e150], &[4.6e6, 1e-300, 1e-318, 1e300]);
    pure::<f32>("s", &[190.6, 1e-18, 1e18], &[4.6e6, 1e-36, 1e-44, 1e36]);
    mixes::<f64>("d");
    mixes::<f32>("s");
}
