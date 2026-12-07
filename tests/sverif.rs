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
