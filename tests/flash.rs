//! Flash replay through routes O, X and P, and equilibrium and balance properties.
mod common;

use common::{case, family, index};
use ricemath_cubic_eos::flash::{FLASH_WORK, FlashPhase, pt_flash};
use ricemath_cubic_eos::fugacity::ln_phi;
use ricemath_cubic_eos::{Error, Float, MIX_WORK, Mixture};

fn flash_value<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; FLASH_WORK * n];
    let mut x = vec![T::ZERO; n];
    let mut y = vec![T::ZERO; n];
    let f = pt_flash(&mix, &c.x::<T>(), a[2], a[3], &mut work, &mut x, &mut y)?;
    Ok(match index(a[4].to_f64()) {
        0 => f.v,
        1 => T::from_f64(match f.phase {
            FlashPhase::Liquid => 0.0,
            FlashPhase::Vapor => 1.0,
            FlashPhase::TwoPhase => 2.0,
            FlashPhase::Single => 3.0,
            _ => panic!("unknown flash phase"),
        }),
        2 => f.z_liquid,
        3 => f.z_vapor,
        i if i < 4 + n => x[i - 4],
        i => y[i - 4 - n],
    })
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("pt_flash", flash_value).counts(),
        (293, 13, 233)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("pt_flash", flash_value).counts(),
        (293, 13, 233)
    );
}

/// Given each PR fixture state of cases 2, 4 and 8, when flashed, then two phases
/// have equal fugacities, conserve feed, normalize, and retain V after feed scaling.
#[test]
fn equilibrium_balance_and_scale() {
    let mut checked = 0;
    for row in common::rows::<f64>().into_iter().filter(|r| {
        r.function == "pt_flash"
            && r.error.is_none()
            && index(r.args[0]) == 2
            && [2, 4, 8].contains(&index(r.args[1]))
            && index(r.args[4]) == 0
    }) {
        let c = case(row.args[1]);
        let comps = c.comps::<f64>();
        let kij = c.kij::<f64>();
        let mix = Mixture::new(family(2.0), &comps, &kij).unwrap();
        let z = c.x::<f64>();
        let n = comps.len();
        let (t, p) = (row.args[2], row.args[3]);
        let mut work = vec![0.0; FLASH_WORK * n];
        let mut x = vec![0.0; n];
        let mut y = vec![0.0; n];
        let f = pt_flash(&mix, &z, t, p, &mut work, &mut x, &mut y).unwrap();
        if f.phase != FlashPhase::TwoPhase {
            continue;
        }
        checked += 1;
        assert!((1..=500).contains(&f.iterations));
        let mut lpl = vec![0.0; n];
        let mut lpv = vec![0.0; n];
        ln_phi(
            &mix,
            &x,
            t,
            p,
            f.z_liquid,
            &mut work[..MIX_WORK * n],
            &mut lpl,
        )
        .unwrap();
        ln_phi(
            &mix,
            &y,
            t,
            p,
            f.z_vapor,
            &mut work[..MIX_WORK * n],
            &mut lpv,
        )
        .unwrap();
        let sum: f64 = z.iter().sum();
        for i in 0..n {
            if z[i] > 0.0 {
                assert!((x[i].ln() + lpl[i] - y[i].ln() - lpv[i]).abs() <= 1e-8);
            }
            let expected = z[i] / sum;
            assert!(
                ((1.0 - f.v) * x[i] + f.v * y[i] - expected).abs()
                    <= 64.0 * f64::EPSILON * expected.abs()
            );
        }
        assert!((x.iter().sum::<f64>() - 1.0).abs() <= 64.0 * f64::EPSILON);
        assert!((y.iter().sum::<f64>() - 1.0).abs() <= 64.0 * f64::EPSILON);
        let scaled: Vec<f64> = z.iter().map(|v| v * 3.0).collect();
        let other = pt_flash(&mix, &scaled, t, p, &mut work, &mut x, &mut y).unwrap();
        assert_eq!(other.phase, f.phase);
        assert!((other.v - f.v).abs() <= 1e-9);
    }
    assert!(checked >= 3);
}

/// Given feed above its dew point, when flashed, then V = 1 and both outputs are
/// normalized feed; given short scratch or outputs, then the named input fails.
#[test]
fn vapor_and_slice_checks() {
    let c = case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(family(2.0), &comps, &[]).unwrap();
    let z = c.x::<f64>();
    let n = comps.len();
    let mut work = vec![0.0; FLASH_WORK * n];
    let mut x = vec![-1.0; n + 1];
    let mut y = vec![-1.0; n + 1];
    let f = pt_flash(&mix, &z, 450.0, 1e5, &mut work, &mut x, &mut y).unwrap();
    assert_eq!(f.phase, FlashPhase::Vapor);
    assert_eq!(f.v.to_bits(), 1.0_f64.to_bits());
    assert_eq!(f.z_liquid.to_bits(), f.z_vapor.to_bits());
    let sum: f64 = z.iter().sum();
    for i in 0..n {
        assert_eq!(x[i].to_bits(), (z[i] / sum).to_bits());
        assert_eq!(x[i].to_bits(), y[i].to_bits());
    }
    assert_eq!(x[n].to_bits(), (-1.0_f64).to_bits());
    assert_eq!(y[n].to_bits(), (-1.0_f64).to_bits());
    assert!(matches!(
        pt_flash(
            &mix,
            &z,
            450.0,
            1e5,
            &mut work[..FLASH_WORK * n - 1],
            &mut x,
            &mut y
        ),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert!(matches!(
        pt_flash(&mix, &z, 450.0, 1e5, &mut work, &mut x[..n - 1], &mut y),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        pt_flash(&mix, &z, 450.0, 1e5, &mut work, &mut x, &mut y[..n - 1]),
        Err(Error::InvalidInput { name: "y", .. })
    ));
}
