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

/// D1.14, D1.16, D6.6: the root docs say the extension functions are module-only. Call each one
/// by its documented module path and check that the root docs and PLAN.md agree with that.
#[test]
fn extension_functions_by_module_path() {
    use ricemath_cubic_eos::fugacity::{
        SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure,
        saturation_temperature, saturation_z, stability_test, tangent_plane_distance,
    };
    use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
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
