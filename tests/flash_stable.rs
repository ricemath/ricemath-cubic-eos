//! Given/When/Then checks for the stability-screened PT flash.
mod common;
mod tool_present;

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

fn references<T: Float>(precision: &str) {
    let mut count = 0;
    for line in include_str!("data/flash_stable.tsv")
        .lines()
        .filter(|l| l.starts_with("pt_flash_stable\t"))
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[5] != precision {
            continue;
        }
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let c = common::case(num(2));
        let comps = c.comps::<T>();
        let kij = c.kij::<T>();
        let mix = Mixture::new(common::family(num(1)), &comps, &kij).unwrap();
        let n = comps.len();
        let (mut work, mut x, mut y) = (
            vec![T::ZERO; n * n + 12 * n],
            vec![T::ZERO; n],
            vec![T::ZERO; n],
        );
        let result = pt_flash_stable(
            &mix,
            &c.x::<T>(),
            T::from_f64(num(3)),
            T::from_f64(num(4)),
            &mut work,
            &mut x,
            &mut y,
        );
        let flash = result.unwrap_or_else(|e| panic!("{line}: {e:?}"));
        assert_eq!(flash.phase, FlashPhase::TwoPhase, "{line}");
        let actual: Vec<_> = [flash.v, flash.z_liquid, flash.z_vapor]
            .into_iter()
            .chain(x)
            .chain(y)
            .map(Float::to_f64)
            .collect();
        for col in [7, 8] {
            for (a, b) in actual
                .iter()
                .zip(f[col].split(',').map(|v| v.parse::<f64>().unwrap()))
            {
                assert!(
                    (a - b).abs() <= num(6) * T::EPSILON.to_f64() * b.abs(),
                    "{line}: {a} != {b}"
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, 17);
}

/// Given independent O and X references, when replayed, then both precisions meet bounds.
#[test]
fn independent_references() {
    references::<f64>("64");
    references::<f32>("32");
    // Shared route P input validation is exercised through the existing fixture reader.
    assert!(
        common::replay::<f64, _>("wilson_k", |a| {
            let comp = ricemath_cubic_eos::Component {
                tc: a[0],
                pc: a[1],
                omega: a[2],
            };
            ricemath_cubic_eos::wilson_k(&comp, a[3], a[4])
        })
        .counts()
        .0 > 0
    );
}

/// Given stable pure and zero-support feeds, when screened, then no false split is returned.
#[test]
fn stable_and_zero_support() {
    for id in [1.0, 2.0] {
        let c = common::case(id);
        let comps = c.comps::<f64>();
        let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
        let n = comps.len();
        let mut z = vec![0.0; n];
        z[0] = 2.0;
        let (mut work, mut x, mut y) = (vec![0.0; n * n + 12 * n], vec![0.0; n], vec![0.0; n]);
        let f = pt_flash_stable(&mix, &z, 300.0, 1e5, &mut work, &mut x, &mut y).unwrap();
        assert_eq!(f.phase, FlashPhase::Single);
        assert!(f.v.is_nan());
        assert_eq!(f.iterations, 0);
        assert_eq!(x, y);
        assert_eq!(x[0], 1.0);
        assert_eq!(x.iter().sum::<f64>(), 1.0);
    }
}

/// Given a Rust-only extension, when user pages are checked, then other languages keep their API.
#[test]
fn rust_only_documentation() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
m = runpy.run_path('tools/check_pages.py')
f = m['available_functions']
c = {'existing': 'Existing function.', 'pt_flash_stable': 'New Rust function.'}
assert f(c, {'pt_flash_stable'}, rust=True) == c
assert f(c, {'pt_flash_stable'}, rust=False) == {'existing': 'Existing function.'}
assert f(c, set(), rust=False) == c
assert not m['check'](m['ROOT'])
",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given a nonconvergent stability trial, when flashed, then its error passes through.
#[test]
fn stability_failure_propagates() {
    let c = common::case(3.0);
    let comps = c.comps::<f32>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let n = comps.len();
    assert!(matches!(
        pt_flash_stable(
            &mix,
            &c.x::<f32>(),
            120.0,
            9e6,
            &mut vec![0.0; n * n + 12 * n],
            &mut vec![0.0; n],
            &mut vec![0.0; n]
        ),
        Err(Error::NoConvergence { .. })
    ));
}
