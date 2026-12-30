//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_cubic_eos::alpha::{
    AlphaForm, Conditions, alpha_derivs, ln_phi_alpha, mixture_ln_phi_alpha,
    mixture_pressure_alpha, mixture_z_alpha, pressure_alpha, pure_a_derivs, z_alpha,
};
use ricemath_cubic_eos::envelope::{
    EnvelopeOptions, EnvelopePoint, FullEnvelopeOptions, critical_point, critical_point_from,
    critical_work_size, full_envelope_work_size, full_phase_envelope, phase_envelope,
    phase_envelope_with_options,
};
use ricemath_cubic_eos::flash_energy::{EnergyFlashInput, IdealGasCp, ph_flash, ps_flash};
use ricemath_cubic_eos::flash_stable::pt_flash_stable;
use ricemath_cubic_eos::fugacity::{
    bubble_pressure, dew_pressure, saturation_pressure, saturation_temperature, saturation_z,
    stability_test, tangent_plane_distance,
};
use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
use ricemath_cubic_eos::mixing_ge::{
    KijModel, MixtureGe, huron_vidal_params, ln_phi_ge, vdw_asym_params, wong_sandler_params,
};
use ricemath_cubic_eos::wilson::{
    wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure, wilson_dew_temperature,
    wilson_flash, wilson_vapor_fraction,
};
use ricemath_cubic_eos::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, a, call, false);
}

/// The one form of `run` with a flag. A NaN in the result is permitted only where the flag is set. Reason:
/// the documentation of the PT flash functions says that the single-phase result has a NaN vapor fraction.
/// A NaN in the input is an error in both forms.
fn check<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    call: impl FnOnce() -> Result<R, E>,
    nan_result: bool,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(
            nan_result || !text.contains("NaN"),
            "{name}{a:?} gave {text}"
        );
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, call, false);
}

fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
    nan_result: bool,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    check(name, &a, || call(a), nan_result);
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

const PR: Family = Family::Pr;

fn comp(tc: f64, pc: f64, omega: f64) -> Component<f64> {
    Component { tc, pc, omega }
}

#[test]
fn pure_component_functions() {
    sweeps! {
        m_factor(w = 0.2) => m_factor(PR, w);
        alpha(w = 0.2, tr = 0.9) => alpha(PR, w, tr);
        pure_a(tc = 190.0, pc = 4.6e6, w = 0.01, t = 150.0) => pure_a(PR, &comp(tc, pc, w), t);
        pure_da_dt(tc = 190.0, pc = 4.6e6, w = 0.01, t = 150.0) => pure_da_dt(PR, &comp(tc, pc, w), t);
        pure_b(tc = 190.0, pc = 4.6e6, w = 0.01) => pure_b(PR, &comp(tc, pc, w));
        z_roots(a = 0.3, b = 0.05) => z_roots(PR, a, b);
        z_phase(a = 0.3, b = 0.05) => z_phase(PR, a, b, Phase::Vapor);
        ln_phi_shift(c = 1.0e-6, t = 300.0, p = 1.0e5) => ln_phi_shift(c, t, p);
        wilson_k(tc = 190.0, pc = 4.6e6, w = 0.01, t = 150.0, p = 1.0e6) => wilson_k(&comp(tc, pc, w), t, p);
        wilson_ln_k(tc = 190.0, pc = 4.6e6, w = 0.01, t = 150.0, p = 1.0e6) => wilson_ln_k(&comp(tc, pc, w), t, p);
        wilson_pressure(tc = 190.0, pc = 4.6e6, w = 0.01, t = 150.0) => wilson_pressure(&comp(tc, pc, w), t);
        saturation_pressure(tc = 190.0, pc = 4.6e6, w = 0.01, t = 150.0) => saturation_pressure(PR, &comp(tc, pc, w), t);
        saturation_z(tc = 190.0, pc = 4.6e6, w = 0.01, t = 150.0) => saturation_z(PR, &comp(tc, pc, w), t);
        saturation_temperature(tc = 190.0, pc = 4.6e6, w = 0.01, p = 1.0e6) => saturation_temperature(PR, &comp(tc, pc, w), p);
    }
}

#[test]
fn alpha_function_forms() {
    let cp = comp(190.0, 4.6e6, 0.01);
    sweeps! {
        alpha_derivs(l = 0.1, m = 0.9, n = 2.0, t = 150.0) => alpha_derivs(AlphaForm::Twu { l, m, n }, 190.0, t);
        alpha_derivs_mc(c1 = 0.5, c2 = 0.1, c3 = 0.0, t = 150.0) =>
            alpha_derivs(AlphaForm::MathiasCopeman { c1, c2, c3 }, 190.0, t);
        pure_a_derivs(tc = 190.0, t = 150.0) => pure_a_derivs(PR, AlphaForm::Rk1949, &comp(tc, 4.6e6, 0.01), t);
        pressure_alpha(t = 150.0, v = 1.0e-4) => pressure_alpha(PR, AlphaForm::Rk1949, &cp, t, v);
        z_alpha(t = 150.0, p = 1.0e6) => z_alpha(PR, AlphaForm::Rk1949, &cp, t, p, Phase::Vapor);
        ln_phi_alpha(t = 150.0, p = 1.0e6) => ln_phi_alpha(PR, AlphaForm::Rk1949, &cp, t, p, Phase::Vapor);
    }
}

fn binary() -> [Component<f64>; 2] {
    [comp(190.0, 4.6e6, 0.01), comp(305.0, 4.9e6, 0.1)]
}

#[test]
fn mixture_functions() {
    let comps = binary();
    let kij = [0.0, 0.02, 0.02, 0.0];
    let mix = Mixture::new(PR, &comps, &kij).unwrap();
    let forms = [AlphaForm::Rk1949, AlphaForm::Rk1949];
    sweeps! {
        mixture_params(x = 0.4, t = 200.0) => {
            let mut w = [0.0; 16];
            mixture_params(&mix, &[x, 1.0 - x], t, &mut w)
        };
        mixture_d2a_dt2(x = 0.4, t = 200.0) => {
            let mut w = [0.0; 16];
            mixture_d2a_dt2(&mix, &[x, 1.0 - x], t, &mut w)
        };
        pressure(x = 0.4, t = 200.0, v = 1.0e-3) => {
            let mut w = [0.0; 16];
            pressure(&mix, &[x, 1.0 - x], t, v, &mut w)
        };
        ln_phi(x = 0.4, t = 200.0, p = 1.0e6, z = 0.9) => {
            let (mut w, mut o) = ([0.0; 16], [0.0; 2]);
            ln_phi(&mix, &[x, 1.0 - x], t, p, z, &mut w, &mut o).map(|()| o)
        };
        residual_enthalpy(x = 0.4, t = 200.0, p = 1.0e6, z = 0.9) => {
            let mut w = [0.0; 16];
            residual_enthalpy(&mix, &[x, 1.0 - x], t, p, z, &mut w)
        };
        residual_entropy(x = 0.4, t = 200.0, p = 1.0e6, z = 0.9) => {
            let mut w = [0.0; 16];
            residual_entropy(&mix, &[x, 1.0 - x], t, p, z, &mut w)
        };
        residual_gibbs(x = 0.4, t = 200.0, p = 1.0e6, z = 0.9) => {
            let mut w = [0.0; 16];
            residual_gibbs(&mix, &[x, 1.0 - x], t, p, z, &mut w)
        };
        tangent_plane_distance(z = 0.4, w = 0.6, t = 200.0, p = 1.0e6) => {
            let mut k = [0.0; 32];
            tangent_plane_distance(&mix, &[z, 1.0 - z], &[w, 1.0 - w], t, p, &mut k)
        };
        stability_test(z = 0.4, t = 200.0, p = 1.0e6) => {
            let (mut k, mut o) = ([0.0; 64], [0.0; 2]);
            stability_test(&mix, &[z, 1.0 - z], t, p, &mut k, &mut o)
        };
        bubble_pressure(x = 0.4, t = 200.0) => {
            let (mut k, mut y) = ([0.0; 64], [0.0; 2]);
            bubble_pressure(&mix, &[x, 1.0 - x], t, &mut k, &mut y)
        };
        dew_pressure(x = 0.4, t = 200.0) => {
            let (mut k, mut y) = ([0.0; 64], [0.0; 2]);
            dew_pressure(&mix, &[x, 1.0 - x], t, &mut k, &mut y)
        };
        mixture_pressure_alpha(x = 0.4, t = 200.0, v = 1.0e-3) => {
            let mut w = [0.0; 32];
            mixture_pressure_alpha(&mix, &forms, &[x, 1.0 - x], t, v, &mut w)
        };
        mixture_z_alpha(x = 0.4, t = 200.0, p = 1.0e6) => {
            let mut w = [0.0; 32];
            let cond = Conditions { t, p, phase: Phase::Vapor };
            mixture_z_alpha(&mix, &forms, &[x, 1.0 - x], &cond, &mut w)
        };
        mixture_ln_phi_alpha(x = 0.4, t = 200.0, p = 1.0e6) => {
            let (mut w, mut o) = ([0.0; 32], [0.0; 2]);
            let cond = Conditions { t, p, phase: Phase::Vapor };
            mixture_ln_phi_alpha(&mix, &forms, &[x, 1.0 - x], &cond, &mut w, &mut o).map(|z| (z, o))
        };
    }
}

#[test]
fn flash_functions_with_a_nan_result() {
    let comps = binary();
    let kij = [0.0, 0.02, 0.02, 0.0];
    let mix = Mixture::new(PR, &comps, &kij).unwrap();
    sweep_with(
        "pt_flash",
        [0.4, 200.0, 1.0e6],
        |[z, t, p]| {
            let (mut w, mut x, mut y) = ([0.0; 128], [0.0; 2], [0.0; 2]);
            pt_flash(&mix, &[z, 1.0 - z], t, p, &mut w, &mut x, &mut y)
        },
        true,
    );
    sweep_with(
        "pt_flash_stable",
        [0.4, 200.0, 1.0e6],
        |[z, t, p]| {
            let (mut w, mut x, mut y) = ([0.0; 256], [0.0; 2], [0.0; 2]);
            pt_flash_stable(&mix, &[z, 1.0 - z], t, p, &mut w, &mut x, &mut y)
        },
        true,
    );
}

#[test]
fn flash_and_phase_functions() {
    let comps = binary();
    sweeps! {
        rachford_rice(z = 0.4, k1 = 3.0, k2 = 0.2) => rachford_rice(&[z, 1.0 - z], &[k1, k2]);
        phase_compositions(z = 0.4, k1 = 3.0, k2 = 0.2, v = 0.3) => {
            let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
            phase_compositions(&[z, 1.0 - z], &[k1, k2], v, &mut x, &mut y).map(|()| (x, y))
        };
        translated_volume(x = 0.4, c1 = 1.0e-6, c2 = 2.0e-6, v = 1.0e-3) =>
            translated_volume(&[x, 1.0 - x], &[c1, c2], v);
        wilson_bubble_pressure(x = 0.4, t = 200.0) => wilson_bubble_pressure(&comps, &[x, 1.0 - x], t);
        wilson_dew_pressure(x = 0.4, t = 200.0) => wilson_dew_pressure(&comps, &[x, 1.0 - x], t);
        wilson_bubble_temperature(x = 0.4, p = 1.0e6) => wilson_bubble_temperature(&comps, &[x, 1.0 - x], p);
        wilson_dew_temperature(x = 0.4, p = 1.0e6) => wilson_dew_temperature(&comps, &[x, 1.0 - x], p);
        wilson_vapor_fraction(z = 0.4, t = 200.0, p = 1.0e6) => {
            let mut k = [0.0; 2];
            wilson_vapor_fraction(&comps, &[z, 1.0 - z], t, p, &mut k)
        };
        wilson_flash(z = 0.4, t = 200.0, p = 1.0e6) => {
            let (mut k, mut x, mut y) = ([0.0; 2], [0.0; 2], [0.0; 2]);
            wilson_flash(&comps, &[z, 1.0 - z], t, p, &mut k, &mut x, &mut y)
        };
    }
}

#[test]
fn energy_flash_and_envelope_functions() {
    let comps = binary();
    let kij = [0.0, 0.02, 0.02, 0.0];
    let mix = Mixture::new(PR, &comps, &kij).unwrap();
    let cp = [30.0];
    let ideal = [
        IdealGasCp {
            coefficients: &cp,
            t_ref: 298.15,
            p_ref: 1.0e5,
            h_ref: 0.0,
            s_ref: 0.0,
        },
        IdealGasCp {
            coefficients: &cp,
            t_ref: 298.15,
            p_ref: 1.0e5,
            h_ref: 0.0,
            s_ref: 0.0,
        },
    ];
    sweeps! {
        ph_flash(z = 0.4, p = 1.0e6, h = -3000.0, lo = 150.0, hi = 400.0) => {
            let (mut w, mut x, mut y) = ([0.0; 256], [0.0; 2], [0.0; 2]);
            let input = EnergyFlashInput { p, target: h, t_min: lo, t_max: hi };
            ph_flash(&mix, &[z, 1.0 - z], &ideal, input, &mut w, &mut x, &mut y)
        };
        ps_flash(z = 0.4, p = 1.0e6, s = -10.0, lo = 150.0, hi = 400.0) => {
            let (mut w, mut x, mut y) = ([0.0; 256], [0.0; 2], [0.0; 2]);
            let input = EnergyFlashInput { p, target: s, t_min: lo, t_max: hi };
            ps_flash(&mix, &[z, 1.0 - z], &ideal, input, &mut w, &mut x, &mut y)
        };
        critical_point(z = 0.4) => {
            let mut w = vec![0.0; critical_work_size(2)];
            critical_point(&mix, &[z, 1.0 - z], &mut w)
        };
        critical_point_from(z = 0.4, t = 270.0, v = 1.2e-4) => {
            let mut w = vec![0.0; critical_work_size(2)];
            critical_point_from(&mix, &[z, 1.0 - z], (t, v), &mut w)
        };
    }
}

#[test]
fn envelope_functions() {
    let comps = binary();
    let kij = [0.0, 0.02, 0.02, 0.0];
    let mix = Mixture::new(PR, &comps, &kij).unwrap();
    for z in SPECIAL {
        let mut w = vec![0.0; 4096];
        let mut out = [EnvelopePoint::<f64>::default(); 4];
        let mut inc = [0.0; 2];
        let a = [z];
        run("phase_envelope", &a, || {
            phase_envelope(&mix, &[z, 1.0 - z], 200.0, &mut w, &mut out, &mut inc)
        });
        run("phase_envelope_with_options", &a, || {
            let options = EnvelopeOptions {
                step: z,
                ..EnvelopeOptions::default()
            };
            phase_envelope_with_options(
                &mix,
                &[0.4, 0.6],
                200.0,
                options,
                &mut w,
                &mut out,
                &mut inc,
            )
        });
        let mut w = vec![0.0; full_envelope_work_size(2).max(4096)];
        run("full_phase_envelope", &a, || {
            let options = FullEnvelopeOptions { step: z, points: 4 };
            full_phase_envelope(
                &mix,
                &[0.4, 0.6],
                200.0,
                options,
                &mut w,
                &mut out,
                &mut inc,
            )
        });
        run("full_phase_envelope", &a, || {
            let options = FullEnvelopeOptions {
                step: 0.1,
                points: 4,
            };
            full_phase_envelope(
                &mix,
                &[z, 1.0 - z],
                200.0,
                options,
                &mut w,
                &mut out,
                &mut inc,
            )
        });
    }
}

#[test]
fn excess_gibbs_functions() {
    let comps = binary();
    let a = [0.0, 0.02, 0.02, 0.0];
    let kij = KijModel::new(2, &a, &[], &[]).unwrap();
    let mix = MixtureGe::new(PR, &comps, kij).unwrap();
    sweeps! {
        vdw_asym_params(x = 0.4, t = 200.0) => {
            let mut w = [0.0; 16];
            vdw_asym_params(&mix, &[x, 1.0 - x], t, &mut w)
        };
        huron_vidal_params(x = 0.4, t = 200.0, ge = 10.0, g = 0.1) => {
            let mut w = [0.0; 16];
            huron_vidal_params(&mix, &[x, 1.0 - x], t, ge, &[g, g], &mut w)
        };
        wong_sandler_params(x = 0.4, t = 200.0, ge = 10.0, g = 0.1) => {
            let mut w = [0.0; 16];
            wong_sandler_params(&mix, &[x, 1.0 - x], t, ge, &[g, g], &mut w)
        };
        ln_phi_ge(x = 0.4, t = 200.0, p = 1.0e6, z = 0.9) => {
            let mut w = [0.0; 16];
            let params = vdw_asym_params(&mix, &[x, 1.0 - x], t, &mut w)?;
            let mut o = [0.0; 2];
            ln_phi_ge(&mix, &params, t, p, z, &w, &mut o).map(|()| o)
        };
    }
}

#[test]
fn whole_number_helpers() {
    for n in [0, 1, 2, usize::MAX, usize::MAX / 2, 1 << 40] {
        let r = catch_unwind(|| (critical_work_size(n), full_envelope_work_size(n)));
        assert!(
            r.is_ok(),
            "panic in critical_work_size or full_envelope_work_size({n})"
        );
    }
}

#[test]
fn empty_and_wrong_length_lists() {
    let comps = binary();
    let kij = [0.0, 0.02, 0.02, 0.0];
    let mix = Mixture::new(PR, &comps, &kij).unwrap();
    let mut w = [0.0; 128];
    let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
    let lists: [&[f64]; 4] = [&[], &[0.5], &[0.2, 0.3, 0.5], &[0.4, 0.6, 0.0, 0.0, 0.0]];
    for l in lists {
        run("mixture_params", l, || {
            mixture_params(&mix, l, 200.0, &mut w)
        });
        run("pressure", l, || pressure(&mix, l, 200.0, 1.0e-3, &mut w));
        run("pt_flash", l, || {
            pt_flash(&mix, l, 200.0, 1.0e6, &mut w, &mut x, &mut y)
        });
        run("rachford_rice", l, || rachford_rice(l, &[3.0, 0.2]));
        run("rachford_rice", l, || rachford_rice(&[0.4, 0.6], l));
        run("translated_volume", l, || {
            translated_volume(l, &[1.0e-6, 2.0e-6], 1.0e-3)
        });
        run("wilson_bubble_pressure", l, || {
            wilson_bubble_pressure(&comps, l, 200.0)
        });
        run("wilson_dew_temperature", l, || {
            wilson_dew_temperature(&comps, l, 1.0e6)
        });
        run("phase_compositions", l, || {
            phase_compositions(
                &[0.4, 0.6],
                &[3.0, 0.2],
                0.3,
                &mut x,
                &mut y[..l.len().min(2)],
            )
        });
    }
    let mut short = [0.0; 1];
    run("mixture_params", &[], || {
        mixture_params(&mix, &[0.4, 0.6], 200.0, &mut short)
    });
    run("ln_phi", &[], || {
        ln_phi(&mix, &[0.4, 0.6], 200.0, 1.0e6, 0.9, &mut w, &mut short)
    });
    run("pt_flash", &[], || {
        pt_flash(
            &mix,
            &[0.4, 0.6],
            200.0,
            1.0e6,
            &mut short,
            &mut [0.0; 1],
            &mut [0.0; 1],
        )
    });
    let none: [Component<f64>; 0] = [];
    run("Mixture::new", &[], || Mixture::new(PR, &none, &[]));
    run("Mixture::new", &[], || Mixture::new(PR, &comps, &[0.0]));
}

// not here: batch_kernel: a batch helper, no numbers to test
// not here: force_scalar_kernel: switch of the batch kernel, no numbers
// not here: error_kind: C-only helper of the error code
// not here: error_kind_name: C-only helper of the error code
// not here: note_text: C-only text of a note
// not here: version: gives a text
// not here: ge_ln_phi: C name of ln_phi_ge, tested above
// not here: ge_params: C name of the ge parameter functions, tested above
// not here: kij_value: method KijModel::value
// not here: mixture_check: C-only check of a mixture, Mixture::new is tested above
// not here: phase_envelope_size: C-only size helper
// not here: omega_a: takes a family only, no number argument
// not here: omega_b: takes a family only, no number argument
// not here: deltas: method of Family, no number argument
// not here: ln_z_minus_b: method of Reduced, gives a bare number; its callers check the inputs
// not here: log_term: method of Reduced, gives a bare number; its callers check the inputs
// not here: reduced: method of the parameter records, gives a bare number pair; its callers check the inputs
