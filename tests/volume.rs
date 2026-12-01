//! Tests of the pressure and the volume translation: replay of every fixture row (routes O,
//! X and P) and the route P properties of `spec/volume.yaml`.

mod common;

use common::{case, family};
use ricemath_cubic_eos::volume::{ln_phi_shift, pressure, translated_volume};
use ricemath_cubic_eos::{Error, Family, Float, GAS_CONSTANT, MIX_WORK, Mixture, mixture_params};

/// `pressure (family, case, t, v)` over the feed of the case.
fn pressure_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    pressure(&mix, &c.x::<T>(), a[2], a[3], &mut work)
}

/// `translated_volume (case, v)` with the case fields `x` and `c`.
fn translated_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(a[0].to_f64());
    translated_volume(&c.x::<T>(), &c.c::<T>(), a[1])
}

/// `ln_phi_shift (c, t, p)`.
fn shift_row<T: Float>(a: &[T]) -> Result<T, Error> {
    ln_phi_shift(a[0], a[1], a[2])
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("pressure", pressure_row).counts(),
        (200, 12, 188)
    );
    assert_eq!(
        common::replay::<f64, _>("translated_volume", translated_row).counts(),
        (13, 5, 8)
    );
    assert_eq!(
        common::replay::<f64, _>("ln_phi_shift", shift_row).counts(),
        (25, 13, 12)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("pressure", pressure_row).counts(),
        (200, 12, 188)
    );
    assert_eq!(
        common::replay::<f32, _>("translated_volume", translated_row).counts(),
        (13, 5, 8)
    );
    assert_eq!(
        common::replay::<f32, _>("ln_phi_shift", shift_row).counts(),
        (25, 13, 12)
    );
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Case 2 as a Peng-Robinson mixture. `body` receives the mixture, its feed and work.
fn with_case2(body: impl FnOnce(&Mixture<'_, f64>, &[f64], &mut [f64])) {
    let c = case(2.0);
    let comps = c.comps::<f64>();
    let kij = c.kij::<f64>();
    let x = c.x::<f64>();
    let mix = Mixture::new(Family::Pr, &comps, &kij).unwrap();
    let mut work = vec![0.0; MIX_WORK * comps.len()];
    body(&mix, &x, &mut work);
}

/// Route P: at `v = 1e3` m^3/mol the pressure of case 2 at 300 K is `R T / v`.
#[test]
fn ideal_gas_pressure_at_large_volume() {
    with_case2(|mix, x, work| {
        let t = 300.0;
        let v = 1.0e3;
        let p = pressure(mix, x, t, v, work).unwrap();
        let ideal = GAS_CONSTANT * t / v;
        assert!((p - ideal).abs() <= 1.0e-6 * ideal.abs());
    });
}

/// Route P: above the range of the liquid, pressure of case 2 at 400 K falls as `v` rises.
#[test]
fn pressure_falls_as_volume_rises() {
    with_case2(|mix, x, work| {
        let t = 400.0;
        let b = mixture_params(mix, x, t, work).unwrap().b;
        let mut previous = f64::INFINITY;
        for factor in [2.0, 5.0, 10.0, 100.0] {
            let p = pressure(mix, x, t, factor * b, work).unwrap();
            assert!(p < previous);
            previous = p;
        }
    });
}

/// Route P: a zero shift leaves `v`; one shift on every component subtracts that shift.
#[test]
fn translated_volume_zero_and_uniform_shift() {
    let v = 1.0e-3;
    let x = [0.25_f64, 0.75];
    let same = translated_volume(&x, &[0.0, 0.0], v).unwrap();
    assert_eq!(same.to_bits(), v.to_bits());
    let c0 = 1.0e-5;
    let shifted = translated_volume(&x, &[c0, c0], v).unwrap();
    assert!(close(shifted, v - c0, 4.0));
}

/// Route P: a zero shift is 0, and the shift scales with the pressure.
#[test]
fn ln_phi_shift_zero_and_pressure_scale() {
    let t = 300.0;
    let p = 1.0e5;
    assert_eq!(ln_phi_shift(0.0_f64, t, p).unwrap().abs().to_bits(), 0);
    let c = -4.0e-6;
    let once = ln_phi_shift(c, t, p).unwrap();
    let twice = ln_phi_shift(c, t, 2.0 * p).unwrap();
    assert!(close(twice, 2.0 * once, 4.0));
}

/// Route P: `v <= b` names `v`; a shift slice of the wrong length names `c`.
#[test]
fn rejects_volume_at_or_below_b_and_bad_shift_length() {
    with_case2(|mix, x, work| {
        let b = mixture_params(mix, x, 300.0, work).unwrap().b;
        for v in [b, b * 0.5] {
            assert!(matches!(
                pressure(mix, x, 300.0, v, work),
                Err(Error::InvalidInput { name: "v", .. })
            ));
        }
    });
    assert!(matches!(
        translated_volume(&[0.4_f64, 0.6], &[1.0e-6], 1.0e-3),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        translated_volume(&[1.0_f64], &[1.0e-6, 2.0e-6], 1.0e-3),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}
