//! Independent release verification and reproducible defect witnesses.
mod common;
use ricemath_cubic_eos::{
    Component, Error, Family, Float, Mixture, alpha, ln_phi, ln_phi_shift, m_factor,
    mixture_params, omega_a, omega_b, phase_compositions, pressure, pt_flash, pure_a, pure_b,
    pure_da_dt, residual_enthalpy, residual_entropy, residual_gibbs, translated_volume, wilson_k,
    wilson_ln_k, wilson_pressure, z_phase, z_roots,
};
#[rustfmt::skip]
fn evaluate<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let f = || common::family(a[0].to_f64());
    let comp = |offset| Component { tc: a[offset], pc: a[offset + 1], omega: a[offset + 2] };
    match name {
        "m_factor" => m_factor(f(), a[1]),
        "alpha" => alpha(f(), a[1], a[2]),
        "pure_a" => pure_a(f(), &comp(1), a[4]),
        "pure_da_dt" => pure_da_dt(f(), &comp(1), a[4]),
        "pure_b" => pure_b(f(), &comp(1)),
        "wilson_k" => wilson_k(&comp(0), a[3], a[4]),
        "wilson_ln_k" => wilson_ln_k(&comp(0), a[3], a[4]),
        "wilson_pressure" => wilson_pressure(&comp(0), a[3]),
        "ln_phi_shift" => ln_phi_shift(a[0], a[1], a[2]),
        "z_phase" => z_phase(f(), a[1], a[2], common::phase(a[3].to_f64())),
        "z_roots" => {
            let r = z_roots(f(), a[1], a[2])?;
            let i = common::index(a[3].to_f64());
            Ok(if i == 0 { T::from_f64(f64::from(u32::try_from(r.count).unwrap())) } else { r.z[i - 1] })
        }
        "translated_volume" | "phase_compositions" => {
            let c = common::case(a[0].to_f64());
            if name == "translated_volume" { return translated_volume(&c.x::<T>(), &c.c::<T>(), a[1]); }
            let n = c.x.len();
            let (mut x, mut y) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            phase_compositions(&c.x::<T>(), &c.k::<T>(), a[1], &mut x, &mut y)?;
            Ok(x.into_iter().chain(y).nth(common::index(a[2].to_f64())).unwrap())
        }
        _ => mixture_value(name, a),
    }
}
#[rustfmt::skip]
fn mixture_value<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let c = common::case(a[1].to_f64());
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(common::family(a[0].to_f64()), &comps, &kij)?;
    let n = comps.len();
    let x = c.x::<T>();
    let mut work = vec![T::ZERO; 6 * n];
    match name {
        "mixture_params" => {
            let p = mixture_params(&mix, &x, a[2], &mut work)?;
            Ok(match common::index(a[3].to_f64()) { 0 => p.a, 1 => p.b, 2 => p.da_dt, i => work[2 * n + i - 3] })
        }
        "ln_phi" => {
            let mut out = vec![T::ZERO; n];
            ln_phi(&mix, &x, a[2], a[3], a[4], &mut work, &mut out)?;
            Ok(out[common::index(a[5].to_f64())])
        }
        "residual_enthalpy" => residual_enthalpy(&mix, &x, a[2], a[3], a[4], &mut work),
        "residual_entropy" => residual_entropy(&mix, &x, a[2], a[3], a[4], &mut work),
        "residual_gibbs" => residual_gibbs(&mix, &x, a[2], a[3], a[4], &mut work),
        "pressure" => pressure(&mix, &x, a[2], a[3], &mut work),
        "pt_flash" => {
            let (mut l, mut v) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            let r = pt_flash(&mix, &x, a[2], a[3], &mut work, &mut l, &mut v)?;
            Ok(match common::index(a[4].to_f64()) {
                0 => r.v, 2 => r.z_liquid, 3 => r.z_vapor,
                i if i >= 4 => l.into_iter().chain(v).nth(i - 4).unwrap(),
                _ => T::from_f64(match r.phase {
                    ricemath_cubic_eos::FlashPhase::Liquid => 0.0,
                    ricemath_cubic_eos::FlashPhase::Vapor => 1.0,
                    ricemath_cubic_eos::FlashPhase::TwoPhase => 2.0,
                    _ => 3.0,
                }),
            })
        }
        _ => panic!("unhandled {name}"),
    }
}
#[rustfmt::skip]
fn fresh<T: Float>(label: &str) {
    let replay = common::replay::<T, _>("omega_a", |a| Ok(omega_a(common::family(a[0].to_f64()))));
    assert!(replay.counts().0 > 0);
    let existing = common::rows::<T>();
    let mut count = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv").lines().skip(3) {
        let v: Vec<_> = line.split('\t').collect();
        if v[0] != label { continue; }
        let a: Vec<T> = v[2].split(',').map(|s| T::from_f64(s.parse().unwrap())).collect();
        let rounded: Vec<_> = a.iter().map(|x| x.to_f64()).collect();
        assert!(!existing.iter().any(|r| r.function == v[1] && r.args == rounded));
        let o: f64 = v[3].parse().unwrap();
        let k: f64 = v[4].parse().unwrap();
        let got = evaluate(v[1], &a).unwrap().to_f64();
        let bound = k * T::EPSILON.to_f64() * o.abs();
        assert!((got - o).abs() <= bound, "{line}: got {got:.17e}, bound {bound:e}");
        if v[5] != "-" {
            let x: f64 = v[5].parse().unwrap();
            assert!((got - x).abs() <= bound + (x - o).abs());
        }
        count += 1;
    }
    assert!(count >= 100);
}
#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}
#[test]
fn published_coefficients_round_once() {
    let w = -0.3_f32;
    let v = f64::from(w);
    let expected = <f32 as Float>::from_f64((-0.176 * v + 1.574) * v + 0.480);
    assert_eq!(m_factor(Family::Srk, w).unwrap(), expected);
    // Each family and the PR78 switch, over a grid of f32 omegas in [-1, 3].
    for i in 0..=400_u16 {
        let w = -1.0_f32 + f32::from(i) * 0.01;
        let v = f64::from(w);
        let pr = (-0.269_92 * v + 1.542_26) * v + 0.374_64;
        let pr78 = if v > 0.491 {
            ((0.016_666 * v - 0.164_423) * v + 1.485_03) * v + 0.379_642
        } else {
            pr
        };
        let srk = (-0.176 * v + 1.574) * v + 0.480;
        for (family, want) in [(Family::Srk, srk), (Family::Pr, pr), (Family::Pr78, pr78)] {
            let got = m_factor(family, w).unwrap();
            assert_eq!(got, <f32 as Float>::from_f64(want), "{family:?} omega {w}");
        }
        let k = ricemath_cubic_eos::wilson::wilson_ln_k(
            &ricemath_cubic_eos::Component { tc: 1.0_f32, pc: 1.0, omega: w },
            0.5,
            1.0,
        )
        .unwrap();
        // ln(pc / p) = 0 and e = factor (1 - 2), factor = 5.373 (1 + omega) rounded once.
        let factor = <f32 as Float>::from_f64(5.373 * (1.0 + v));
        assert_eq!(k, -factor, "wilson omega {w}");
    }
}

#[test]
fn omega_endpoints_and_neighbors() {
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for w in [-1.0_f64, 3.0] {
            assert!(m_factor(family, w).is_ok());
        }
        for w in [(-1.0_f64).next_down(), 3.0_f64.next_up()] {
            assert!(matches!(
                m_factor(family, w),
                Err(Error::InvalidInput { name: "omega", .. })
            ));
        }
        assert!(omega_b::<f32>(family) > 0.0);
    }
}
