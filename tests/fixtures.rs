//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use common::{Row, case, rows};
use ricemath_cubic_eos::{Family, Float, omega_a};

const PLAN: [&str; 23] = [
    "alpha",
    "ln_phi",
    "ln_phi_shift",
    "m_factor",
    "mixture_params",
    "omega_a",
    "omega_b",
    "phase_compositions",
    "pressure",
    "pt_flash",
    "pure_a",
    "pure_b",
    "pure_da_dt",
    "rachford_rice",
    "residual_enthalpy",
    "residual_entropy",
    "residual_gibbs",
    "translated_volume",
    "wilson_k",
    "wilson_ln_k",
    "wilson_pressure",
    "z_phase",
    "z_roots",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>().into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    for r in all {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert_eq!(r.scale.to_bits(), r.o.abs().to_bits(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.x.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(e == "NoValue" || e.starts_with("InvalidInput:"), "{r:?}");
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(&rows::<f64>());
    check_bounds(&rows::<f32>());
}

fn has(all: &[Row], function: &str, test: impl Fn(&[f64]) -> bool) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.is_none() && test(&r.args))
}

/// The hard cases of `PLAN.md` have value rows: small `B` (liquid roots near `B`), the
/// ideal-gas limit (1 kPa) of the fugacity and the residual properties, volumes just above
/// `b`, K values within 1e-6 of 1 and K values from 1e-8 to 1e5, the PR78 switch of `m`, the
/// three-root region, and flashes with a heavy component (PR78 branch).
#[test]
fn the_hard_cases_have_rows() {
    for all in [&rows::<f64>(), &rows::<f32>()] {
        assert!(has(all, "z_roots", |a| a[2] < 2e-6 && a[3] > 1.5));
        assert!(has(all, "z_roots", |a| a[3] > 2.5));
        assert!(has(all, "ln_phi", |a| a[3] < 2e3));
        assert!(has(all, "residual_entropy", |a| a[3] < 2e3));
        assert!(has(all, "m_factor", |a| a[1] > 0.491 && a[1] < 0.5));
        assert!(has(all, "rachford_rice", |a| (a[0] - 21.0).abs() < 0.5));
        assert!(has(all, "rachford_rice", |a| (a[0] - 22.0).abs() < 0.5));
        assert!(has(all, "pt_flash", |a| a[0] > 2.5 && (a[1] - 5.0).abs() < 0.5));
        assert!(has(all, "pressure", |a| a[3] < 1e-4));
    }
    let near_one = case(21.0).k;
    assert!((near_one[0] - 1.0).abs() < 2e-6 && (near_one[1] - 1.0).abs() < 2e-6);
}

/// The rows of `omega_a` replay (the van der Waals row is exact, 27/64; the others are
/// rounded constants); this also keeps every helper of `tests/common/` in use in this test
/// file.
#[test]
fn the_constants_replay() {
    let r = common::replay::<f64, _>("omega_a", |a| Ok(omega_a::<f64>(common::family(a[0]))));
    assert_eq!(r.counts(), (4, 0, 4));
    assert!(r.worst < 1.0);
    assert_eq!(
        omega_a::<f64>(Family::VanDerWaals).to_bits(),
        (27.0_f64 / 64.0).to_bits()
    );
}
