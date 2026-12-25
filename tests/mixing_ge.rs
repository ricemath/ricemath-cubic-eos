//! Tests of the asymmetric, temperature-dependent kij and the Huron-Vidal and Wong-Sandler rules.

mod tool_present;

use ricemath_cubic_eos::mixing_ge::{
    GE_WORK, GeParams, KijModel, MixtureGe, huron_vidal_params, ln_phi_ge, vdw_asym_params,
    wong_sandler_params,
};
use ricemath_cubic_eos::{
    Component, Error, Family, Float, MIX_WORK, Mixture, Phase, ln_phi, mixture_params, z_phase,
};

// Test inputs; the generator tools/oracle/gen_mixing_ge.py uses the same inputs.
const PAIRS: [[(f64, f64, f64); 2]; 2] = [
    [(190.564, 4.5992e6, 0.01142), (425.125, 3.796e6, 0.201)],
    [(304.13, 7.3773e6, 0.22394), (369.83, 4.248e6, 0.1523)],
];
const KA: [f64; 4] = [0.0, 0.03, 0.01, 0.0];
const KB: [f64; 4] = [0.0, 1.0e-4, -5.0e-5, 0.0];
const KC: [f64; 4] = [0.0, 2.0, -1.0, 0.0];
const MARGULES: f64 = 0.3;

fn family(code: &str) -> Family {
    match code {
        "1" => Family::Srk,
        "2" => Family::Pr,
        _ => Family::Pr78,
    }
}

fn comps<T: Float>(pair: usize) -> Vec<Component<T>> {
    PAIRS[pair]
        .iter()
        .map(|&(tc, pc, omega)| Component {
            tc: T::from_f64(tc),
            pc: T::from_f64(pc),
            omega: T::from_f64(omega),
        })
        .collect()
}

fn vec_of<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|&e| T::from_f64(e)).collect()
}

fn rule<T: Float>(
    name: &str,
    mix: &MixtureGe<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
) -> Result<GeParams<T>, Error> {
    let (x1, x2) = (x[0].to_f64(), x[1].to_f64());
    let rt = 8.314_462_618_153_24 * t.to_f64();
    let ge = T::from_f64(rt * MARGULES * x1 * x2);
    let lng = [
        T::from_f64(MARGULES * x2 * x2),
        T::from_f64(MARGULES * x1 * x1),
    ];
    match name {
        "vdw" => vdw_asym_params(mix, x, t, work),
        "hv" => huron_vidal_params(mix, x, t, ge, &lng, work),
        _ => wong_sandler_params(mix, x, t, ge, &lng, work),
    }
}

fn close<T: Float>(y: T, o: f64) -> bool {
    let (rel, abs) = if T::MANTISSA_DIGITS == 53 {
        (1e-9, 1e-12)
    } else {
        (1e-3, 1e-5)
    };
    (y.to_f64() - o).abs() <= rel * o.abs() + abs
}

fn replay<T: Float>() {
    let mut rows = 0;
    for line in include_str!("data/mixing_ge.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        let c = comps::<T>(f[2].parse().unwrap());
        let (ka, kb, kc) = (vec_of::<T>(&KA), vec_of::<T>(&KB), vec_of::<T>(&KC));
        let k = KijModel::new(2, &ka, &kb, &kc).unwrap();
        let mix = MixtureGe::new(family(f[1]), &c, k).unwrap();
        let x1: f64 = f[5].parse().unwrap();
        let x = vec_of::<T>(&[x1, 1.0 - x1]);
        let (t, p) = (
            T::from_f64(f[3].parse().unwrap()),
            T::from_f64(f[4].parse().unwrap()),
        );
        let mut work = [T::ZERO; 2 * GE_WORK];
        let par = rule(f[6], &mix, &x, t, &mut work).unwrap();
        let o: Vec<f64> = f[7..].iter().map(|s| s.parse().unwrap()).collect();
        if f[0] == "ln_phi_ge" {
            let mut out = [T::ZERO; 2];
            ln_phi_ge(&mix, &par, t, p, T::from_f64(o[2]), &work, &mut out).unwrap();
            assert!(close(out[0], o[0]) && close(out[1], o[1]), "ln phi: {line}");
        } else {
            assert!(close(par.a, o[0]) && close(par.b, o[1]), "a, b: {line}");
            let r = par.reduced(t, p);
            let z = z_phase(mix.family(), r.a, r.b, Phase::Vapor).unwrap();
            assert!(close(z, o[2]), "z: {line}");
        }
        rows += 1;
    }
    assert_eq!(rows, 288);
}

#[test]
fn oracle_rows_f64() {
    replay::<f64>();
}

#[test]
fn oracle_rows_f32() {
    replay::<f32>();
}

#[test]
fn constant_symmetric_kij_matches_the_present_mixture() {
    let c = comps::<f64>(0);
    let ka = [0.0, 0.04, 0.04, 0.0];
    let k = KijModel::new(2, &ka, &[], &[]).unwrap();
    let new = MixtureGe::new(Family::Pr, &c, k).unwrap();
    let old = Mixture::new(Family::Pr, &c, &ka).unwrap();
    let x = [0.4, 0.6];
    let mut w = [0.0; 2 * GE_WORK];
    let mut w_old = [0.0; 2 * MIX_WORK];
    let a = vdw_asym_params(&new, &x, 320.0, &mut w).unwrap();
    let b = mixture_params(&old, &x, 320.0, &mut w_old).unwrap();
    assert!((a.a - b.a).abs() <= 1e-14 * b.a && (a.b - b.b).abs() <= 1e-14 * b.b);
    let r = a.reduced(320.0, 3e6);
    let z = z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
    let (mut o1, mut o2) = ([0.0; 2], [0.0; 2]);
    ln_phi_ge(&new, &a, 320.0, 3e6, z, &w, &mut o1).unwrap();
    ln_phi(&old, &x, 320.0, 3e6, z, &mut w_old, &mut o2).unwrap();
    for (u, v) in o1.iter().zip(o2) {
        assert!((u - v).abs() <= 1e-12);
    }
}

#[test]
fn zero_excess_energy_pure_limit_matches_the_pure_component() {
    let c = comps::<f64>(1);
    let k = KijModel::new(2, &[], &[], &[]).unwrap();
    let mix = MixtureGe::new(Family::Srk, &c, k).unwrap();
    let old = Mixture::new(Family::Srk, &c, &[]).unwrap();
    let x = [1.0, 0.0];
    for name in ["hv", "ws"] {
        let mut w = [0.0; 2 * GE_WORK];
        let par = if name == "hv" {
            huron_vidal_params(&mix, &x, 350.0, 0.0, &[0.0; 2], &mut w)
        } else {
            wong_sandler_params(&mix, &x, 350.0, 0.0, &[0.0; 2], &mut w)
        }
        .unwrap();
        let r = par.reduced(350.0, 2e6);
        let z = z_phase(Family::Srk, r.a, r.b, Phase::Vapor).unwrap();
        let mut o1 = [0.0; 2];
        ln_phi_ge(&mix, &par, 350.0, 2e6, z, &w, &mut o1).unwrap();
        let mut wo = [0.0; 2 * MIX_WORK];
        let mut o2 = [0.0; 2];
        ln_phi(&old, &x, 350.0, 2e6, z, &mut wo, &mut o2).unwrap();
        assert!((o1[0] - o2[0]).abs() <= 1e-10, "{name}: {o1:?} {o2:?}");
    }
}

#[test]
fn asymmetric_matrix_is_accepted_and_the_present_mixture_rejects_it() {
    let c = comps::<f64>(0);
    assert!(Mixture::new(Family::Pr, &c, &[0.0, 0.03, 0.01, 0.0]).is_err());
    let k = KijModel::new(2, &KA, &[], &[]).unwrap();
    assert_eq!(k.value(0, 1, 300.0), 0.03);
    assert_eq!(k.value(1, 0, 300.0), 0.01);
    let kt = KijModel::new(2, &KA, &KB, &KC).unwrap();
    assert!((kt.value(0, 1, 300.0) - (0.03 + 0.03 + 2.0 / 300.0)).abs() < 1e-15);
}

fn invalid<R>(r: Result<R, Error>, name: &str) {
    let r = r.map(|_| ());
    assert!(
        matches!(r, Err(Error::InvalidInput { name: n, .. }) if n == name),
        "{name}"
    );
}

#[test]
fn invalid_inputs_are_named() {
    invalid(KijModel::<f64>::new(0, &[], &[], &[]), "n");
    invalid(KijModel::new(2, &[0.0; 3], &[], &[]), "kij_a");
    invalid(KijModel::new(2, &[], &[0.0, 0.0, 0.0, 1e-3], &[]), "kij_b");
    invalid(
        KijModel::new(2, &[], &[], &[0.0, f64::NAN, 0.0, 0.0]),
        "kij_c",
    );
    let c = comps::<f64>(0);
    let k1 = KijModel::new(1, &[], &[], &[]).unwrap();
    invalid(MixtureGe::new(Family::Pr, &c, k1), "comps");
    let k = KijModel::new(2, &[0.0, 1.0, 0.0, 0.0], &[], &[]).unwrap();
    let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
    let mut w = [0.0; 2 * GE_WORK];
    let x = [0.5, 0.5];
    invalid(vdw_asym_params(&mix, &x, 300.0, &mut w), "kij");
    let k = KijModel::new(2, &[], &[], &[]).unwrap();
    let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
    invalid(vdw_asym_params(&mix, &[1.0], 300.0, &mut w), "x");
    invalid(vdw_asym_params(&mix, &x, 0.0, &mut w), "t");
    invalid(vdw_asym_params(&mix, &x, 300.0, &mut w[..7]), "work");
    let g = [0.0; 2];
    invalid(huron_vidal_params(&mix, &x, -1.0, 0.0, &g, &mut w), "t");
    invalid(
        huron_vidal_params(&mix, &x, 300.0, f64::NAN, &g, &mut w),
        "ge",
    );
    invalid(
        huron_vidal_params(&mix, &x, 300.0, 0.0, &g[..1], &mut w),
        "ln_gamma",
    );
    invalid(
        huron_vidal_params(&mix, &x, 300.0, 0.0, &[0.0, f64::INFINITY], &mut w),
        "ln_gamma",
    );
    invalid(
        huron_vidal_params(&mix, &[-1.0, 2.0], 300.0, 0.0, &g, &mut w),
        "x",
    );
    invalid(
        wong_sandler_params(&mix, &x, 300.0, 0.0, &g, &mut w[..3]),
        "work",
    );
    invalid(wong_sandler_params(&mix, &x, 0.0, 0.0, &g, &mut w), "t");
    invalid(
        wong_sandler_params(&mix, &x, 300.0, f64::NAN, &g, &mut w),
        "ge",
    );
    let par = vdw_asym_params(&mix, &x, 300.0, &mut w).unwrap();
    let mut out = [0.0; 2];
    let r = par.reduced(300.0, 1e6);
    invalid(
        ln_phi_ge(&mix, &par, 300.0, 1e6, r.b * 0.5, &w, &mut out),
        "z",
    );
    invalid(ln_phi_ge(&mix, &par, 0.0, 1e6, 1.0, &w, &mut out), "t");
    invalid(ln_phi_ge(&mix, &par, 300.0, -1.0, 1.0, &w, &mut out), "p");
    invalid(ln_phi_ge(&mix, &par, 300.0, 1e6, 0.0, &w, &mut out), "z");
    invalid(
        ln_phi_ge(&mix, &par, 300.0, 1e6, 1.0, &w[..3], &mut out),
        "work",
    );
    invalid(
        ln_phi_ge(&mix, &par, 300.0, 1e6, 1.0, &w, &mut out[..1]),
        "out",
    );
    let zero = GeParams { a: 0.0, b: 1e-5 };
    invalid(
        ln_phi_ge(&mix, &zero, 300.0, 1e6, 1.0, &w, &mut out),
        "params",
    );
}

#[test]
fn huron_vidal_rejects_nonpositive_a() {
    let c = comps::<f64>(0);
    let k = KijModel::new(2, &[], &[], &[]).unwrap();
    let mix = MixtureGe::new(Family::Pr, &c, k).unwrap();
    let mut w = [0.0; 2 * GE_WORK];
    let r = huron_vidal_params(&mix, &[0.5, 0.5], 300.0, 1e9, &[0.0; 2], &mut w);
    assert!(matches!(r, Err(Error::NoValue { .. })));
}

/// Given Rust-only mixing rules, when pages are checked, then availability and footers agree.
#[test]
fn mixing_rule_documentation_pages() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
api = runpy.run_path('tools/check_pages.py')
root = api['ROOT']
text = (root / 'docs/pages/functions.md').read_text()
blocks = dict(api['sections'](text))
names = {'value', 'vdw_asym_params', 'huron_vidal_params',
         'wong_sandler_params', 'ln_phi_ge'}
for name in names:
    assert '**Availability:** Rust only.' in blocks[name], name
canonical = {name: api['plain_words'](blocks[name]) for name in names}
assert api['available_functions'](canonical, names, rust=True) == canonical
assert not api['available_functions'](canonical, names, rust=False)
assert not api['check'](root), api['check'](root)
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
