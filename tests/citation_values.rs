//! Numeric checks of the derivations in `docs/methods/`: each test evaluates the starting
//! equation of a derivation with the public functions and compares it with the result that the
//! derivation gives. Inputs are plain test inputs; the expected values come from the formulas.

use ricemath_cubic_eos::{
    Component, Family, GAS_CONSTANT, MIX_WORK, Mixture, Phase, ln_phi, ln_phi_shift,
    mixture_params, omega_a, omega_b, pressure, residual_enthalpy, residual_entropy,
    residual_gibbs, translated_volume, z_phase, z_roots,
};

const R: f64 = GAS_CONSTANT;

fn close(got: f64, want: f64, rel: f64) {
    let scale = want.abs().max(1e-300);
    assert!(
        (got - want).abs() <= rel * scale,
        "got {got:e}, want {want:e}"
    );
}

/// `docs/methods/eos.md#omega_a`: the triple root of the cubic at the critical point.
#[test]
fn omega_triple_root_conditions() {
    for fam in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        let (d1, d2) = fam.deltas::<f64>();
        let (u, w) = (d1 + d2, d1 * d2);
        let (a, b) = (omega_a::<f64>(fam), omega_b::<f64>(fam));
        let zc = (1.0 - (u - 1.0) * b) / 3.0;
        close(3.0 * zc * zc, a + w * b * b - u * b * (b + 1.0), 1e-13);
        close(zc * zc * zc, a * b + w * b * b * (b + 1.0), 1e-13);
    }
}

/// The closed forms of the derivation: vdW 1/8, 27/64; SRK with 2^(1/3); PR the printed digits.
#[test]
fn omega_closed_forms() {
    assert_eq!(omega_b::<f64>(Family::VanDerWaals), 0.125);
    assert_eq!(omega_a::<f64>(Family::VanDerWaals), 27.0 / 64.0);
    let c = 2.0_f64.cbrt();
    close(omega_b::<f64>(Family::Srk), (c - 1.0) / 3.0, 1e-14);
    close(omega_a::<f64>(Family::Srk), 1.0 / (9.0 * (c - 1.0)), 1e-14);
    close(omega_b::<f64>(Family::Pr), 0.077_796_1, 1e-6);
    close(omega_a::<f64>(Family::Pr), 0.457_235_5, 1e-7);
    let b = omega_b::<f64>(Family::Pr);
    assert!((64.0 * b * b * b + 6.0 * b * b + 12.0 * b - 1.0).abs() < 1e-14);
}

/// `docs/methods/roots.md#z_roots`: each root satisfies `1 = 1/(Z-B) - A/((Z+d1 B)(Z+d2 B))`.
#[test]
fn z_roots_satisfy_pressure_equation() {
    for fam in [Family::VanDerWaals, Family::Srk, Family::Pr] {
        let (d1, d2) = fam.deltas::<f64>();
        let (a, b) = (0.25, 0.04);
        let r = z_roots(fam, a, b).expect("roots");
        assert!(r.count >= 1);
        for &z in &r.z[..r.count] {
            assert!(z > b);
            close(
                1.0 / (z - b) - a / ((z + d1 * b) * (z + d2 * b)),
                1.0,
                1e-10,
            );
        }
    }
}

fn pure() -> [Component<f64>; 1] {
    [Component {
        tc: 190.6,
        pc: 4.6e6,
        omega: 0.011,
    }]
}

fn gibbs_at(mix: &Mixture<'_, f64>, x: &[f64], t: f64, p: f64) -> f64 {
    let mut work = [0.0; 3 * MIX_WORK];
    let mp = mixture_params(mix, x, t, &mut work).expect("params");
    let red = mp.reduced(t, p);
    let z = z_phase(Family::Pr, red.a, red.b, Phase::Stable).expect("z");
    residual_gibbs(mix, x, t, p, z, &mut work).expect("g")
}

/// `docs/methods/residual.md`: `S_res = -dG_res/dT` at constant `P`, and `H = G + T S`.
#[test]
fn residual_properties_follow_the_derivation() {
    let comps = pure();
    let mix = Mixture::new(Family::Pr, &comps, &[]).expect("mix");
    let x = [1.0];
    let (t, p) = (150.0, 2.0e6);
    let mut work = [0.0; 3 * MIX_WORK];
    let mp = mixture_params(&mix, &x, t, &mut work).expect("params");
    let red = mp.reduced(t, p);
    let z = z_phase(Family::Pr, red.a, red.b, Phase::Stable).expect("z");
    let g = residual_gibbs(&mix, &x, t, p, z, &mut work).expect("g");
    let s = residual_entropy(&mix, &x, t, p, z, &mut work).expect("s");
    let h = residual_enthalpy(&mix, &x, t, p, z, &mut work).expect("h");
    close(h, g + t * s, 1e-9);
    let dt = 1e-3;
    let ds = -(gibbs_at(&mix, &x, t + dt, p) - gibbs_at(&mix, &x, t - dt, p)) / (2.0 * dt);
    close(s, ds, 1e-6);
    // pure fluid: ln phi = G_res / (R T)
    let mut out = [0.0];
    ln_phi(&mix, &x, t, p, z, &mut work, &mut out).expect("ln phi");
    close(out[0] * R * t, g, 1e-10);
}

/// `docs/methods/fugacity.md#ln_phi`: the sum of `x_i ln phi_i` is `G_res / (R T)`.
#[test]
fn mixture_ln_phi_sums_to_gibbs() {
    let comps = [
        Component {
            tc: 190.6,
            pc: 4.6e6,
            omega: 0.011,
        },
        Component {
            tc: 305.3,
            pc: 4.87e6,
            omega: 0.099,
        },
    ];
    let kij = [0.0, 0.03, 0.03, 0.0];
    let mix = Mixture::new(Family::Pr, &comps, &kij).expect("mix");
    let x = [0.3, 0.7];
    let (t, p) = (250.0, 3.0e6);
    let mut work = [0.0; 3 * MIX_WORK];
    let mp = mixture_params(&mix, &x, t, &mut work).expect("params");
    let red = mp.reduced(t, p);
    let z = z_phase(Family::Pr, red.a, red.b, Phase::Stable).expect("z");
    let mut out = [0.0; 2];
    ln_phi(&mix, &x, t, p, z, &mut work, &mut out).expect("ln phi");
    let g = residual_gibbs(&mix, &x, t, p, z, &mut work).expect("g");
    close(x[0] * out[0] + x[1] * out[1], g / (R * t), 1e-9);
}

/// `docs/methods/volume.md#pressure`: the pressure at `v = Z R T / P` returns `P`.
#[test]
fn pressure_at_root_volume_returns_p() {
    let comps = pure();
    let mix = Mixture::new(Family::Pr, &comps, &[]).expect("mix");
    let x = [1.0];
    let (t, p) = (150.0, 2.0e6);
    let mut work = [0.0; 3 * MIX_WORK];
    let mp = mixture_params(&mix, &x, t, &mut work).expect("params");
    let red = mp.reduced(t, p);
    for ph in [Phase::Liquid, Phase::Vapor] {
        let z = z_phase(Family::Pr, red.a, red.b, ph).expect("z");
        let v = z * R * t / p;
        close(pressure(&mix, &x, t, v, &mut work).expect("p"), p, 1e-9);
    }
}

/// `docs/methods/volume.md#ln_phi_shift`: the shift is `-c P / (R T)`; `v_t = v - sum x_i c_i`.
#[test]
fn volume_shift_formulas() {
    close(
        ln_phi_shift(2.0e-6, 300.0, 1.0e6).expect("s"),
        -(2.0e-6 * 1.0e6) / (R * 300.0),
        1e-14,
    );
    let vt = translated_volume(&[0.25, 0.75], &[1.0e-6, 3.0e-6], 1.0e-4).expect("vt");
    close(vt, 1.0e-4 - (0.25 * 1.0e-6 + 0.75 * 3.0e-6), 1e-13);
}

fn ln_phi_of(mix: &Mixture<'_, f64>, x: &[f64], t: f64, p: f64, z: f64) -> Vec<f64> {
    let mut work = [0.0; 3 * MIX_WORK];
    let mut out = vec![0.0; x.len()];
    ln_phi(mix, x, t, p, z, &mut work, &mut out).expect("ln phi");
    out
}

fn root_of(mix: &Mixture<'_, f64>, x: &[f64], t: f64, p: f64, ph: Phase) -> f64 {
    let mut work = [0.0; 3 * MIX_WORK];
    let red = mixture_params(mix, x, t, &mut work)
        .expect("params")
        .reduced(t, p);
    z_phase(Family::Pr, red.a, red.b, ph).expect("z")
}

/// `docs/methods/fugacity.md#saturation_pressure`: at the saturation pressure `ln phi` of the
/// liquid root equals `ln phi` of the vapor root.
#[test]
fn saturation_pressure_equal_fugacity() {
    let comps = pure();
    let mix = Mixture::new(Family::Pr, &comps, &[]).expect("mix");
    let x = [1.0];
    let t = 150.0;
    let p =
        ricemath_cubic_eos::fugacity::saturation_pressure(Family::Pr, &comps[0], t).expect("psat");
    let zl = root_of(&mix, &x, t, p, Phase::Liquid);
    let zv = root_of(&mix, &x, t, p, Phase::Vapor);
    assert!(zl < zv);
    let (l, v) = (
        ln_phi_of(&mix, &x, t, p, zl)[0],
        ln_phi_of(&mix, &x, t, p, zv)[0],
    );
    assert!((l - v).abs() < 1e-8, "{l} {v}");
}

/// `docs/methods/flash.md#pt_flash`: `x_i phi_i(L) = y_i phi_i(V)` and `z_i = V y_i + (1 - V) x_i`.
#[test]
fn pt_flash_fixed_point_conditions() {
    let comps = [
        Component {
            tc: 190.6,
            pc: 4.6e6,
            omega: 0.011,
        },
        Component {
            tc: 369.8,
            pc: 4.25e6,
            omega: 0.152,
        },
    ];
    let mix = Mixture::new(Family::Pr, &comps, &[]).expect("mix");
    let z = [0.5, 0.5];
    let (t, p) = (250.0, 2.0e6);
    let (mut work, mut x, mut y) = ([0.0; 6 * 2 + 3 * MIX_WORK], [0.0; 2], [0.0; 2]);
    let f = ricemath_cubic_eos::pt_flash(&mix, &z, t, p, &mut work, &mut x, &mut y).expect("flash");
    assert_eq!(f.phase, ricemath_cubic_eos::FlashPhase::TwoPhase);
    let (pl, pv) = (
        ln_phi_of(&mix, &x, t, p, f.z_liquid),
        ln_phi_of(&mix, &y, t, p, f.z_vapor),
    );
    for i in 0..2 {
        close(f.v * y[i] + (1.0 - f.v) * x[i], z[i], 1e-9);
        let lhs = x[i].ln() + pl[i];
        let rhs = y[i].ln() + pv[i];
        assert!((lhs - rhs).abs() < 1e-7, "{lhs} {rhs}");
    }
    // stability: the feed is unstable, so the tangent-plane test is negative
    let mut w = [0.0; 6 * 2];
    let mut out = [0.0; 2];
    let s = ricemath_cubic_eos::fugacity::stability_test(&mix, &z, t, p, &mut w, &mut out)
        .expect("stability");
    assert!(s < 0.0);
    // the distance at the feed itself is zero
    let d = ricemath_cubic_eos::fugacity::tangent_plane_distance(&mix, &z, &z, t, p, &mut w)
        .expect("tpd");
    assert!(d.abs() < 1e-12);
}

/// `docs/methods/envelope.md#critical_point_from`: for one component the critical point is the
/// input `Tc` and `Pc` of the family (the triple root of the cubic).
#[test]
fn critical_point_of_pure_fluid() {
    let comps = pure();
    let mix = Mixture::new(Family::Pr, &comps, &[]).expect("mix");
    let mut work = vec![0.0; ricemath_cubic_eos::envelope::critical_work_size(1)];
    let cp = ricemath_cubic_eos::envelope::critical_point(&mix, &[1.0], &mut work).expect("cp");
    close(cp.t, comps[0].tc, 1e-5);
    close(cp.p, comps[0].pc, 1e-4);
    // For a pure fluid, the null quadratic and cubic amount forms reduce to
    // dP/dv = d2P/dv2 = 0. Differentiate the defining pressure analytically.
    let mp = mixture_params(&mix, &[1.0], cp.t, &mut work).expect("params");
    let (d1, d2) = Family::Pr.deltas::<f64>();
    let denominator = (cp.v + d1 * mp.b) * (cp.v + d2 * mp.b);
    let slope = 2.0 * cp.v + (d1 + d2) * mp.b;
    let repulsive = R * cp.t / (cp.v - mp.b).powi(2);
    let dp = -repulsive + mp.a * slope / denominator.powi(2);
    let curvature = 2.0 * R * cp.t / (cp.v - mp.b).powi(3);
    let d2p = curvature + 2.0 * mp.a / denominator.powi(2)
        - 2.0 * mp.a * slope.powi(2) / denominator.powi(3);
    assert!(dp.abs() < 1e-5 * repulsive);
    assert!(d2p.abs() < 1e-4 * curvature);
}

/// Given a positive polynomial Cp and its integrated caloric targets, both energy flashes
/// recover the temperature. This checks the starting equations of the caloric derivation.
#[test]
fn energy_flash_inverts_integrated_heat_capacity() {
    use ricemath_cubic_eos::flash_energy::{EnergyFlashInput, IdealGasCp, ph_flash, ps_flash};
    let comps = pure();
    let mix = Mixture::new(Family::Pr, &comps, &[]).expect("mix");
    let (t, p) = (320.0_f64, 2e5);
    let ideal = [IdealGasCp {
        coefficients: &[30.0, 0.01],
        t_ref: 300.0,
        p_ref: 1e5,
        h_ref: 10.0,
        s_ref: 2.0,
    }];
    let mut work = [0.0; 12];
    let z = root_of(&mix, &[1.0], t, p, Phase::Stable);
    let h = 10.0
        + 30.0 * (t - 300.0)
        + 0.01 * (t * t - 300.0 * 300.0) / 2.0
        + residual_enthalpy(&mix, &[1.0], t, p, z, &mut work).expect("h");
    let s = 2.0 + 30.0 * (t / 300.0).ln() + 0.01 * (t - 300.0) - R * (p / 1e5).ln()
        + residual_entropy(&mix, &[1.0], t, p, z, &mut work).expect("s");
    for (solve, target) in [ph_flash, ps_flash].into_iter().zip([h, s]) {
        let input = EnergyFlashInput {
            p,
            target,
            t_min: 280.0,
            t_max: 370.0,
        };
        let result = solve(
            &mix,
            &[1.0],
            &ideal,
            input,
            &mut work,
            &mut [0.0],
            &mut [0.0],
        )
        .expect("energy flash");
        close(result.t, t, 1e-9);
    }
}

/// `docs/methods/envelope.md#phase_envelope_with_options`: each sample solves
/// `ln(y_i / z_i) + ln phi_i(V) - ln phi_i(L) = 0` with `sum y_i = 1`.
#[test]
fn phase_envelope_points_satisfy_equations() {
    use ricemath_cubic_eos::envelope::{EnvelopePoint, phase_envelope};
    let comps = [
        Component {
            tc: 190.6,
            pc: 4.6e6,
            omega: 0.011,
        },
        Component {
            tc: 369.8,
            pc: 4.25e6,
            omega: 0.152,
        },
    ];
    let mix = Mixture::new(Family::Pr, &comps, &[]).expect("mix");
    let z = [0.5, 0.5];
    let mut work = vec![0.0; 4096];
    let mut pts = [EnvelopePoint {
        t: 0.0,
        p: 0.0,
        z_liquid: 0.0,
        z_vapor: 0.0,
    }; 4];
    let mut inc = [0.0; 8];
    let s = phase_envelope(&mix, &z, 250.0, &mut work, &mut pts, &mut inc).expect("envelope");
    assert!(s.written >= 2);
    for k in 0..s.written {
        let y = &inc[2 * k..2 * k + 2];
        let pt = pts[k];
        close(y[0] + y[1], 1.0, 1e-8);
        let (pl, pv) = (
            ln_phi_of(&mix, &z, pt.t, pt.p, pt.z_liquid),
            ln_phi_of(&mix, y, pt.t, pt.p, pt.z_vapor),
        );
        for i in 0..2 {
            let r = (y[i] / z[i]).ln() + pv[i] - pl[i];
            assert!(r.abs() < 1e-7, "{r}");
        }
    }
}
