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
#[ignore = "SVERIF F1: published coefficients must compute in f64 and round once"]
fn published_coefficients_round_once() {
    let w = -0.3_f32;
    let v = f64::from(w);
    let expected = <f32 as Float>::from_f64((-0.176 * v + 1.574) * v + 0.480);
    assert_eq!(m_factor(Family::Srk, w).unwrap(), expected);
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

/// The name of an `InvalidInput` error, or a panic message naming the call.
fn bad_name<T>(r: Result<T, Error>, what: &str) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(e) => panic!("{what}: expected InvalidInput, got {e:?}"),
        Ok(_) => panic!("{what}: expected InvalidInput, got a value"),
    }
}

/// Values that a "finite and greater than 0" check must reject.
fn not_positive<T: Float>() -> [T; 6] {
    [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -1.0].map(T::from_f64)
}

/// All-position special values and the error order of the scalar functions, in one type.
#[rustfmt::skip]
fn special_values_and_order<T: Float>(omega_out: [T; 2], omega_in: [T; 2]) {
    let c = common::case(1.0).comps::<T>()[0];
    let ok_t = c.tc;
    let ok_p = c.pc;
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for w in omega_in {
            assert!(m_factor(family, w).is_ok());
            assert!(alpha(family, w, T::ONE).is_ok());
        }
        for w in omega_out.into_iter().chain([f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(T::from_f64)) {
            assert_eq!(bad_name(m_factor(family, w), "m_factor omega"), "omega");
            assert_eq!(bad_name(alpha(family, w, T::ONE), "alpha omega"), "omega");
            let comp = Component { omega: w, ..c };
            assert_eq!(bad_name(pure_b(family, &comp), "pure_b omega"), "omega");
        }
        for bad in not_positive::<T>() {
            assert_eq!(bad_name(alpha(family, c.omega, bad), "alpha tr"), "tr");
            // omega is checked before tr.
            assert_eq!(bad_name(alpha(family, omega_out[0], bad), "alpha order"), "omega");
            let tc = Component { tc: bad, ..c };
            let pc = Component { pc: bad, ..c };
            for (name, comp) in [("tc", tc), ("pc", pc)] {
                assert_eq!(bad_name(pure_a(family, &comp, ok_t), "pure_a"), name);
                assert_eq!(bad_name(pure_da_dt(family, &comp, ok_t), "pure_da_dt"), name);
                assert_eq!(bad_name(pure_b(family, &comp), "pure_b"), name);
                // A bad component is reported before a bad temperature.
                assert_eq!(bad_name(pure_a(family, &comp, bad), "pure_a order"), name);
            }
            // tc is checked before pc, pc before omega.
            let all = Component { tc: bad, pc: bad, omega: omega_out[1] };
            assert_eq!(bad_name(pure_b(family, &all), "pure_b order"), "tc");
            let pc_omega = Component { pc: bad, omega: omega_out[1], ..c };
            assert_eq!(bad_name(pure_b(family, &pc_omega), "pure_b order"), "pc");
            assert_eq!(bad_name(pure_a(family, &c, bad), "pure_a t"), "t");
            assert_eq!(bad_name(pure_da_dt(family, &c, bad), "pure_da_dt t"), "t");
            // z_roots: a must be finite and >= 0, b finite and > 0; a is checked first.
            assert_eq!(bad_name(z_roots(family, T::from_f64(0.1), bad), "z_roots b"), "b");
            if !(bad.is_finite() && bad >= T::ZERO) {
                assert_eq!(bad_name(z_roots(family, bad, T::from_f64(0.01)), "z_roots a"), "a");
                assert_eq!(bad_name(z_roots(family, bad, bad), "z_roots order"), "a");
            }
        }
        assert!(z_roots(family, T::ZERO, T::from_f64(0.01)).is_ok());
        assert!(z_roots(family, T::from_f64(0.1), T::from_f64(0.01)).is_ok());
    }
    for bad in not_positive::<T>() {
        assert_eq!(bad_name(wilson_k(&c, bad, ok_p), "wilson_k t"), "t");
        assert_eq!(bad_name(wilson_k(&c, ok_t, bad), "wilson_k p"), "p");
        assert_eq!(bad_name(wilson_k(&c, bad, bad), "wilson_k order"), "t");
        assert_eq!(bad_name(wilson_ln_k(&c, bad, ok_p), "wilson_ln_k t"), "t");
        assert_eq!(bad_name(wilson_ln_k(&c, ok_t, bad), "wilson_ln_k p"), "p");
        assert_eq!(bad_name(wilson_ln_k(&c, bad, bad), "wilson_ln_k order"), "t");
        assert_eq!(bad_name(wilson_pressure(&c, bad), "wilson_pressure t"), "t");
        let tc = Component { tc: bad, ..c };
        assert_eq!(bad_name(wilson_k(&tc, bad, bad), "wilson_k comp order"), "tc");
        assert_eq!(bad_name(wilson_pressure(&tc, bad), "wilson_pressure comp order"), "tc");
    }
}

#[test]
fn special_values_and_order_f64() {
    special_values_and_order::<f64>([(-1.0_f64).next_down(), 3.0_f64.next_up()], [-1.0, 3.0]);
}

#[test]
fn special_values_and_order_f32() {
    special_values_and_order::<f32>([(-1.0_f32).next_down(), 3.0_f32.next_up()], [-1.0, 3.0]);
}

/// `pressure` checks x, then t, then v, then the caller `work` length, in one type.
fn pressure_order_and_storage<T: Float>() {
    let c = common::case(1.0);
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let x = c.x::<T>();
    let n = comps.len();
    let mix = Mixture::new(Family::Pr, &comps, &kij).unwrap();
    let t = T::from_f64(300.0);
    let v = T::ONE;
    let mut work = vec![T::ZERO; 6 * n];
    assert!(pressure(&mix, &x, t, v, &mut work).is_ok());
    let mut short = vec![T::ZERO; 0];
    assert_eq!(
        bad_name(pressure(&mix, &x, t, v, &mut short), "work"),
        "work"
    );
    for bad in not_positive::<T>() {
        assert_eq!(bad_name(pressure(&mix, &x, bad, v, &mut work), "t"), "t");
        assert_eq!(bad_name(pressure(&mix, &x, t, bad, &mut work), "v"), "v");
        assert_eq!(
            bad_name(pressure(&mix, &x, bad, bad, &mut short), "t order"),
            "t"
        );
        assert_eq!(
            bad_name(pressure(&mix, &x, t, bad, &mut short), "v order"),
            "v"
        );
        let mut bad_x = x.clone();
        bad_x[0] = T::from_f64(-1.0);
        assert_eq!(
            bad_name(pressure(&mix, &bad_x, bad, bad, &mut short), "x order"),
            "x"
        );
    }
}

#[test]
fn pressure_order_and_storage_f64() {
    pressure_order_and_storage::<f64>();
}

#[test]
fn pressure_order_and_storage_f32() {
    pressure_order_and_storage::<f32>();
}
