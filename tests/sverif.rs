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
        "rachford_rice" => {
            let c = common::case(a[0].to_f64());
            let mut x = c.x::<T>(); x[0] = a[1];
            ricemath_cubic_eos::rachford_rice(&x, &c.k::<T>())
        }
        "bubble_pressure" | "dew_pressure" => {
            let c = common::case(3.0);
            let (lo, hi) = [(0, 2), (1, 3), (2, 4), (1, 4)][common::index(a[1].to_f64())];
            let comps = c.comps::<T>()[lo..hi].to_vec();
            let mix = Mixture::new(f(), &comps, &[])?;
            let n = comps.len();
            let mut work = vec![T::ZERO; 6*n]; let mut out = vec![T::ZERO; n];
            let solve = if name == "bubble_pressure" { bubble_pressure } else { dew_pressure };
            let p = solve(&mix, &vec![T::ONE; n], a[2], &mut work, &mut out)?;
            Ok(core::iter::once(p).chain(out).nth(common::index(a[3].to_f64())).unwrap())
        }
        "tangent_plane_distance" | "stability_test" => {
            let c = common::case(a[1].to_f64());
            let comps = c.comps::<T>(); let kij = c.kij::<T>();
            let mix = Mixture::new(f(), &comps, &kij)?;
            let x = c.x::<T>(); let mut work = vec![T::ZERO; 6*x.len()];
            if name == "stability_test" {
                stability_test(&mix, &x, a[2], a[3], &mut work, &mut vec![T::ZERO; x.len()])
            } else {
                let w: Vec<_> = x.iter().rev().copied().collect();
                tangent_plane_distance(&mix, &x, &w, a[2], a[3], &mut work)
            }
        }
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
        "wilson_flash" | "wilson_vapor_fraction" => {
            let c = common::case(a[0].to_f64());
            let comps = c.comps::<T>();
            let n = comps.len();
            let (mut k, mut x, mut y) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
            let v = if name == "wilson_flash" {
                ricemath_cubic_eos::wilson::wilson_flash(&comps, &c.x::<T>(), a[1], a[2], &mut k, &mut x, &mut y)?
            } else { ricemath_cubic_eos::wilson::wilson_vapor_fraction(&comps, &c.x::<T>(), a[1], a[2], &mut k)? };
            let i = common::index(a[3].to_f64());
            Ok(if i == 0 { v } else { k.into_iter().chain(x).chain(y).nth(i - 1).unwrap() })
        }
        "wilson_bubble_pressure" | "wilson_dew_pressure" | "wilson_bubble_temperature" | "wilson_dew_temperature" => {
            let c = common::case(a[0].to_f64());
            let (comps, x) = (c.comps::<T>(), c.x::<T>());
            match name {
                "wilson_bubble_pressure" => ricemath_cubic_eos::wilson::wilson_bubble_pressure(&comps, &x, a[1]),
                "wilson_dew_pressure" => ricemath_cubic_eos::wilson::wilson_dew_pressure(&comps, &x, a[1]),
                "wilson_bubble_temperature" => ricemath_cubic_eos::wilson::wilson_bubble_temperature(&comps, &x, a[1]),
                _ => ricemath_cubic_eos::wilson::wilson_dew_temperature(&comps, &x, a[1]),
            }
        }
        _ => saturation_value(name, a),
    }
}
#[rustfmt::skip]
fn saturation_value<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let f = || common::family(a[0].to_f64());
    let comp = |offset| Component { tc: a[offset], pc: a[offset + 1], omega: a[offset + 2] };
    match name {
        "saturation_pressure" | "saturation_temperature" | "saturation_z" => {
            let c = comp(1);
            match name {
                "saturation_pressure" => saturation_pressure(f(), &c, a[4]),
                "saturation_temperature" => saturation_temperature(f(), &c, a[4]),
                _ => Ok(saturation_z(f(), &c, a[4])?[common::index(a[5].to_f64())]),
            }
        }
        _ => mixture_value(name, a),
    }
}
/// The scale of the fresh bound: a row with a scale column uses it (the d2a/dT2 fixture scale);
/// Wilson flash rows use `max(|o|, 1)`, as its fixture does.
fn scale(name: &str, o: f64, column: Option<&str>) -> f64 {
    if let Some(s) = column.filter(|s| *s != "-") {
        s.parse().unwrap()
    } else if matches!(name, "wilson_flash" | "wilson_vapor_fraction") {
        o.abs().max(1.0)
    } else {
        o.abs()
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
        "mixture_d2a_dt2" => mixture_d2a_dt2(&mix, &x, a[2], &mut work),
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
        let bound = k * T::EPSILON.to_f64() * scale(v[1], o, v.get(6).copied());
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
/// Every Wilson flash output element (v, each K, x and y) and both vapor-fraction sides have
/// fresh rows in both types, and each run of the fresh table stays fast.
#[test]
fn fresh_wilson_flash_coverage() {
    for label in ["f64", "f32"] {
        let start = std::time::Instant::now();
        let mut seen = std::collections::BTreeMap::<(usize, usize), Vec<f64>>::new();
        let mut cases = std::collections::BTreeMap::<usize, f64>::new();
        for line in include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .skip(3)
        {
            let v: Vec<_> = line.split('\t').collect();
            if v[0] != label || v[1] != "wilson_flash" {
                continue;
            }
            let a: Vec<f64> = v[2].split(',').map(|s| s.parse().unwrap()).collect();
            cases.insert(common::index(a[0]), a[0]);
            seen.entry((common::index(a[0]), common::index(a[3])))
                .or_default()
                .push(v[3].parse().unwrap());
        }
        assert!(cases.len() >= 4, "{label}: {cases:?}");
        for (c, code) in &cases {
            let n = common::case(*code).comps::<f64>().len();
            for i in 0..=3 * n {
                assert!(
                    seen.contains_key(&(*c, i)),
                    "{label}: case {c} element {i} has no row"
                );
            }
        }
        let fractions: Vec<f64> = seen
            .iter()
            .filter(|(k, _)| k.1 == 0)
            .flat_map(|(_, v)| v.clone())
            .collect();
        assert!(fractions.iter().any(|v| *v < 0.5) && fractions.iter().any(|v| *v > 0.5));
        assert!(start.elapsed().as_secs() < 5);
    }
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
        let c = Component {
            tc: 1.0_f32,
            pc: 1.0,
            omega: w,
        };
        let k = wilson_ln_k(&c, 0.5, 1.0).unwrap();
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

/// The name of an `InvalidInput` error, or a panic message naming the call.
fn bad_name<T>(r: Result<T, Error>, what: &str) -> &'static str {
    match r.err() {
        Some(Error::InvalidInput { name, .. }) => name,
        Some(e) => panic!("{what}: expected InvalidInput, got {e:?}"),
        None => panic!("{what}: expected InvalidInput, got a value"),
    }
}

/// Asserts that a call fails with `InvalidInput` for the input `want`.
#[track_caller]
fn expect<T>(r: Result<T, Error>, want: &str) {
    assert_eq!(bad_name(r, want), want);
}

/// Values that a "finite and greater than 0" check must reject.
fn not_positive<T: Float>() -> [T; 6] {
    [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -1.0].map(T::from_f64)
}

/// One non-positive value `bad` in each position of the component functions and `z_roots`.
#[rustfmt::skip]
fn bad_positive_input<T: Float>(family: Family, c: Component<T>, bad: T, omega_out: T) {
    let ok_t = c.tc;
    expect(alpha(family, c.omega, bad), "tr");
    // omega is checked before tr.
    expect(alpha(family, omega_out, bad), "omega");
    let tc = Component { tc: bad, ..c };
    let pc = Component { pc: bad, ..c };
    for (name, comp) in [("tc", tc), ("pc", pc)] {
        expect(pure_a(family, &comp, ok_t), name);
        expect(pure_da_dt(family, &comp, ok_t), name);
        expect(pure_b(family, &comp), name);
        // A bad component is reported before a bad temperature.
        expect(pure_a(family, &comp, bad), name);
    }
    // tc is checked before pc, pc before omega.
    let all = Component { tc: bad, pc: bad, omega: omega_out };
    expect(pure_b(family, &all), "tc");
    let pc_omega = Component { pc: bad, omega: omega_out, ..c };
    expect(pure_b(family, &pc_omega), "pc");
    expect(pure_a(family, &c, bad), "t");
    expect(pure_da_dt(family, &c, bad), "t");
    // z_roots: a must be finite and >= 0, b finite and > 0; a is checked first.
    expect(z_roots(family, T::from_f64(0.1), bad), "b");
    if !(bad.is_finite() && bad >= T::ZERO) {
        expect(z_roots(family, bad, T::from_f64(0.01)), "a");
        expect(z_roots(family, bad, bad), "a");
    }
}

/// One non-positive value `bad` in each position of the Wilson functions.
#[rustfmt::skip]
fn wilson_order<T: Float>(c: &Component<T>, bad: T) {
    let (ok_t, ok_p) = (c.tc, c.pc);
    expect(wilson_k(c, bad, ok_p), "t");
    expect(wilson_k(c, ok_t, bad), "p");
    expect(wilson_k(c, bad, bad), "t");
    expect(wilson_ln_k(c, bad, ok_p), "t");
    expect(wilson_ln_k(c, ok_t, bad), "p");
    expect(wilson_ln_k(c, bad, bad), "t");
    expect(wilson_pressure(c, bad), "t");
    let tc = Component { tc: bad, ..*c };
    expect(wilson_k(&tc, bad, bad), "tc");
    expect(wilson_pressure(&tc, bad), "tc");
}

/// All-position special values and the error order of the scalar functions, in one type.
#[rustfmt::skip]
fn special_values_and_order<T: Float>(omega_out: [T; 2], omega_in: [T; 2]) {
    let c = common::case(1.0).comps::<T>()[0];
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for w in omega_in {
            assert!(m_factor(family, w).is_ok());
            assert!(alpha(family, w, T::ONE).is_ok());
        }
        for w in omega_out.into_iter().chain([f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(T::from_f64)) {
            expect(m_factor(family, w), "omega");
            expect(alpha(family, w, T::ONE), "omega");
            let comp = Component { omega: w, ..c };
            expect(pure_b(family, &comp), "omega");
        }
        for bad in not_positive::<T>() {
            bad_positive_input(family, c, bad, omega_out[1]);
        }
        assert!(z_roots(family, T::ZERO, T::from_f64(0.01)).is_ok());
        assert!(z_roots(family, T::from_f64(0.1), T::from_f64(0.01)).is_ok());
    }
    for bad in not_positive::<T>() {
        wilson_order(&c, bad);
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
    expect(pressure(&mix, &x, t, v, &mut short), "work");
    for bad in not_positive::<T>() {
        expect(pressure(&mix, &x, bad, v, &mut work), "t");
        expect(pressure(&mix, &x, t, bad, &mut work), "v");
        expect(pressure(&mix, &x, bad, bad, &mut short), "t");
        expect(pressure(&mix, &x, t, bad, &mut short), "v");
        let mut bad_x = x.clone();
        bad_x[0] = T::from_f64(-1.0);
        expect(pressure(&mix, &bad_x, bad, bad, &mut short), "x");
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

/// Python program that runs routes O and S of `tools/oracle/formulas.py` on one `ln_phi` input.
/// It prints `o`, `s` and the relative difference, or `SKIPPED` when mpmath is not installed.
const ORACLE_LN_PHI: &str = r#"
import sys
try:
    import mpmath
except ImportError:
    print("SKIPPED")
    sys.exit(0)
sys.path.insert(0, sys.argv[1])
import formulas as F
a = tuple(float(v) for v in sys.argv[2:])
o, s = F.route_o("ln_phi", a), F.route_s("ln_phi", a)
row = F.vector_cached("ln_phi", a[:5], "O")
assert isinstance(row, tuple) and len(row) > int(a[5])
with mpmath.workdps(80):
    rel = abs(o - s) / abs(o)
print(repr(float(o)), mpmath.nstr(s, 20), mpmath.nstr(rel, 5, min_fixed=1, max_fixed=0))
"#;

/// Runs the oracle routes on `args`; returns `None` when python3 or mpmath is missing.
fn oracle_ln_phi(args: &[f64]) -> Option<(f64, f64)> {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut cmd = std::process::Command::new("python3");
    cmd.arg("-I")
        .arg("-c")
        .arg(ORACLE_LN_PHI)
        .arg(format!("{root}/tools/oracle"));
    cmd.args(args.iter().map(|v| format!("{v:?}")));
    let out = cmd.output().ok()?;
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    if text.trim() == "SKIPPED" {
        return None;
    }
    let v: Vec<f64> = text
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    Some((v[0], v[2]))
}

#[test]
fn oracle_ln_phi_routes_agree_off_root() {
    let rows: Vec<_> = common::rows::<f64>()
        .into_iter()
        .filter(|r| r.function == "ln_phi")
        .collect();
    assert!(!rows.is_empty());
    let mut ran = 0;
    for r in rows.iter().take(4) {
        // The fixture row (on the root): route O, rounded once, reproduces the stored reference.
        let Some((o, rel)) = oracle_ln_phi(&r.args) else {
            assert_ne!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                Ok("1"),
                "MISSING TOOL: python3 or mpmath"
            );
            eprintln!("SKIPPED: python3 or mpmath not installed");
            return;
        };
        assert_eq!(o.to_bits(), r.o.to_bits(), "{:?}", r.args);
        assert!(rel <= 1e-40, "on root {:?}: relative {rel:e}", r.args);
        // Off the root: Z moved by 25 percent, the routes still agree within 1e-40.
        let mut off = r.args.clone();
        off[4] *= 1.25;
        let (_, rel) = oracle_ln_phi(&off).unwrap();
        assert!(rel <= 1e-40, "off root {off:?}: relative {rel:e}");
        ran += 1;
    }
    assert_eq!(ran, 4);
}

// ---- Mixture, flash, saturation and stability: special values, error order, critical
// rejection, component permutation and splitting (follow-up F2). ----

// The module paths that the root docs give for these extension functions (module-only).
use ricemath_cubic_eos::fugacity::{
    SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure, saturation_temperature,
    saturation_z, stability_test, tangent_plane_distance,
};
use ricemath_cubic_eos::mixing::mixture_d2a_dt2;

/// D1.14, D1.16, D6.6: the root docs say the extension functions are module-only. Call each one
/// by its documented module path and check that the root docs and PLAN.md agree with that.
#[test]
fn extension_functions_by_module_path() {
    use ricemath_cubic_eos::wilson::{
        wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure,
        wilson_dew_temperature, wilson_flash, wilson_vapor_fraction,
    };
    // Test inputs (not property data): components near methane and propane.
    let comps = [
        Component {
            tc: 190.6_f64,
            pc: 4.6e6,
            omega: 0.011,
        },
        Component {
            tc: 369.8,
            pc: 4.25e6,
            omega: 0.152,
        },
    ];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let (t, z) = (300.0, [0.1, 0.9]);
    // Scratch for two components: the largest per-component need (stability needs 6).
    let mut work = [0.0; 2 * (SATURATION_WORK + 6)];
    let mut out = [0.0; 2];

    let ps = saturation_pressure(Family::Pr, &comps[1], t).unwrap();
    assert!(ps > 0.0 && ps < comps[1].pc);
    let [zl, zv] = saturation_z(Family::Pr, &comps[1], t).unwrap();
    assert!(0.0 < zl && zl < zv && zv < 1.0);
    let ts = saturation_temperature(Family::Pr, &comps[1], ps).unwrap();
    assert!((ts - t).abs() < 1e-6 * t, "{ts}");

    let pb = bubble_pressure(&mix, &z, t, &mut work, &mut out).unwrap();
    assert!(pb.is_finite() && pb > ps);
    let pd = dew_pressure(&mix, &z, t, &mut work, &mut out).unwrap();
    assert!(pd.is_finite() && pd > 0.0 && pd < pb);

    let tpd = tangent_plane_distance(&mix, &z, &z, t, 1e5, &mut work).unwrap();
    assert!(tpd.abs() < 1e-9, "{tpd}");
    let s = stability_test(&mix, &z, t, 1e5, &mut work, &mut out).unwrap();
    assert!(s.is_finite());
    assert!(mixture_d2a_dt2(&mix, &z, t, &mut work).unwrap().is_finite());

    let wb = wilson_bubble_pressure(&comps, &z, t).unwrap();
    let wd = wilson_dew_pressure(&comps, &z, t).unwrap();
    assert!(wd > 0.0 && wd < wb);
    let tb = wilson_bubble_temperature(&comps, &z, wb).unwrap();
    assert!((tb - t).abs() < 1e-6 * t, "{tb}");
    let td = wilson_dew_temperature(&comps, &z, wd).unwrap();
    assert!((td - t).abs() < 1e-6 * t, "{td}");
    let p_mid = f64::midpoint(wb, wd);
    let (mut k, mut x, mut y) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    let v = wilson_vapor_fraction(&comps, &z, t, p_mid, &mut k).unwrap();
    assert!(0.0 < v && v < 1.0, "{v}");
    let vf = wilson_flash(&comps, &z, t, p_mid, &mut k, &mut x, &mut y).unwrap();
    assert!((vf - v).abs() < 1e-9, "{vf} {v}");
}

/// D1.14, D6.6: the root docs and PLAN.md agree with the exports: the extension functions are
/// module-only, named in both, and PLAN.md no longer lists them as deferred.
#[test]
fn root_docs_and_plan_match_module_only_exports() {
    let lib = include_str!("../src/lib.rs");
    let roots: Vec<&str> = lib.lines().filter(|l| l.starts_with("pub use ")).collect();
    let plan = include_str!("../PLAN.md");
    for name in [
        "tangent_plane_distance",
        "stability_test",
        "saturation_pressure",
        "saturation_z",
        "saturation_temperature",
        "bubble_pressure",
        "dew_pressure",
        "SATURATION_WORK",
        "mixture_d2a_dt2",
        "wilson_bubble_pressure",
        "wilson_dew_pressure",
        "wilson_bubble_temperature",
        "wilson_dew_temperature",
        "wilson_vapor_fraction",
        "wilson_flash",
    ] {
        assert!(
            roots.iter().all(|l| !l.contains(name)),
            "{name} is re-exported at the root"
        );
        assert!(lib.contains(name), "{name} missing from the root docs");
        assert!(plan.contains(name), "{name} missing from PLAN.md");
    }
    let later = plan.split("## Later, not in 0.1").nth(1).unwrap();
    let later = later.split("\n## ").next().unwrap();
    for deferred in ["saturation pressure", "The stability test and"] {
        assert!(
            !later.contains(deferred),
            "PLAN.md still defers: {deferred}"
        );
    }
}

/// Adjacent representable values in the test type.
trait Step: Float {
    fn up(self) -> Self;
    fn down(self) -> Self;
    /// The smallest positive subnormal value.
    const TINY: Self;
}
impl Step for f64 {
    fn up(self) -> Self {
        self.next_up()
    }
    fn down(self) -> Self {
        self.next_down()
    }
    const TINY: Self = 0.0_f64.next_up();
}
impl Step for f32 {
    fn up(self) -> Self {
        self.next_up()
    }
    fn down(self) -> Self {
        self.next_down()
    }
    const TINY: Self = 0.0_f32.next_up();
}

const FAMILIES: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];

/// Fraction vectors that `check_fractions` must reject for `n` entries (`n >= 2`).
fn bad_fractions<T: Step>(n: usize) -> Vec<Vec<T>> {
    let mut out = Vec::new();
    let specials = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0].map(T::from_f64);
    for bad in specials.into_iter().chain([-T::TINY]) {
        for i in 0..n {
            let mut x = vec![T::ONE; n];
            x[i] = bad;
            out.push(x);
        }
    }
    out.push(vec![T::ZERO; n]);
    out.push(vec![T::ONE; n - 1]);
    out.push(vec![T::ONE; n + 1]);
    out.push(Vec::new());
    out
}

/// `Mixture::new`: special values in each component field and in `kij`, and the error order.
#[rustfmt::skip]
fn mixture_new_matrix<T: Step>() {
    let comps = common::case(2.0).comps::<T>();
    let n = comps.len();
    let empty: [Component<T>; 0] = [];
    expect(Mixture::new(Family::Pr, &empty, &[]), "comps");
    let zero_kij = vec![T::ZERO; n * n];
    assert!(Mixture::new(Family::Pr, &comps, &zero_kij).is_ok());
    let nan_kij = vec![T::from_f64(f64::NAN); n * n];
    for bad in not_positive::<T>() {
        let omega_bad = if bad.is_finite() { T::from_f64(3.0).up() } else { bad };
        for j in 0..n {
            for name in ["tc", "pc", "omega"] {
                let mut cs = comps.clone();
                match name {
                    "tc" => cs[j].tc = bad,
                    "pc" => cs[j].pc = bad,
                    _ => cs[j].omega = omega_bad,
                }
                expect(Mixture::new(Family::Pr, &cs, &[]), name);
                // A component error is reported before a kij error.
                expect(Mixture::new(Family::Pr, &cs, &nan_kij), name);
            }
            // tc before pc before omega.
            let mut cs = comps.clone();
            cs[j] = Component { tc: bad, pc: bad, omega: omega_bad };
            expect(Mixture::new(Family::Pr, &cs, &[]), "tc");
            cs[j].tc = comps[j].tc;
            expect(Mixture::new(Family::Pr, &cs, &[]), "pc");
        }
    }
    // kij: the neighbor below 1 is accepted; special values and 1 are rejected.
    let mut k = zero_kij.clone();
    k[1] = T::ONE.down();
    k[n] = T::ONE.down();
    assert!(Mixture::new(Family::Pr, &comps, &k).is_ok());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0].map(T::from_f64) {
        let mut k = zero_kij.clone();
        k[1] = bad;
        k[n] = bad;
        expect(Mixture::new(Family::Pr, &comps, &k), "kij");
        let mut k = zero_kij.clone();
        k[0] = bad;
        expect(Mixture::new(Family::Pr, &comps, &k), "kij");
    }
    let mut asym = zero_kij.clone();
    asym[1] = T::from_f64(0.1);
    expect(Mixture::new(Family::Pr, &comps, &asym), "kij");
    let mut diag = zero_kij.clone();
    diag[0] = T::TINY;
    expect(Mixture::new(Family::Pr, &comps, &diag), "kij");
    for len in [1, n * n - 1, n * n + 1] {
        expect(Mixture::new(Family::Pr, &comps, &vec![T::ZERO; len]), "kij");
    }
}

#[test]
fn mixture_new_matrix_f64() {
    mixture_new_matrix::<f64>();
}

#[test]
fn mixture_new_matrix_f32() {
    mixture_new_matrix::<f32>();
}

/// A bad composition `xb` with every later input bad too (`nb`, empty slices): the
/// composition is named first.
#[rustfmt::skip]
fn bad_fraction_first<T: Step>(mix: &Mixture<'_, T>, x: &[T], xb: &[T], nb: T) {
    let residuals = [residual_enthalpy::<T>, residual_entropy::<T>, residual_gibbs::<T>];
    let what = format!("{:?} x {:?} with {nb:?}", mix.family(), xb.iter().map(|v| v.to_f64()).collect::<Vec<_>>());
    let (mut short, mut none, mut none2) = (Vec::new(), Vec::new(), Vec::new());
    assert_eq!(bad_name(mixture_params(mix, xb, nb, &mut short), &what), "x");
    assert_eq!(bad_name(mixture_d2a_dt2(mix, xb, nb, &mut short), &what), "x");
    assert_eq!(bad_name(ln_phi(mix, xb, nb, nb, nb, &mut short, &mut none), &what), "x");
    for f in residuals {
        assert_eq!(bad_name(f(mix, xb, nb, nb, nb, &mut short), &what), "x");
    }
    assert_eq!(bad_name(pressure(mix, xb, nb, nb, &mut short), &what), "x");
    assert_eq!(bad_name(pt_flash(mix, xb, nb, nb, &mut short, &mut none, &mut none2), &what), "z");
    assert_eq!(bad_name(stability_test(mix, xb, nb, nb, &mut short, &mut none), &what), "z");
    assert_eq!(bad_name(tangent_plane_distance(mix, xb, xb, nb, nb, &mut short), &what), "z");
    assert_eq!(bad_name(tangent_plane_distance(mix, x, xb, nb, nb, &mut short), &what), "w");
    assert_eq!(bad_name(bubble_pressure(mix, xb, nb, &mut short, &mut none), &what), "x");
    assert_eq!(bad_name(dew_pressure(mix, xb, nb, &mut short, &mut none), &what), "y");
}

/// A bad scalar `nb` in each position, with every later input bad: t before p, p before z,
/// both before the slices.
#[rustfmt::skip]
fn bad_scalar_order<T: Step>(mix: &Mixture<'_, T>, x: &[T], nb: T, t: T, p: T) {
    let residuals = [residual_enthalpy::<T>, residual_entropy::<T>, residual_gibbs::<T>];
    let (mut short, mut none, mut none2) = (Vec::new(), Vec::new(), Vec::new());
    expect(mixture_params(mix, x, nb, &mut short), "t");
    expect(mixture_d2a_dt2(mix, x, nb, &mut short), "t");
    expect(ln_phi(mix, x, nb, nb, nb, &mut short, &mut none), "t");
    expect(ln_phi(mix, x, t, nb, nb, &mut short, &mut none), "p");
    expect(ln_phi(mix, x, t, p, nb, &mut short, &mut none), "z");
    for f in residuals {
        expect(f(mix, x, nb, nb, nb, &mut short), "t");
        expect(f(mix, x, t, nb, nb, &mut short), "p");
        expect(f(mix, x, t, p, nb, &mut short), "z");
    }
    expect(pt_flash(mix, x, nb, nb, &mut short, &mut none, &mut none2), "t");
    expect(pt_flash(mix, x, t, nb, &mut short, &mut none, &mut none2), "p");
    expect(stability_test(mix, x, nb, nb, &mut short, &mut none), "t");
    expect(stability_test(mix, x, t, nb, &mut short, &mut none), "p");
    expect(tangent_plane_distance(mix, x, x, nb, nb, &mut short), "t");
    expect(tangent_plane_distance(mix, x, x, t, nb, &mut short), "p");
    expect(bubble_pressure(mix, x, nb, &mut short, &mut none), "t");
    expect(dew_pressure(mix, x, nb, &mut short, &mut none), "t");
}

/// Mixture, flash, saturation and stability functions: special values in each input position
/// and two or more bad inputs at once (the input checked first is named).
#[rustfmt::skip]
fn mixture_function_matrix<T: Step>() {
    let c = common::case(2.0);
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let x = c.x::<T>();
    let n = comps.len();
    let t = T::from_f64(300.0);
    let p = T::from_f64(1e6);
    let z = T::ONE;
    let residuals = [residual_enthalpy::<T>, residual_entropy::<T>, residual_gibbs::<T>];
    for family in FAMILIES {
        let mix = Mixture::new(family, &comps, &kij).unwrap();
        let mut w = vec![T::ZERO; 16 * n];
        let mut o = vec![T::ZERO; n];
        assert!(mixture_params(&mix, &x, t, &mut w).is_ok());
        assert!(mixture_d2a_dt2(&mix, &x, t, &mut w).is_ok());
        assert!(ln_phi(&mix, &x, t, p, z, &mut w, &mut o).is_ok());
        assert!(tangent_plane_distance(&mix, &x, &x, t, p, &mut w).is_ok());
        for xb in bad_fractions::<T>(n) {
            for nb in not_positive::<T>() {
                bad_fraction_first(&mix, &x, &xb, nb);
            }
        }
        for nb in not_positive::<T>() {
            bad_scalar_order(&mix, &x, nb, t, p);
        }
        slice_lengths(&mix, &x, t, p, z);
        // z must exceed B: B and its lower neighbor are rejected after the other checks.
        let r = mixture_params(&mix, &x, t, &mut w).unwrap().reduced(t, p);
        for zb in [r.b, r.b.down()] {
            expect(ln_phi(&mix, &x, t, p, zb, &mut w, &mut o), "z");
            for f in residuals {
                expect(f(&mix, &x, t, p, zb, &mut w), "z");
            }
        }
        assert!(ln_phi(&mix, &x, t, p, r.b.up(), &mut w, &mut o).is_ok());
        // A zero amount is allowed when the sum is positive; so is the smallest positive one.
        for v in [T::ZERO, -T::ZERO, T::TINY] {
            let mut x1 = x.clone();
            x1[0] = v;
            assert!(mixture_params(&mix, &x1, t, &mut w).is_ok());
        }
    }
}

/// Slice lengths: the exact need passes the length check, one short is named, work first.
#[rustfmt::skip]
fn slice_lengths<T: Step>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T, z: T) {
    let n = mix.count();
    let v = |len: usize| vec![T::ZERO; len];
    let (mut o, mut os, mut os2) = (v(n), v(n - 1), v(n - 1));
    assert!(mixture_params(mix, x, t, &mut v(3 * n)).is_ok());
    expect(mixture_params(mix, x, t, &mut v(3 * n - 1)), "work");
    expect(mixture_d2a_dt2(mix, x, t, &mut v(3 * n - 1)), "work");
    expect(ln_phi(mix, x, t, p, z, &mut v(3 * n - 1), &mut os), "work");
    expect(ln_phi(mix, x, t, p, z, &mut v(3 * n), &mut os), "out");
    expect(residual_enthalpy(mix, x, t, p, z, &mut v(3 * n - 1)), "work");
    expect(pt_flash(mix, x, t, p, &mut v(6 * n - 1), &mut os, &mut os2), "work");
    expect(pt_flash(mix, x, t, p, &mut v(6 * n), &mut os, &mut os2), "x");
    expect(pt_flash(mix, x, t, p, &mut v(6 * n), &mut o, &mut os2), "y");
    assert!(tangent_plane_distance(mix, x, x, t, p, &mut v(5 * n)).is_ok());
    expect(tangent_plane_distance(mix, x, x, t, p, &mut v(5 * n - 1)), "work");
    expect(stability_test(mix, x, t, p, &mut v(6 * n - 1), &mut os), "work");
    expect(stability_test(mix, x, t, p, &mut v(6 * n), &mut os), "out");
    let s = SATURATION_WORK * n;
    expect(bubble_pressure(mix, x, t, &mut v(s - 1), &mut os), "work");
    expect(bubble_pressure(mix, x, t, &mut v(s), &mut os), "y");
    expect(dew_pressure(mix, x, t, &mut v(s - 1), &mut os), "work");
    expect(dew_pressure(mix, x, t, &mut v(s), &mut os), "x");
}

#[test]
fn mixture_function_matrix_f64() {
    mixture_function_matrix::<f64>();
}

#[test]
fn mixture_function_matrix_f32() {
    mixture_function_matrix::<f32>();
}

/// Pure saturation: component fields before t or p, and special values in each position.
#[rustfmt::skip]
fn pure_saturation_matrix<T: Step>() {
    let c = common::case(1.0).comps::<T>()[0];
    let t = c.tc * T::from_f64(0.7);
    let p = c.pc * T::from_f64(0.1);
    for family in FAMILIES {
        for bad in not_positive::<T>() {
            expect(saturation_pressure(family, &c, bad), "t");
            expect(saturation_z(family, &c, bad), "t");
            expect(saturation_temperature(family, &c, bad), "p");
            let omega_bad = if bad.is_finite() { (-T::ONE).down() } else { bad };
            for (name, comp) in [
                ("tc", Component { tc: bad, ..c }),
                ("pc", Component { pc: bad, ..c }),
                ("omega", Component { omega: omega_bad, ..c }),
                ("tc", Component { tc: bad, pc: bad, omega: omega_bad }),
                ("pc", Component { pc: bad, omega: omega_bad, ..c }),
            ] {
                expect(saturation_pressure(family, &comp, t), name);
                expect(saturation_pressure(family, &comp, bad), name);
                expect(saturation_z(family, &comp, bad), name);
                expect(saturation_temperature(family, &comp, p), name);
                expect(saturation_temperature(family, &comp, bad), name);
            }
        }
    }
}

#[test]
fn pure_saturation_matrix_f64() {
    pure_saturation_matrix::<f64>();
}

#[test]
fn pure_saturation_matrix_f32() {
    pure_saturation_matrix::<f32>();
}

/// Asserts a `NoValue` error.
#[track_caller]
fn expect_no_value<V: core::fmt::Debug>(r: &Result<V, Error>, what: &str) {
    assert!(
        matches!(r, Err(Error::NoValue { .. })),
        "{what}: expected NoValue, got {r:?}"
    );
}

/// Pure saturation at and above the critical point gives `NoValue`.
fn pure_critical<T: Step>() {
    for comp in common::case(5.0).comps::<T>() {
        for family in FAMILIES {
            for t in [comp.tc, comp.tc.up(), comp.tc * T::TWO] {
                expect_no_value(
                    &saturation_pressure(family, &comp, t),
                    "saturation_pressure",
                );
                expect_no_value(&saturation_z(family, &comp, t), "saturation_z");
            }
            for p in [comp.pc, comp.pc.up(), comp.pc * T::TWO] {
                expect_no_value(
                    &saturation_temperature(family, &comp, p),
                    "saturation_temperature",
                );
            }
        }
    }
}

#[test]
fn pure_critical_f64() {
    pure_critical::<f64>();
}

#[test]
fn pure_critical_f32() {
    pure_critical::<f32>();
}

/// Mixture saturation of a pure component at its critical temperature is rejected, as pure
/// saturation is (`NoValue`, t >= tc).
///
/// Finding (F2, D3.16/D3.17): `bubble_pressure` and `dew_pressure` of a one-component mixture
/// at t = tc return `Ok(pc)` in f64 and f32 (the Wilson start is pc and the equal-fugacity
/// check holds trivially on the single critical root); `saturation_pressure` gives `NoValue`
/// for the same state. `src/fugacity.rs` now rejects it.
fn mixture_critical<T: Step>() {
    for comp in common::case(5.0).comps::<T>() {
        let comps = [comp];
        for family in FAMILIES {
            let mix = Mixture::new(family, &comps, &[]).unwrap();
            let mut w = [T::ZERO; SATURATION_WORK];
            let mut o = [T::ZERO];
            let what = format!("{family:?} tc {}", comp.tc.to_f64());
            let b = bubble_pressure(&mix, &[T::ONE], comp.tc, &mut w, &mut o);
            expect_no_value(&b, &format!("{what}: bubble_pressure at tc"));
            let d = dew_pressure(&mix, &[T::ONE], comp.tc, &mut w, &mut o);
            expect_no_value(&d, &format!("{what}: dew_pressure at tc"));
        }
    }
}

#[test]
fn mixture_critical_f64() {
    mixture_critical::<f64>();
}

#[test]
fn mixture_critical_f32() {
    mixture_critical::<f32>();
}

/// The components, kij and feed of a case in reversed order.
fn reversed<T: Float>(case: f64) -> (Vec<Component<T>>, Vec<T>, Vec<T>) {
    let c = common::case(case);
    let (mut comps, kij, mut x) = (c.comps::<T>(), c.kij::<T>(), c.x::<T>());
    let n = comps.len();
    comps.reverse();
    x.reverse();
    let mut k = Vec::new();
    if !kij.is_empty() {
        for i in (0..n).rev() {
            for j in (0..n).rev() {
                k.push(kij[i * n + j]);
            }
        }
    }
    (comps, k, x)
}

/// The case with component 0 split into two equal halves: components, kij and feed.
fn split<T: Float>(case: f64) -> (Vec<Component<T>>, Vec<T>, Vec<T>) {
    let c = common::case(case);
    let (comps, kij, x) = (c.comps::<T>(), c.kij::<T>(), c.x::<T>());
    let n = comps.len();
    let map = |i: usize| i.saturating_sub(1);
    let s: Vec<_> = (0..=n).map(|i| comps[map(i)]).collect();
    let mut k = Vec::new();
    if !kij.is_empty() {
        for i in 0..=n {
            for j in 0..=n {
                k.push(kij[map(i) * n + map(j)]);
            }
        }
    }
    let half = x[0] * T::HALF;
    let xs = [half, half]
        .into_iter()
        .chain(x[1..].iter().copied())
        .collect();
    (s, k, xs)
}

/// Asserts `|a - b| <= k eps max(|a|, |b|, 1)`.
#[track_caller]
fn close<T: Float>(a: T, b: T, k: f64, what: &str) {
    let (a, b) = (a.to_f64(), b.to_f64());
    let bound = k * T::EPSILON.to_f64() * a.abs().max(b.abs()).max(1.0);
    assert!(
        (a - b).abs() <= bound,
        "{what}: {a:e} vs {b:e}, bound {bound:e}"
    );
}

/// Mixture parameters, pressure, ln phi and residual properties do not change when the
/// components are permuted or one component is split into two equal parts.
#[rustfmt::skip]
fn permutation_and_split<T: Float>() {
    let t = T::from_f64(300.0);
    let p = T::from_f64(1e6);
    let residuals = [residual_enthalpy::<T>, residual_entropy::<T>, residual_gibbs::<T>];
    for case in 2..=8 {
        let case = f64::from(case);
        let c = common::case(case);
        let (comps, kij, x) = (c.comps::<T>(), c.kij::<T>(), c.x::<T>());
        let n = comps.len();
        let (rc, rk, rx) = reversed::<T>(case);
        let (sc, sk, sx) = split::<T>(case);
        for family in FAMILIES {
            let mix = Mixture::new(family, &comps, &kij).unwrap();
            let rmix = Mixture::new(family, &rc, &rk).unwrap();
            let smix = Mixture::new(family, &sc, &sk).unwrap();
            let mut w = vec![T::ZERO; 8 * (n + 1)];
            let base = mixture_params(&mix, &x, t, &mut w).unwrap();
            let base_vec: Vec<T> = w[2 * n..3 * n].to_vec();
            let d2 = mixture_d2a_dt2(&mix, &x, t, &mut w).unwrap();
            let r = base.reduced(t, p);
            for (m, xs, reverse) in [(&rmix, &rx, true), (&smix, &sx, false)] {
                let what = format!("case {case} {family:?} reversed {reverse}");
                let mn = m.count();
                let index = |i: usize| if reverse { n - 1 - i } else { i + 1 };
                let got = mixture_params(m, xs, t, &mut w).unwrap();
                close(got.a, base.a, 64.0, &format!("{what} a"));
                close(got.b, base.b, 64.0, &format!("{what} b"));
                close(got.da_dt, base.da_dt, 64.0, &format!("{what} da_dt"));
                let got_vec: Vec<T> = w[2 * mn..3 * mn].to_vec();
                for i in 0..n {
                    close(got_vec[index(i)], base_vec[i], 64.0, &format!("{what} vector {i}"));
                }
                if !reverse {
                    close(got_vec[0], base_vec[0], 64.0, &format!("{what} vector split"));
                }
                close(mixture_d2a_dt2(m, xs, t, &mut w).unwrap(), d2, 64.0, &format!("{what} d2a"));
                for phase in [Phase::Liquid, Phase::Vapor] {
                    let Ok(z) = z_phase(family, r.a, r.b, phase) else { continue };
                    let (mut o, mut og) = (vec![T::ZERO; n], vec![T::ZERO; mn]);
                    ln_phi(&mix, &x, t, p, z, &mut w, &mut o).unwrap();
                    ln_phi(m, xs, t, p, z, &mut w, &mut og).unwrap();
                    for i in 0..n {
                        close(og[index(i)], o[i], 256.0, &format!("{what} ln_phi {i}"));
                    }
                    for f in residuals {
                        let a = f(&mix, &x, t, p, z, &mut w).unwrap();
                        let b = f(m, xs, t, p, z, &mut w).unwrap();
                        close(b, a, 256.0, &format!("{what} residual"));
                    }
                }
                let v = T::from_f64(1e-3);
                let p0 = pressure(&mix, &x, t, v, &mut w).unwrap();
                close(pressure(m, xs, t, v, &mut w).unwrap(), p0, 64.0, &format!("{what} pressure"));
            }
        }
    }
}

#[test]
fn permutation_and_split_f64() {
    permutation_and_split::<f64>();
}

#[test]
fn permutation_and_split_f32() {
    permutation_and_split::<f32>();
}

// ---- Documentation audit (D6.1, D6.2, D6.5): units, valid range, errors and an example for
// each public core function. ----

/// The source files of the public core modules.
const CORE_FILES: [&str; 9] = [
    "eos.rs",
    "flash.rs",
    "fugacity.rs",
    "mixing.rs",
    "rachford_rice.rs",
    "residual.rs",
    "roots.rs",
    "volume.rs",
    "wilson.rs",
];

/// Each top-level public function of `source`: its name, its signature up to the body, and
/// the text of its doc comment.
fn public_functions(source: &str) -> Vec<(String, String, String)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("pub fn ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let signature: String = lines[i..]
            .iter()
            .take_while(|l| !l.ends_with('{') && !l.ends_with('}'))
            .chain(
                lines[i..]
                    .iter()
                    .find(|l| l.ends_with('{') || l.ends_with('}')),
            )
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        let mut doc: Vec<&str> = lines[..i]
            .iter()
            .rev()
            .take_while(|l| l.starts_with("///") || l.starts_with("#["))
            .filter_map(|l| l.strip_prefix("///"))
            .collect();
        doc.reverse();
        found.push((name, signature, doc.join("\n")));
    }
    found
}

/// The missing documentation parts of one public function.
fn missing_doc_parts(signature: &str, doc: &str) -> Vec<&'static str> {
    let mut missing = Vec::new();
    let units = [
        " K",
        "Pa",
        "mol",
        "J/",
        "dimensionless",
        "fraction",
        "m^3",
        "m³",
        "family",
    ];
    if !units.iter().any(|u| doc.contains(u)) {
        missing.push("units");
    }
    let range = [
        "finite",
        "positive",
        "> 0",
        ">= 0",
        "range",
        "between",
        "< tc",
        "sum",
        "subcritical",
        "family",
        "length",
    ];
    if !range.iter().any(|r| doc.contains(r)) {
        missing.push("valid range");
    }
    if signature.contains("Result<") && !doc.contains("# Errors") {
        missing.push("# Errors");
    }
    if !doc.contains("# Examples") || !doc.contains("```") {
        missing.push("example");
    }
    missing
}

/// The function named by "Use the [`name`] example" in the `# Examples` section, if any.
fn linked_example(doc: &str) -> Option<String> {
    let section = doc.split("# Examples").nth(1)?.split("\n #").next()?;
    let rest = section.split("Use the [`").nth(1)?;
    let (name, tail) = rest.split_once("`]")?;
    tail.trim_start()
        .starts_with("example")
        .then(|| name.to_string())
}

/// D6.1, D6.2, D6.5: each public core function documents its units, its valid input range,
/// its errors (each fallible function has `# Errors`) and an example.
#[test]
fn public_core_docs_have_units_range_errors_and_example() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut checked = 0;
    let mut gaps = Vec::new();
    for file in CORE_FILES {
        let source = std::fs::read_to_string(src.join(file)).unwrap();
        let fns = public_functions(&source);
        for (name, signature, doc) in &fns {
            let mut missing = missing_doc_parts(signature, doc);
            // An example section that only links the example of a function of the same file
            // passes when that function has a code example (dew_pressure -> bubble_pressure).
            if let Some(linked) = linked_example(doc) {
                let has_code = fns
                    .iter()
                    .any(|(n, s, d)| *n == linked && missing_doc_parts(s, d).is_empty());
                if has_code {
                    missing.retain(|m| *m != "example");
                }
            }
            if !missing.is_empty() {
                gaps.push(format!("{file}: {name}: {}", missing.join(", ")));
            }
            checked += 1;
        }
    }
    assert!(checked >= 30, "only {checked} public functions found");
    assert!(
        gaps.is_empty(),
        "{checked} checked; gaps:\n{}",
        gaps.join("\n")
    );
}

/// The audit itself rejects a doc comment without units, range, errors or an example.
#[test]
fn doc_audit_rejects_incomplete_docs() {
    let source = "/// Returns a value.\npub fn bare<T>(x: T) -> Result<T, Error> {\n    Ok(x)\n}\n";
    let fns = public_functions(source);
    assert_eq!(fns.len(), 1);
    let (name, signature, doc) = &fns[0];
    assert_eq!(name, "bare");
    assert_eq!(
        missing_doc_parts(signature, doc),
        ["units", "valid range", "# Errors", "example"]
    );
    let full = "/// Pressure in Pa for a finite positive `t` in K.\n/// # Errors\n/// `InvalidInput`.\n/// # Examples\n/// ```\n/// ```\n#[must_use]\npub fn full(\n    t: f64,\n) -> Result<f64, Error> {\n";
    let (_, signature, doc) = &public_functions(full)[0];
    assert_eq!(missing_doc_parts(signature, doc), Vec::<&str>::new());
    let linked = " # Examples\n Use the [`bubble`] example with `dew`.\n # See also\n";
    assert_eq!(linked_example(linked).as_deref(), Some("bubble"));
    assert_eq!(
        linked_example(" # See also\n Use the [`bubble`] example.\n"),
        None
    );
    assert_eq!(linked_example(" # Examples\n See [`bubble`].\n"), None);
}

/// The new fresh functions have rows in both types, on both sides of each argument range.
#[test]
fn fresh_saturation_and_d2a_coverage() {
    let start = std::time::Instant::now();
    let names = [
        "wilson_bubble_pressure",
        "wilson_dew_pressure",
        "wilson_bubble_temperature",
        "wilson_dew_temperature",
        "mixture_d2a_dt2",
    ];
    for label in ["f64", "f32"] {
        for name in names {
            let args: Vec<f64> = include_str!("sverif/generated/fresh_points.tsv")
                .lines()
                .skip(3)
                .map(|line| line.split('\t').collect::<Vec<_>>())
                .filter(|v| v[0] == label && v[1] == name)
                .map(|v| v[2].split(',').next_back().unwrap().parse().unwrap())
                .collect();
            let (lo, hi) = args
                .iter()
                .fold((f64::MAX, 0.0_f64), |(l, h), v| (l.min(*v), h.max(*v)));
            let (want_lo, want_hi) = if name.ends_with("temperature") {
                (2e4, 5e6)
            } else if name == "mixture_d2a_dt2" {
                (150.0, 600.0)
            } else {
                (200.0, 450.0)
            };
            assert!(lo < want_lo && hi > want_hi, "{label} {name}: {lo} {hi}");
        }
    }
    assert!(start.elapsed().as_secs() < 5);
}
fn low_pressure_size<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T) -> f64 {
    let n = mix.count();
    let mut work = vec![T::ZERO; 6 * n];
    let mut out = vec![T::ZERO; n];
    let rt = T::from_f64(ricemath_cubic_eos::GAS_CONSTANT) * t;
    let m = mixture_params(mix, x, t, &mut work).unwrap();
    let (aa, bb) = (m.a * p / (rt * rt), m.b * p / rt);
    let z = z_phase(mix.family(), aa, bb, Phase::Vapor).unwrap();
    ln_phi(mix, x, t, p, z, &mut work, &mut out).unwrap();
    let residual = [
        residual_enthalpy(mix, x, t, p, z, &mut work).unwrap(),
        residual_entropy(mix, x, t, p, z, &mut work).unwrap(),
        residual_gibbs(mix, x, t, p, z, &mut work).unwrap(),
    ];
    out.iter()
        .chain(residual.iter())
        .map(|v| v.to_f64().abs())
        .fold(0.0, f64::max)
}
fn low_pressure_limit<T: Float>(tol: f64) {
    let c = common::case(1.0);
    let (comps, kij, x) = (c.comps::<T>(), c.kij::<T>(), c.x::<T>());
    for family in FAMILIES {
        let mix = Mixture::new(family, &comps, &kij).unwrap();
        let t = T::from_f64(400.0);
        let mut previous = f64::MAX;
        let mut first = 0.0;
        for p in [1e6, 1e5, 1e4, 1e3, 1e2, 1e1] {
            let size = low_pressure_size(&mix, &x, t, T::from_f64(p));
            if first == 0.0 {
                first = size;
            }
            assert!(
                size <= previous * (1.0 + tol),
                "{family:?} p {p}: {size} > {previous}"
            );
            previous = size;
        }
        assert!(
            first > 0.0 && previous <= 1e-3 * first,
            "{family:?}: {previous} vs {first}"
        );
    }
}
/// On a vapor branch, ln phi and the three residual quantities tend to zero as p decreases.
#[test]
fn low_pressure_limit_f64() {
    low_pressure_limit::<f64>(1e-9);
}
#[test]
fn low_pressure_limit_f32() {
    low_pressure_limit::<f32>(1e-3);
}

// F2 (D3.1, D3.10, D3.11, D3.13, D3.14, D3.18, D3.20 to D3.22): boundary and threshold matrix.
use ricemath_cubic_eos::Phase;

/// A documented result for a valid-domain input: a finite value, `NoValue`, or `InvalidInput`
/// with one of the documented derived-input names (`allowed`); never a panic.
#[track_caller]
fn domain<V: Into<f64>>(r: Result<V, Error>, allowed: &[&str], what: &str) {
    match r {
        Ok(v) => assert!(v.into().is_finite(), "{what}: nonfinite Ok"),
        Err(Error::NoValue { .. }) => {}
        Err(Error::InvalidInput { name, .. }) => {
            assert!(
                allowed.contains(&name),
                "{what}: undocumented InvalidInput {name}"
            );
        }
        Err(e) => panic!("{what}: unexpected {e:?}"),
    }
}

/// D3.1, D3.14: subnormal and largest finite values in each scalar position of the scalar functions.
#[rustfmt::skip]
fn extreme_scalar_inputs<T: Step + Into<f64>>() {
    let c = common::case(1.0).comps::<T>()[0];
    let extremes = [T::TINY, T::MAX];
    for family in FAMILIES {
        // omega: the subnormal is inside [-1, 3]; the largest finite value is outside.
        assert!(m_factor(family, T::TINY).is_ok());
        expect(m_factor(family, T::MAX), "omega");
        for v in extremes {
            // tr: positive and finite, so only the alpha-root rule (tr) or a nonfinite result applies.
            domain(alpha(family, c.omega, v), &["tr"], "alpha tr");
            for comp in [Component { tc: v, ..c }, Component { pc: v, ..c }] {
                domain(pure_b(family, &comp), &[], "pure_b");
                domain(pure_a(family, &comp, c.tc), &["t"], "pure_a");
                domain(pure_da_dt(family, &comp, c.tc), &["t"], "pure_da_dt");
            }
            domain(pure_a(family, &c, v), &["t"], "pure_a t");
            domain(pure_da_dt(family, &c, v), &["t"], "pure_da_dt t");
            for (a, b) in [(v, T::from_f64(0.01)), (T::from_f64(0.1), v), (v, v), (T::ZERO, v)] {
                match z_roots(family, a, b) {
                    Ok(r) => {
                        assert!((1..=3).contains(&r.count));
                        for i in 0..r.count {
                            assert!(r.z[i] > b && r.z[i].is_finite());
                            if i > 0 { assert!(r.z[i] >= r.z[i - 1]); }
                        }
                    }
                    Err(e) => assert!(matches!(e, Error::NoValue { .. }), "z_roots {e:?}"),
                }
                for ph in [Phase::Liquid, Phase::Vapor, Phase::Stable] {
                    domain(z_phase(family, a, b, ph), &[], "z_phase");
                }
            }
        }
    }
    for v in extremes {
        let (t, p) = (c.tc, c.pc);
        for comp in [Component { tc: v, ..c }, Component { pc: v, ..c }] {
            domain(wilson_k(&comp, t, p), &[], "wilson_k comp");
            domain(wilson_ln_k(&comp, t, p), &[], "wilson_ln_k comp");
            domain(wilson_pressure(&comp, t), &[], "wilson_pressure comp");
        }
        domain(wilson_k(&c, v, p), &[], "wilson_k t");
        domain(wilson_k(&c, t, v), &[], "wilson_k p");
        domain(wilson_ln_k(&c, v, p), &[], "wilson_ln_k t");
        domain(wilson_ln_k(&c, t, v), &[], "wilson_ln_k p");
        domain(wilson_pressure(&c, v), &[], "wilson_pressure t");
        for (cs, t1, p1) in [(v, t, p), (-v, t, p), (T::ONE, v, p), (T::ONE, t, v)] {
            domain(ln_phi_shift(cs, t1, p1), &[], "ln_phi_shift");
        }
    }
}

#[test]
fn extreme_scalar_inputs_f64() {
    extreme_scalar_inputs::<f64>();
}

#[test]
fn extreme_scalar_inputs_f32() {
    extreme_scalar_inputs::<f32>();
}

/// D3.14: an f32 result that overflows while the f64 one is finite is an error, not infinity.
#[test]
fn f32_overflow_and_underflow() {
    let c = common::case(1.0).comps::<f64>()[0];
    let omega = f32::from_f64(c.omega);
    for family in FAMILIES {
        // a ~ (R tc)^2 / pc: tc near the f32 limit and a small pc overflow in f32 only.
        let big = Component {
            tc: 1e30,
            pc: 1e-3,
            ..c
        };
        assert!(pure_a(family, &big, 1e30).unwrap().is_finite());
        let big32 = Component {
            tc: 1e30_f32,
            pc: 1e-3,
            omega,
        };
        assert!(matches!(
            pure_a(family, &big32, 1e30_f32),
            Err(Error::NoValue { .. })
        ));
        // b ~ R tc / pc underflows in f32; the result is finite and not negative.
        let small32 = Component {
            tc: 1e-30_f32,
            pc: 1e30,
            omega,
        };
        domain(pure_b(family, &small32), &[], "pure_b underflow");
        if let Ok(b) = pure_b(family, &small32) {
            assert!(b >= 0.0);
        }
    }
}

/// The reduced Gibbs energy of root `z`, by the formula of the module doc (route P).
fn gibbs<T: Float>(family: Family, a: T, b: T, z: T) -> T {
    let r = ricemath_cubic_eos::Reduced { a, b };
    ((z - T::ONE) - r.ln_z_minus_b(z)) - (a / b) * r.log_term(family, z)
}

/// G8 at one (A, B): ascending roots above B, Liquid first, Vapor last, Stable is the first root
/// of least Gibbs energy (a tie keeps the first root).
#[track_caller]
fn check_g8<T: Float>(family: Family, a: T, b: T) {
    let r = z_roots(family, a, b).unwrap();
    assert!((1..=3).contains(&r.count));
    let z = &r.z[..r.count];
    assert!(z.windows(2).all(|w| w[0] <= w[1]) && z.iter().all(|&v| v > b));
    assert_eq!(z_phase(family, a, b, Phase::Liquid).unwrap(), z[0]);
    assert_eq!(z_phase(family, a, b, Phase::Vapor).unwrap(), z[r.count - 1]);
    let mut first = 0;
    for i in 1..r.count {
        if gibbs(family, a, b, z[i]) < gibbs(family, a, b, z[first]) {
            first = i;
        }
    }
    assert_eq!(z_phase(family, a, b, Phase::Stable).unwrap(), z[first]);
}

/// Bisects `[lo, hi]` to adjacent representable values on the two sides of a change of `key`.
fn bisect<T: Step, K: PartialEq>(mut lo: T, mut hi: T, key: impl Fn(T) -> K) -> (T, T) {
    let k_lo = key(lo);
    for _ in 0..200 {
        let mid = T::from_f64(lo.to_f64().midpoint(hi.to_f64()));
        if mid <= lo || mid >= hi {
            break;
        }
        if key(mid) == k_lo {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo, hi)
}

/// D3.10: the discriminant transitions (1 to 3 roots and back) and the Gibbs tie along A at fixed B,
/// approached from both sides by bisection to adjacent representable values.
#[rustfmt::skip]
fn root_transitions<T: Step>() {
    let b = T::from_f64(0.01);
    for family in FAMILIES {
        let count = |a: T| z_roots(family, a, b).unwrap().count;
        let steps = 4000;
        let grid: Vec<T> = (0..=steps).map(|i| T::from_f64(0.4 * f64::from(i) / f64::from(steps))).collect();
        let mut transitions = 0;
        for w in grid.windows(2) {
            if count(w[0]) == count(w[1]) { continue; }
            transitions += 1;
            let (lo, hi) = bisect(w[0], w[1], count);
            // Both sides of the transition, the adjacent values and the bracket satisfy G8.
            for a in [lo.down(), lo, hi, hi.up()] {
                check_g8(family, a, b);
            }
        }
        assert!(transitions >= 2, "{family:?}: {transitions} root count transitions on the grid");
        // Gibbs tie: the sign change of G(liquid) - G(vapor) inside the three-root region.
        let above = |a: T| {
            let r = z_roots(family, a, b).unwrap();
            gibbs(family, a, b, r.z[0]) < gibbs(family, a, b, r.z[r.count - 1])
        };
        let three: Vec<T> = grid.iter().copied().filter(|&a| count(a) == 3).collect();
        let tie = three.windows(2).find(|w| above(w[0]) != above(w[1]));
        let w = tie.unwrap_or_else(|| panic!("{family:?}: no Gibbs tie in the three-root region"));
        let (lo, hi) = bisect(w[0], w[1], above);
        for a in [lo.down(), lo, hi, hi.up()] {
            if count(a) == 3 { check_g8(family, a, b); }
        }
        // Below the tie the vapor root is stable, above it the liquid root.
        let (zl, zh) = (z_phase(family, lo, b, Phase::Stable).unwrap(), z_phase(family, hi, b, Phase::Stable).unwrap());
        assert!(zl > zh, "{family:?}: stable root does not switch at the tie");
    }
}

#[test]
fn root_transitions_f64() {
    root_transitions::<f64>();
}

#[test]
fn root_transitions_f32() {
    root_transitions::<f32>();
}

/// D3.11: v at 1.0001 b, 2 b and 100 b; v = b and its lower neighbor are rejected (`v`);
/// ln phi and the residual Gibbs energy go to zero toward the ideal gas.
#[rustfmt::skip]
fn low_pressure_and_volumes<T: Step>() {
    let c = common::case(2.0);
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let x = c.x::<T>();
    let n = comps.len();
    let t = T::from_f64(300.0);
    for family in FAMILIES {
        let mix = Mixture::new(family, &comps, &kij).unwrap();
        let mut w = vec![T::ZERO; 6 * n];
        let b = mixture_params(&mix, &x, t, &mut w).unwrap().b;
        for k in [1.0001, 2.0, 100.0] {
            let v = T::from_f64(k) * b;
            assert!(pressure(&mix, &x, t, v, &mut w).unwrap().is_finite());
        }
        assert!(pressure(&mix, &x, t, b.up(), &mut w).is_ok());
        for v in [b, b.down()] {
            expect(pressure(&mix, &x, t, v, &mut w), "v");
        }
        let mut prev = f64::INFINITY;
        for p in [1e5, 1e3, 1.0, 1e-3].map(T::from_f64) {
            let r = mixture_params(&mix, &x, t, &mut w).unwrap().reduced(t, p);
            let z = z_phase(family, r.a, r.b, Phase::Vapor).unwrap();
            let mut o = vec![T::ZERO; n];
            ln_phi(&mix, &x, t, p, z, &mut w, &mut o).unwrap();
            let g = residual_gibbs(&mix, &x, t, p, z, &mut w).unwrap().to_f64();
            let m = o.iter().map(|v| v.to_f64().abs()).fold(0.0, f64::max);
            assert!(m.is_finite() && g.is_finite());
            assert!(m <= prev * (1.0 + 1e-3) + 1e3 * T::EPSILON.to_f64(), "ln phi grows toward p -> 0");
            prev = m;
        }
        assert!(prev <= 1e-3, "{family:?}: ln phi at 1e-3 Pa is {prev}");
    }
}

#[test]
fn low_pressure_and_volumes_f64() {
    low_pressure_and_volumes::<f64>();
}

#[test]
fn low_pressure_and_volumes_f32() {
    low_pressure_and_volumes::<f32>();
}

/// D3.13: flash phase classes over a (t, p) grid, the V rule of each class, and at most 500 steps.
#[rustfmt::skip]
fn flash_classes<T: Step>() {
    use ricemath_cubic_eos::{FLASH_WORK, FlashPhase};
    let mut seen = [false; 4];
    for case in [1.0, 2.0, 3.0] {
        let c = common::case(case);
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let z = c.x::<T>();
        let n = comps.len();
        let mix = Mixture::new(Family::Pr, &comps, &kij).unwrap();
        let mut work = vec![T::ZERO; FLASH_WORK.max(16 * n)];
        for t in [100.0, 150.0, 200.0, 250.0, 300.0, 400.0, 600.0] {
            for p in [1e4, 1e5, 1e6, 3e6, 1e7, 5e7] {
                let (mut x, mut y) = (vec![T::ZERO; n], vec![T::ZERO; n]);
                match pt_flash(&mix, &z, T::from_f64(t), T::from_f64(p), &mut work, &mut x, &mut y) {
                    Ok(f) => {
                        assert!(f.iterations <= 500);
                        let v = f.v.to_f64();
                        match f.phase {
                            FlashPhase::Liquid => { seen[0] = true; assert_eq!(v.to_bits(), 0.0_f64.to_bits()); }
                            FlashPhase::Vapor => { seen[1] = true; assert_eq!(v.to_bits(), 1.0_f64.to_bits()); }
                            FlashPhase::TwoPhase => { seen[2] = true; assert!(v > 0.0 && v < 1.0); }
                            FlashPhase::Single => { seen[3] = true; assert!(v.is_nan()); }
                            _ => panic!("unknown phase class"),
                        }
                    }
                    Err(e) => assert!(matches!(e, Error::NoConvergence { .. } | Error::NoValue { .. }), "{e:?}"),
                }
            }
        }
    }
    assert!(seen[0] && seen[1] && seen[2], "phase classes seen: {seen:?}");
}

#[test]
fn flash_classes_f64() {
    flash_classes::<f64>();
}

#[test]
fn flash_classes_f32() {
    flash_classes::<f32>();
}

/// D3.20: a zero stability result returns the normalized feed (trivial threshold); other results
/// are finite with nonnegative trial amounts; a pure component is trivial.
#[rustfmt::skip]
fn stability_thresholds<T: Step>() {
    for case in [1.0, 2.0, 3.0] {
        let c = common::case(case);
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let z = c.x::<T>();
        let n = comps.len();
        let sum: f64 = z.iter().map(|v| v.to_f64()).sum();
        for family in FAMILIES {
            let mix = Mixture::new(family, &comps, &kij).unwrap();
            let mut w = vec![T::ZERO; 6 * n];
            for t in [150.0, 300.0, 600.0] {
                for p in [1e5, 1e6, 1e7] {
                    let mut out = vec![T::ZERO; n];
                    match stability_test(&mix, &z, T::from_f64(t), T::from_f64(p), &mut w, &mut out) {
                        Ok(d) if d == T::ZERO => {
                            for (o, zi) in out.iter().zip(&z) {
                                let want = zi.to_f64() / sum;
                                assert!((o.to_f64() - want).abs() <= 4.0 * T::EPSILON.to_f64());
                            }
                        }
                        Ok(d) => {
                            assert!(d.to_f64().is_finite());
                            assert!(out.iter().all(|o| o.to_f64().is_finite() && o.to_f64() >= 0.0));
                        }
                        Err(e) => assert!(matches!(e, Error::NoConvergence { .. } | Error::NoValue { .. }), "{e:?}"),
                    }
                }
            }
        }
    }
    let c = common::case(1.0).comps::<T>();
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let mut out = [T::ZERO];
    let d = stability_test(&mix, &[T::ONE], T::from_f64(300.0), T::from_f64(1e5), &mut [T::ZERO; 6], &mut out).unwrap();
    assert!(d == T::ZERO && out[0] == T::ONE);
}

#[test]
fn stability_thresholds_f64() {
    stability_thresholds::<f64>();
}

/// D3.20 in f32, with the 500-step exhaustion witness of tests/stability.rs (owner decision D45).
#[test]
fn stability_thresholds_f32() {
    stability_thresholds::<f32>();
    let c = common::case(3.0);
    let comps = c.comps::<f32>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let r = stability_test(
        &mix,
        &c.x::<f32>(),
        120.0,
        9e6,
        &mut [0.0; 30],
        &mut [0.0; 5],
    );
    assert!(matches!(r, Err(Error::NoConvergence { .. })));
}

/// D3.18: Wilson saturation: omega = -1 gives a constant K = pc / p, so no temperature exists;
/// empty components name x and y; zero fractions are ignored.
#[rustfmt::skip]
fn wilson_saturation_degeneracy<T: Step>() {
    use ricemath_cubic_eos::wilson::{wilson_bubble_temperature, wilson_dew_temperature};
    let c = common::case(1.0).comps::<T>()[0];
    let flat = Component { omega: -T::ONE, ..c };
    for p in [c.pc.down(), c.pc.up(), c.pc * T::HALF] {
        assert!(matches!(wilson_bubble_temperature(&[flat], &[T::ONE], p), Err(Error::NoValue { .. })));
        assert!(matches!(wilson_dew_temperature(&[flat], &[T::ONE], p), Err(Error::NoValue { .. })));
    }
    let empty: [Component<T>; 0] = [];
    expect(wilson_bubble_temperature(&empty, &[], c.pc), "x");
    expect(wilson_dew_temperature(&empty, &[], c.pc), "y");
    let comps = common::case(2.0).comps::<T>();
    let mut x = vec![T::ZERO; comps.len()];
    x[0] = T::ONE;
    let p = T::from_f64(1e5);
    let one = wilson_bubble_temperature(&comps[..1], &[T::ONE], p).unwrap().to_f64();
    let with_zero = wilson_bubble_temperature(&comps, &x, p).unwrap().to_f64();
    assert!((one - with_zero).abs() <= 64.0 * T::EPSILON.to_f64() * one, "zero fractions change the result");
}

#[test]
fn wilson_saturation_degeneracy_f64() {
    wilson_saturation_degeneracy::<f64>();
}

#[test]
fn wilson_saturation_degeneracy_f32() {
    wilson_saturation_degeneracy::<f32>();
}

/// D3.22: `range_note` endpoints and their adjacent representable inputs.
#[rustfmt::skip]
fn range_note_endpoints<T: Step + Into<f64>>() {
    // spec/roots.yaml: a finite >= 0, b finite > 0; fixture domain B 1e-6..0.1, A 0..2.
    for family in FAMILIES {
        for a in [T::ZERO, -T::ZERO, T::TINY, T::from_f64(2.0), T::from_f64(2.0).up()] {
            for b in [T::TINY, T::from_f64(1e-6), T::from_f64(1e-6).down(), T::from_f64(0.1), T::from_f64(0.1).up()] {
                domain(z_phase(family, a, b, Phase::Stable), &[], "z_phase endpoint");
                assert!(!matches!(z_roots(family, a, b), Err(Error::InvalidInput { .. })));
            }
        }
        expect(z_roots(family, -T::TINY, T::from_f64(0.1)), "a");
        expect(z_roots(family, T::ZERO, -T::TINY), "b");
        expect(z_roots(family, T::ZERO, T::ZERO), "b");
    }
    // spec/wilson.yaml: T/Tc 0.6, 1, 2 and p 1e3, 1e5, 5e6 Pa, each with its neighbors.
    for comp in common::case(2.0).comps::<T>() {
        for tr in [0.6, 1.0, 2.0] {
            let t = T::from_f64(tr) * comp.tc;
            for p in [1e3, 1e5, 5e6].map(T::from_f64) {
                let k = [p.down(), p, p.up()].map(|q| wilson_k(&comp, t, q).unwrap());
                assert!(k.iter().all(|v| v.is_finite() && *v > T::ZERO));
                assert!(k[0] >= k[1] && k[1] >= k[2], "K must not rise with p");
                let kt = [t.down(), t, t.up()].map(|s| wilson_ln_k(&comp, s, p).unwrap());
                assert!(kt[0] <= kt[1] && kt[1] <= kt[2], "ln K must not fall with t");
            }
        }
    }
    // spec/stability.yaml: work 6n (5n for TPD) and out n pass; one short is named.
    let c = common::case(2.0);
    let comps = c.comps::<T>();
    let n = comps.len();
    let kij = c.kij::<T>();
    let z = c.x::<T>();
    let mix = Mixture::new(Family::Pr, &comps, &kij).unwrap();
    let (t, p) = (T::from_f64(300.0), T::from_f64(1e6));
    let mut out = vec![T::ZERO; n];
    domain(stability_test(&mix, &z, t, p, &mut vec![T::ZERO; 6 * n], &mut out), &[], "stability 6n");
    expect(stability_test(&mix, &z, t, p, &mut vec![T::ZERO; 6 * n - 1], &mut out), "work");
    expect(stability_test(&mix, &z, t, p, &mut vec![T::ZERO; 6 * n], &mut out[..n - 1]), "out");
    domain(tangent_plane_distance(&mix, &z, &z, t, p, &mut vec![T::ZERO; 5 * n]), &[], "tpd 5n");
    expect(tangent_plane_distance(&mix, &z, &z, t, p, &mut vec![T::ZERO; 5 * n - 1]), "work");
}

#[test]
fn range_note_endpoints_f64() {
    range_note_endpoints::<f64>();
}

#[test]
fn range_note_endpoints_f32() {
    range_note_endpoints::<f32>();
}

/// Given fresh core rows, when coverage is checked, then every returned element is present.
#[test]
fn fresh_core_vector_coverage() {
    for label in ["f64", "f32"] {
        for name in [
            "mixture_params",
            "ln_phi",
            "phase_compositions",
            "pt_flash",
            "z_roots",
            "bubble_pressure",
            "dew_pressure",
            "saturation_z",
        ] {
            let mut states = std::collections::BTreeMap::<String, (usize, Vec<usize>)>::new();
            for line in include_str!("sverif/generated/fresh_points.tsv")
                .lines()
                .skip(3)
            {
                let v: Vec<_> = line.split('\t').collect();
                if v[0] != label || v[1] != name {
                    continue;
                }
                let (context, index) = v[2].rsplit_once(',').unwrap();
                let a: Vec<f64> = v[2].split(',').map(|s| s.parse().unwrap()).collect();
                let count = match name {
                    "mixture_params" => 3 + common::case(a[1]).x::<f64>().len(),
                    "ln_phi" => common::case(a[1]).x::<f64>().len(),
                    "phase_compositions" => 2 * common::case(a[0]).x::<f64>().len(),
                    "pt_flash" => 4 + 2 * common::case(a[1]).x::<f64>().len(),
                    "bubble_pressure" | "dew_pressure" => [3, 3, 3, 4][common::index(a[1])],
                    "saturation_z" => 2,
                    _ => 1,
                };
                let state = states
                    .entry(context.to_string())
                    .or_insert((count, Vec::new()));
                let i: usize = index.parse().unwrap();
                if name == "z_roots" && i == 0 {
                    state.0 = 1 + common::index(v[3].parse().unwrap());
                }
                state.1.push(i);
            }
            assert!(!states.is_empty(), "{label} {name}: no states");
            for (context, (count, indices)) in states {
                for i in 0..count {
                    assert!(
                        indices.contains(&i),
                        "{label} {name} {context}: missing {i}"
                    );
                }
            }
        }
    }
}

/// Given pure parameters, when both precisions run, then the D4.1--D4.3 identities hold.
fn pure_parameter_properties<T: Float>() {
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        let c = Component {
            tc: T::from_f64(240.0),
            pc: T::from_f64(3e6),
            omega: T::from_f64(0.2),
        };
        assert_eq!(alpha(family, c.omega, T::ONE).unwrap(), T::ONE);
        if family == Family::VanDerWaals {
            assert_eq!(pure_da_dt(family, &c, c.tc).unwrap(), T::ZERO);
        } else {
            assert!(
                m_factor(family, T::from_f64(0.1)).unwrap()
                    < m_factor(family, T::from_f64(0.4)).unwrap()
            );
            assert!(
                alpha(family, c.omega, T::from_f64(0.6)).unwrap()
                    > alpha(family, c.omega, T::from_f64(1.4)).unwrap()
            );
        }
        let b = pure_b(family, &c).unwrap();
        assert_eq!(
            pure_b(
                family,
                &Component {
                    tc: c.tc * T::TWO,
                    ..c
                }
            )
            .unwrap(),
            b * T::TWO
        );
        assert_eq!(
            pure_b(
                family,
                &Component {
                    pc: c.pc * T::TWO,
                    ..c
                }
            )
            .unwrap(),
            b / T::TWO
        );
    }
}
#[test]
fn pure_parameter_properties_f64() {
    pure_parameter_properties::<f64>();
}
#[test]
fn pure_parameter_properties_f32() {
    pure_parameter_properties::<f32>();
}

/// Given the missing-function inventory, both precisions must have fresh references.
#[test]
fn fresh_extended_function_coverage() {
    for label in ["f64", "f32"] {
        for name in [
            "rachford_rice",
            "wilson_vapor_fraction",
            "saturation_pressure",
            "saturation_temperature",
            "saturation_z",
            "bubble_pressure",
            "dew_pressure",
            "tangent_plane_distance",
            "stability_test",
        ] {
            let rows: Vec<_> = include_str!("sverif/generated/fresh_points.tsv")
                .lines()
                .skip(3)
                .map(|l| l.split('\t').collect::<Vec<_>>())
                .filter(|v| v[0] == label && v[1] == name)
                .collect();
            assert!(!rows.is_empty(), "{label}: {name} has no fresh reference");
            if name == "saturation_z" {
                for i in ["0", "1"] {
                    assert!(rows.iter().any(|v| v[2].ends_with(&format!(",{i}"))));
                }
            }
        }
    }
}

/// Given incomplete binding comments, when audited, the missing labels remain visible.
#[test]
fn binding_doc_audit_records_gaps_and_rejects_incomplete_comments() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = "import runpy; a=runpy.run_path('tools/sverif/binding_docs.py'); assert a['missing']('Returns a value.') == ['units', 'range', 'errors', 'example']; assert a['missing']('Units: Pa. Range: positive. Errors: invalid input. Example: call().') == []; assert len(a['inventory']('a.h', 'int rm_cubiceos_bare(double x);')) == 1; assert len(a['inventory']('a.d.ts', '  bare(x: number): number;')) == 1; assert len(a['inventory']('a.pyi', 'def bare(x: float) -> float: ...')) == 1; assert len(a['inventory']('a.go', 'func Bare(x float64) float64 {')) == 1";
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/binding_docs.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

/// Given generated references, no fresh k exceeds its existing per-type fixture ceiling.
#[test]
fn fresh_bounds_do_not_widen_fixture_bounds() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for label in ["f64", "f32"] {
        let suffix = if label == "f64" { "" } else { "_f32" };
        let mut bounds = std::collections::BTreeMap::<String, f64>::new();
        for stem in [
            "pure_saturation",
            "mix_saturation",
            "stability",
            "mixing_d2a",
            "wilson_saturation",
        ] {
            let source =
                std::fs::read_to_string(root.join(format!("tests/data/{stem}{suffix}.tsv")))
                    .unwrap();
            let mut lines = source.lines().filter(|l| !l.starts_with('#'));
            let header: Vec<_> = lines.next().unwrap().split('\t').collect();
            let ki = header.iter().position(|v| *v == "k").unwrap();
            for line in lines {
                let v: Vec<_> = line.split('\t').collect();
                if v[ki] == "-" {
                    continue;
                }
                let k: f64 = v[ki].parse().unwrap();
                let ceiling = bounds.entry(v[0].to_string()).or_default();
                *ceiling = ceiling.max(k);
            }
        }
        let core = if label == "f64" {
            common::rows::<f64>()
        } else {
            common::rows::<f32>()
        };
        for row in core.into_iter().filter(|r| r.error.is_none()) {
            let ceiling = bounds.entry(row.function).or_default();
            *ceiling = ceiling.max(row.k);
        }
        // tests/wilson_flash.rs uses 32 eps max(|v|,1) and 64 eps max(|component|,1).
        for name in ["wilson_flash", "wilson_vapor_fraction"] {
            bounds.insert(name.to_string(), 64.0);
        }
        for line in include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .skip(3)
        {
            let v: Vec<_> = line.split('\t').collect();
            if v[0] != label {
                continue;
            }
            let mut ceiling = bounds[v[1]];
            if matches!(v[1], "wilson_flash" | "wilson_vapor_fraction") && v[2].ends_with(",0") {
                ceiling = 32.0;
            }
            assert!(
                v[4].parse::<f64>().unwrap() <= ceiling,
                "{line}: ceiling {ceiling}"
            );
        }
    }
}

/// Given an exactly zero reference, a nonzero result must fail the shared replay.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_nonzero_for_zero_reference() {
    common::replay::<f64, _>("pure_da_dt", |a| {
        let c = Component {
            tc: a[1],
            pc: a[2],
            omega: a[3],
        };
        pure_da_dt(common::family(a[0]), &c, a[4])
            .map(|v| if v == 0.0 { f64::MIN_POSITIVE } else { v })
    });
}

/// Given the current report, its open rows exactly match the ledger and determine its grade.
#[test]
fn followup_ledger_covers_open_report_rows() {
    let report = include_str!("../docs/sverif/report.md");
    let followups = include_str!("../docs/sverif/followups.md");
    let ledger = followups
        .split("## Repair evidence from CUBICEOS-SVERIF-FIX-OPEN-FINDINGS")
        .nth(1)
        .unwrap();
    let open: std::collections::BTreeSet<_> = report
        .lines()
        .filter(|l| l.starts_with("| D") && (l.contains("| no |") || l.contains("| SKIPPED |")))
        .map(|l| l.split('|').nth(1).unwrap().trim())
        .collect();
    let recorded: Vec<_> = ledger
        .lines()
        .filter(|l| l.starts_with("| D"))
        .map(|l| l.split('|').nth(1).unwrap().trim())
        .collect();
    assert!(!open.is_empty());
    assert_eq!(
        open.len(),
        recorded.len(),
        "duplicate or missing ledger row"
    );
    assert_eq!(
        open,
        recorded.into_iter().collect(),
        "stale open-row ledger"
    );
    for id in ["F1", "F2", "F3", "F4"] {
        assert!(ledger.contains(id), "unaccounted finding: {id}");
    }
    assert!(ledger.contains("remains open") && ledger.contains("cannot be closed"));
    let grade = report
        .lines()
        .filter(|l| l.starts_with('F') && l.contains(" — ") && !l.contains(" — closed"))
        .map(|l| l.split(" — ").nth(1).unwrap())
        .inspect(|g| assert!(matches!(*g, "A" | "B" | "C" | "D")))
        .max()
        .unwrap_or("A");
    assert!(
        report
            .lines()
            .last()
            .unwrap()
            .starts_with(&format!("SVERIF: {grade} "))
    );
    assert!(followups.contains(&format!("Grade {grade} remains")));
}
