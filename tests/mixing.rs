//! Tests of the mixing rules of the seed: the replay of every fixture row with the routes O,
//! X and P, and properties (scale of the composition, one component, symmetry).

mod common;

use common::{case, family, index};
use ricemath_cubic_eos::{Error, Float, MIX_WORK, Mixture, mixture_params};

/// The fixture key `mixture_params (family, case, t, code)`: code 0 `a`, 1 `b`, 2 `da/dT`,
/// `3 + i` the work entry `sum_j x_j a_ij` of component `i`.
fn params<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    let p = mixture_params(&mix, &c.x::<T>(), a[2], &mut work)?;
    Ok(match index(a[3].to_f64()) {
        0 => p.a,
        1 => p.b,
        2 => p.da_dt,
        i => work[2 * n + i - 3],
    })
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("mixture_params", params);
    assert_eq!(r.counts(), (515, 11, 504));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("mixture_params", params);
    assert_eq!(r.counts(), (515, 11, 504));
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Route P: a scale of the composition changes nothing (the functions use `x_i / sum(x)`);
/// `sum_i x_i work[2n + i] = a`.
#[test]
fn composition_scale_and_sum() {
    let c = case(4.0);
    let comps = c.comps::<f64>();
    let kij = c.kij::<f64>();
    let mix = Mixture::new(family(2.0), &comps, &kij).unwrap();
    let n = comps.len();
    let x = c.x::<f64>();
    let mut w1 = vec![0.0; MIX_WORK * n];
    let mut w2 = vec![0.0; MIX_WORK * n];
    let p1 = mixture_params(&mix, &x, 250.0, &mut w1).unwrap();
    let scaled: Vec<f64> = x.iter().map(|v| v * 4.0).collect();
    let p2 = mixture_params(&mix, &scaled, 250.0, &mut w2).unwrap();
    assert!(close(p1.a, p2.a, 4.0) && close(p1.b, p2.b, 4.0));
    let total: f64 = x.iter().sum();
    let sum: f64 = (0..n).map(|i| x[i] / total * w1[2 * n + i]).sum();
    assert!(close(sum, p1.a, 8.0));
}

/// Route P: `kij` lowers `a` of a binary when it is positive; the order of the components
/// does not change `a`, `b` and `da/dT`.
#[test]
fn kij_and_order() {
    let c = case(8.0);
    let comps = c.comps::<f64>();
    let kij = c.kij::<f64>();
    let with = Mixture::new(family(1.0), &comps, &kij).unwrap();
    let without = Mixture::new(family(1.0), &comps, &[]).unwrap();
    let mut w = [0.0; 6];
    let x = [0.3, 0.7];
    let a1 = mixture_params(&with, &x, 300.0, &mut w).unwrap();
    let a0 = mixture_params(&without, &x, 300.0, &mut w).unwrap();
    assert!(a1.a < a0.a);
    let swapped = [comps[1], comps[0]];
    let rev = Mixture::new(family(1.0), &swapped, &kij).unwrap();
    let b1 = mixture_params(&rev, &[0.7, 0.3], 300.0, &mut w).unwrap();
    assert!(close(b1.a, a1.a, 8.0) && close(b1.b, a1.b, 8.0));
    assert!(close(b1.da_dt, a1.da_dt, 8.0));
}
