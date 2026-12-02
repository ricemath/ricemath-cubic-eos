//! Tests of the Wilson flash estimate and its phase compositions.
use ricemath_cubic_eos::wilson::{wilson_flash, wilson_vapor_fraction};
use ricemath_cubic_eos::{Component, Float};

fn replay<T: Float>(text: &str) {
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let parse = |s: &str| s.parse::<f64>().unwrap();
        let case = fields[0].parse::<usize>().unwrap();
        let (tc, pc, om) = match case {
            1 => (190.564, 4.5992e6, 0.01142),
            2 => (369.89, 4.2512e6, 0.1521),
            3 => (647.096, 2.2064e7, 0.3443),
            _ => (305.32, 4.872e6, 0.225),
        };
        let comps = [Component { tc: T::from_f64(tc), pc: T::from_f64(pc), omega: T::from_f64(om) }];
        let z = [T::ONE];
        let mut k = [T::ZERO]; let mut x = [T::ZERO]; let mut y = [T::ZERO];
        let v = wilson_flash(&comps, &z, T::from_f64(parse(fields[1])), T::from_f64(parse(fields[2])), &mut k, &mut x, &mut y).unwrap();
        let want = parse(fields[3]);
        assert!((v.to_f64() - want).abs() <= 2e-5 * want.abs().max(1.0));
        assert!((x[0].to_f64() - parse(fields[5])).abs() < 1e-5);
        assert!((y[0].to_f64() - parse(fields[6])).abs() < 1e-5);
        let mut kout = [T::ZERO];
        assert!((wilson_vapor_fraction(&comps, &z, T::from_f64(parse(fields[1])), T::from_f64(parse(fields[2])), &mut kout).unwrap().to_f64() - v.to_f64()).abs() < T::EPSILON.to_f64());
    }
}
#[test] fn replay_f64() { replay::<f64>(include_str!("data/wilson_flash.tsv")); }
#[test] fn replay_f32() { replay::<f32>(include_str!("data/wilson_flash_f32.tsv")); }
