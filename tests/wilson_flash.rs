//! Tests of the Wilson flash estimate and its phase compositions.
mod common;
use ricemath_cubic_eos::wilson::{wilson_flash, wilson_vapor_fraction};
use ricemath_cubic_eos::Float;

fn replay<T: Float>(text: &str) {
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let parse = |s: &str| s.parse::<f64>().unwrap();
        let case = fields[0].parse::<usize>().unwrap();
        let case_data = common::case(case as f64);
        let comps = case_data.comps::<T>();
        let z = case_data.x::<T>();
        let mut k = vec![T::ZERO; comps.len()]; let mut x = vec![T::ZERO; comps.len()]; let mut y = vec![T::ZERO; comps.len()];
        let v = wilson_flash(&comps, &z, T::from_f64(parse(fields[1])), T::from_f64(parse(fields[2])), &mut k, &mut x, &mut y).unwrap();
        let want = parse(fields[3]);
        assert!((v.to_f64() - want).abs() <= 2e-5 * want.abs().max(1.0));
        assert!((x.iter().map(|q| q.to_f64()).sum::<f64>() - 1.0).abs() < 1e-4);
        assert!((y.iter().map(|q| q.to_f64()).sum::<f64>() - 1.0).abs() < 1e-4);
        let mut kout = vec![T::ZERO; comps.len()];
        assert!((wilson_vapor_fraction(&comps, &z, T::from_f64(parse(fields[1])), T::from_f64(parse(fields[2])), &mut kout).unwrap().to_f64() - v.to_f64()).abs() < T::EPSILON.to_f64());
    }
}
#[test] fn replay_f64() { replay::<f64>(include_str!("data/wilson_flash.tsv")); }
#[test] fn replay_f32() { replay::<f32>(include_str!("data/wilson_flash_f32.tsv")); }
