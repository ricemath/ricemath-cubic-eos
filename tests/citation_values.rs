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
    close(omega_b::<f64>(Family::Pr), 0.0777961, 1e-6);
    close(omega_a::<f64>(Family::Pr), 0.4572355, 1e-7);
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
            close(1.0 / (z - b) - a / ((z + d1 * b) * (z + d2 * b)), 1.0, 1e-10);
        }
    }
}

fn pure() -> [Component<f64>; 1] {
    [Component { tc: 190.6, pc: 4.6e6, omega: 0.011 }]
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
        Component { tc: 190.6, pc: 4.6e6, omega: 0.011 },
        Component { tc: 305.3, pc: 4.87e6, omega: 0.099 },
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
    close(ln_phi_shift(2.0e-6, 300.0, 1.0e6).expect("s"), -(2.0e-6 * 1.0e6) / (R * 300.0), 1e-14);
    let vt = translated_volume(&[0.25, 0.75], &[1.0e-6, 3.0e-6], 1.0e-4).expect("vt");
    close(vt, 1.0e-4 - (0.25 * 1.0e-6 + 0.75 * 3.0e-6), 1e-13);
}
