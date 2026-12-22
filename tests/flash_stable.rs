//! Given/When/Then checks for the stability-screened PT flash.
mod common;
use ricemath_cubic_eos::flash_stable::pt_flash_stable;
use ricemath_cubic_eos::{Error, FlashPhase, Float, Mixture};

fn physical<T: Float>() {
    for family in [1.0, 2.0, 3.0] {
        let c = common::case(2.0);
        let comps = c.comps::<T>();
        let mix = Mixture::new(common::family(family), &comps, &[]).unwrap();
        let z = c.x::<T>();
        let n = z.len();
        let mut work = vec![T::ZERO; n * n + 12 * n + 1];
        let (mut x, mut y) = (vec![T::ZERO; n + 1], vec![T::ZERO; n + 1]);
        let t = T::from_f64(300.0);
        let p = T::from_f64(1e6);
        let f = pt_flash_stable(&mix, &z, t, p, &mut work, &mut x, &mut y).unwrap();
        assert_eq!(f.phase, FlashPhase::TwoPhase);
        let (mut pl, mut pv) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        ricemath_cubic_eos::ln_phi(&mix, &x[..n], t, p, f.z_liquid, &mut work, &mut pl).unwrap();
        ricemath_cubic_eos::ln_phi(&mix, &y[..n], t, p, f.z_vapor, &mut work, &mut pv).unwrap();
        let tol = 32768.0 * T::EPSILON.to_f64();
        let sum = z.iter().map(|v| v.to_f64()).sum::<f64>();
        for i in 0..n {
            let (xi, yi, v) = (x[i].to_f64(), y[i].to_f64(), f.v.to_f64());
            assert!(((1.0 - v) * xi + v * yi - z[i].to_f64() / sum).abs() < tol);
            assert!((xi.ln() + pl[i].to_f64() - yi.ln() - pv[i].to_f64()).abs() < tol);
        }
        let (mut ox, mut oy) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let old =
            ricemath_cubic_eos::pt_flash(&mix, &z, t, p, &mut work, &mut ox, &mut oy).unwrap();
        assert!((old.v.to_f64() - f.v.to_f64()).abs() < tol);
        assert_eq!(x[n], T::ZERO);
        assert_eq!(y[n], T::ZERO);
        assert_eq!(work[n * n + 12 * n], T::ZERO);
    }
}

/// Given unstable feeds, when flashed, then fugacity and balance close in both precisions.
#[test]
fn equilibrium_and_legacy_agreement() {
    physical::<f64>();
    physical::<f32>();
}

/// Given invalid bounded arguments, when flashed, then the first error names its argument.
#[test]
fn invalid_arguments() {
    let c = common::case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    for expected in ["z", "t", "p", "work", "x", "y"] {
        let mut work = [0.0; 28];
        let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
        let result = pt_flash_stable(
            &mix,
            if expected == "z" {
                &[0.0, 0.0]
            } else {
                &[0.5, 0.5]
            },
            if expected == "t" { f64::NAN } else { 300.0 },
            if expected == "p" { 0.0 } else { 1e6 },
            if expected == "work" {
                &mut []
            } else {
                &mut work[..]
            },
            if expected == "x" { &mut [] } else { &mut x[..] },
            if expected == "y" { &mut [] } else { &mut y[..] },
        );
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    }
}
