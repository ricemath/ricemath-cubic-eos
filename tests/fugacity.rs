//! Fugacity replay through routes O, X and P, and mixture properties at arbitrary Z.
mod common;

use common::{case, family, index};
use ricemath_cubic_eos::fugacity::ln_phi;
use ricemath_cubic_eos::{Error, Float, MIX_WORK, Mixture, mixture_params};

fn coefficients<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    let mut out = vec![T::ZERO; n];
    ln_phi(&mix, &c.x::<T>(), a[2], a[3], a[4], &mut work, &mut out)?;
    Ok(out[index(a[5].to_f64())])
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("ln_phi", coefficients).counts(),
        (159, 21, 138)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("ln_phi", coefficients).counts(),
        (159, 21, 9)
    );
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * a.abs().max(b.abs())
}

/// Given a mixture and any Z > B, when coefficients are weighted by normalized x,
/// then their sum equals the derivative-form residual Gibbs expression.
#[test]
fn weighted_sum_at_arbitrary_z() {
    for code in [0.0, 1.0, 2.0, 3.0] {
        for id in [2.0, 3.0, 4.0] {
            let c = case(id);
            let comps = c.comps::<f64>();
            let kij = c.kij::<f64>();
            let f = family(code);
            let mix = Mixture::new(f, &comps, &kij).unwrap();
            let x = c.x::<f64>();
            let mut work = vec![0.0; MIX_WORK * comps.len()];
            let params = mixture_params(&mix, &x, 300.0, &mut work).unwrap();
            let r = params.reduced(300.0, 5e6);
            let (d1, d2) = f.deltas::<f64>();
            let mut out = vec![0.0; comps.len()];
            for z in [0.3, 0.9, 2.0] {
                assert!(z > r.b);
                ln_phi(&mix, &x, 300.0, 5e6, z, &mut work, &mut out).unwrap();
                let total: f64 = x.iter().sum();
                let sum: f64 = x.iter().zip(&out).map(|(xi, phi)| xi / total * phi).sum();
                let q = r.b / (z - r.b) - (r.a * z) / ((z + d1 * r.b) * (z + d2 * r.b));
                let expected = q - r.ln_z_minus_b(z) - (r.a / r.b) * r.log_term(f, z);
                assert!(close(sum, expected, 64.0), "family={f:?}, case={id}, z={z}");
            }
        }
    }
}

/// Given low pressure and Z = 1, when coefficients are evaluated, then they tend to zero;
/// given amounts scaled by three, then each coefficient stays within 16 eps relative.
#[test]
fn ideal_gas_and_composition_scale() {
    for code in [0.0, 1.0, 2.0, 3.0] {
        for id in [2.0, 3.0, 4.0] {
            let c = case(id);
            let comps = c.comps::<f64>();
            let kij = c.kij::<f64>();
            let mix = Mixture::new(family(code), &comps, &kij).unwrap();
            let x = c.x::<f64>();
            let scaled: Vec<f64> = x.iter().map(|xi| 3.0 * xi).collect();
            let mut work = vec![0.0; MIX_WORK * comps.len()];
            let mut out = vec![0.0; comps.len()];
            let mut other = out.clone();
            ln_phi(&mix, &x, 300.0, 1.0, 1.0, &mut work, &mut out).unwrap();
            assert!(out.iter().all(|phi| phi.abs() < 1e-4));
            for z in [0.3, 0.9, 2.0] {
                ln_phi(&mix, &x, 300.0, 5e6, z, &mut work, &mut out).unwrap();
                ln_phi(&mix, &scaled, 300.0, 5e6, z, &mut work, &mut other).unwrap();
                assert!(out.iter().zip(&other).all(|(&a, &b)| close(a, b, 16.0)));
            }
        }
    }
}

/// Given one component, when its amount changes, then the coefficient is bit-identical.
#[test]
fn pure_component_amount() {
    let c = case(1.0);
    let comps = c.comps::<f64>();
    for code in [0.0, 1.0, 2.0, 3.0] {
        let mix = Mixture::new(family(code), &comps, &[]).unwrap();
        let mut work = [0.0; MIX_WORK];
        let mut a = [0.0_f64];
        let mut b = [0.0_f64];
        ln_phi(&mix, &[1.0], 300.0, 5e6, 0.9, &mut work, &mut a).unwrap();
        ln_phi(&mix, &[2.0], 300.0, 5e6, 0.9, &mut work, &mut b).unwrap();
        assert_eq!(a[0].to_bits(), b[0].to_bits());
    }
}

/// Given invalid Z or insufficient slices, when evaluated, then the named input fails;
/// simultaneous invalid inputs fail in signature order before the Z > B domain check.
#[test]
fn invalid_inputs_and_check_order() {
    let c = case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(family(2.0), &comps, &[]).unwrap();
    let x = c.x::<f64>();
    let n = comps.len();
    let mut work = vec![0.0; MIX_WORK * n];
    let mut out = vec![0.0; n];
    let r = mixture_params(&mix, &x, 300.0, &mut work)
        .unwrap()
        .reduced(300.0, 5e6);
    for z in [r.b, r.b * 0.5, 0.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            ln_phi(&mix, &x, 300.0, 5e6, z, &mut work, &mut out),
            Err(Error::InvalidInput { name: "z", .. })
        ));
    }
    assert!(matches!(
        ln_phi(&mix, &x, 300.0, 5e6, r.b, &mut work, &mut out[..n - 1]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        ln_phi(
            &mix,
            &x,
            300.0,
            5e6,
            0.9,
            &mut work[..MIX_WORK * n - 1],
            &mut []
        ),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert!(matches!(
        ln_phi(&mix, &[], f64::NAN, 0.0, 0.0, &mut [], &mut []),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        ln_phi(&mix, &x, f64::NAN, 0.0, 0.0, &mut [], &mut []),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        ln_phi(&mix, &x, 300.0, 0.0, 0.0, &mut [], &mut []),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}
