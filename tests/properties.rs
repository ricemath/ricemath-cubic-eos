//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_cubic_eos::alpha::{AlphaForm, alpha_derivs};
use ricemath_cubic_eos::mixing_ge::{KijModel, MixtureGe, vdw_asym_params};
use ricemath_cubic_eos::wilson::wilson_bubble_pressure;
use ricemath_cubic_eos::*;

const CASES: u32 = 2000;
const PR: Family = Family::Pr;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Absolute tolerance relative to a scale, for values that can be near zero.
fn close_to_scale(what: &str, got: f64, want: f64, scale: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * scale,
        "{what}: {got:e}, not {want:e}"
    );
}

fn binary(w1: f64, w2: f64) -> [Component<f64>; 2] {
    [
        Component {
            tc: 190.0,
            pc: 4.6e6,
            omega: w1,
        },
        Component {
            tc: 305.0,
            pc: 4.9e6,
            omega: w2,
        },
    ]
}

#[test]
fn alpha_is_one_at_the_critical_temperature_and_falls_with_temperature() {
    law(1, [(0.0, 1.0), (0.5, 0.99)], |[w, tr]| {
        for family in [Family::Srk, PR, Family::Pr78] {
            close(
                "alpha at Tr = 1",
                alpha(family, w, 1.0).unwrap(),
                1.0,
                1e-12,
            );
            let low = alpha(family, w, tr).unwrap();
            let high = alpha(family, w, tr + 0.01).unwrap();
            assert!(low > high, "alpha does not fall at {w} {tr}");
        }
    });
}

#[test]
fn pure_a_scales_with_the_square_of_the_critical_temperature_over_pressure() {
    law(
        2,
        [(100.0, 400.0), (1.0e6, 8.0e6), (-0.2, 0.9), (1.1, 2.0)],
        |[tc, pc, w, k]| {
            let one = Component { tc, pc, omega: w };
            let two = Component {
                tc: tc * k,
                pc: pc * k,
                omega: w,
            };
            let a1 = pure_a(PR, &one, 0.8 * tc).unwrap();
            let a2 = pure_a(PR, &two, 0.8 * tc * k).unwrap();
            close("a at equal reduced state", a2, a1 * k, 1e-12);
        },
    );
}

#[test]
fn alpha_form_rk_matches_the_closed_form() {
    law(3, [(0.5, 3.0)], |[tr]| {
        let derivs = alpha_derivs(AlphaForm::Rk1949, 100.0, 100.0 * tr).unwrap();
        close("alpha of Rk1949", derivs.value, tr.powf(-0.5), 1e-12);
    });
}

#[test]
fn a_root_of_the_cubic_gives_back_the_pressure() {
    law(
        4,
        [(250.0, 400.0), (1.0e5, 5.0e6), (0.0, 0.3)],
        |[t, p, w]| {
            let comps = [Component {
                tc: 190.0,
                pc: 4.6e6,
                omega: w,
            }];
            let mix = Mixture::new(PR, &comps, &[]).unwrap();
            let r = mixture_params(&mix, &[1.0], t, &mut [0.0; 8])
                .unwrap()
                .reduced(t, p);
            let z = z_phase(PR, r.a, r.b, Phase::Vapor).unwrap();
            let v = z * GAS_CONSTANT * t / p;
            let mut work = [0.0; 8];
            let back = pressure(&mix, &[1.0], t, v, &mut work).unwrap();
            close("pressure", back, p, 1e-9);
        },
    );
}

#[test]
fn the_liquid_root_is_not_above_the_vapor_root() {
    law(5, [(100.0, 180.0), (1.0e5, 3.0e6)], |[t, p]| {
        let comps = [Component {
            tc: 190.0,
            pc: 4.6e6,
            omega: 0.01,
        }];
        let mix = Mixture::new(PR, &comps, &[]).unwrap();
        let r = mixture_params(&mix, &[1.0], t, &mut [0.0; 8])
            .unwrap()
            .reduced(t, p);
        let roots = z_roots(PR, r.a, r.b).unwrap();
        let liquid = z_phase(PR, r.a, r.b, Phase::Liquid).unwrap();
        let vapor = z_phase(PR, r.a, r.b, Phase::Vapor).unwrap();
        assert!(liquid <= vapor, "roots {roots:?} {liquid} {vapor}");
    });
}

#[test]
fn the_mixture_does_not_depend_on_the_order_of_the_components() {
    law(
        6,
        [(0.4, 0.99), (150.0, 300.0), (-0.1, 0.5), (0.0, 0.9)],
        |[x, t, w, k]| {
            let a = binary(0.01, w);
            let b = [a[1], a[0]];
            let (kij, same) = (
                [0.0, 0.05 * k, 0.05 * k, 0.0],
                [0.0, 0.05 * k, 0.05 * k, 0.0],
            );
            let one = Mixture::new(PR, &a, &kij).unwrap();
            let two = Mixture::new(PR, &b, &same).unwrap();
            let (mut w1, mut w2) = ([0.0; 16], [0.0; 16]);
            let p1 = mixture_params(&one, &[x, 1.0 - x], t, &mut w1).unwrap();
            let p2 = mixture_params(&two, &[1.0 - x, x], t, &mut w2).unwrap();
            close("a", p1.a, p2.a, 1e-12);
            close("b", p1.b, p2.b, 1e-12);
        },
    );
}

#[test]
fn the_gibbs_energy_is_enthalpy_minus_temperature_times_entropy() {
    law(
        7,
        [(0.1, 0.9), (320.0, 450.0), (1.0e5, 2.0e6)],
        |[x, t, p]| {
            let comps = binary(0.01, 0.1);
            let mix = Mixture::new(PR, &comps, &[0.0, 0.02, 0.02, 0.0]).unwrap();
            let xs = [x, 1.0 - x];
            let red = mixture_params(&mix, &xs, t, &mut [0.0; 16])
                .unwrap()
                .reduced(t, p);
            let z = z_phase(PR, red.a, red.b, Phase::Vapor).unwrap();
            let mut w = [0.0; 16];
            let h = residual_enthalpy(&mix, &xs, t, p, z, &mut w).unwrap();
            let s = residual_entropy(&mix, &xs, t, p, z, &mut w).unwrap();
            let g = residual_gibbs(&mix, &xs, t, p, z, &mut w).unwrap();
            close_to_scale("g", g, h - t * s, h.abs() + (t * s).abs(), 1e-9);
        },
    );
}

#[test]
fn the_mole_fraction_sum_of_ln_phi_is_the_residual_gibbs_energy_over_rt() {
    law(
        8,
        [(0.1, 0.9), (320.0, 450.0), (1.0e5, 2.0e6)],
        |[x, t, p]| {
            let comps = binary(0.01, 0.1);
            let mix = Mixture::new(PR, &comps, &[0.0, 0.02, 0.02, 0.0]).unwrap();
            let xs = [x, 1.0 - x];
            let red = mixture_params(&mix, &xs, t, &mut [0.0; 16])
                .unwrap()
                .reduced(t, p);
            let z = z_phase(PR, red.a, red.b, Phase::Vapor).unwrap();
            let (mut w, mut out) = ([0.0; 16], [0.0; 2]);
            ln_phi(&mix, &xs, t, p, z, &mut w, &mut out).unwrap();
            let g = residual_gibbs(&mix, &xs, t, p, z, &mut w).unwrap();
            let sum = x * out[0] + (1.0 - x) * out[1];
            close_to_scale(
                "sum x ln phi",
                sum,
                g / (GAS_CONSTANT * t),
                sum.abs() + 1.0,
                1e-9,
            );
        },
    );
}

#[test]
fn the_rachford_rice_root_gives_phases_that_sum_to_one() {
    law(9, [(0.2, 0.8), (1.5, 6.0), (0.05, 0.7)], |[z, k1, k2]| {
        let (zs, ks) = ([z, 1.0 - z], [k1, k2]);
        let v = rachford_rice(&zs, &ks).unwrap();
        let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
        phase_compositions(&zs, &ks, v, &mut x, &mut y).unwrap();
        close("sum x", x[0] + x[1], 1.0, 1e-9);
        close("sum y", y[0] + y[1], 1.0, 1e-9);
        close("y/x of the first component", y[0] / x[0], k1, 1e-9);
    });
}

#[test]
fn the_volume_shift_is_linear_in_its_arguments() {
    law(
        10,
        [
            (0.0, 1.0),
            (1.0e-6, 5.0e-6),
            (1.0e-6, 5.0e-6),
            (1.0e-3, 1.0e-2),
            (1.0, 10.0),
        ],
        |[x, c1, c2, v, k]| {
            let xs = [x, 1.0 - x];
            let base = translated_volume(&xs, &[c1, c2], v).unwrap();
            let scaled = translated_volume(&xs, &[k * c1, k * c2], k * v).unwrap();
            close("scale law", scaled, k * base, 1e-12);
        },
    );
}

#[test]
fn the_wilson_ln_k_is_the_logarithm_of_the_wilson_k() {
    law(
        11,
        [(150.0, 400.0), (1.0e5, 5.0e6), (0.0, 0.5)],
        |[t, p, w]| {
            let comp = Component {
                tc: 305.0,
                pc: 4.9e6,
                omega: w,
            };
            let k = wilson_k(&comp, t, p).unwrap();
            let ln = wilson_ln_k(&comp, t, p).unwrap();
            close_to_scale("ln k", ln, k.ln(), ln.abs() + 1.0, 1e-12);
        },
    );
}

#[test]
fn the_wilson_bubble_pressure_rises_with_temperature() {
    law(12, [(0.1, 0.9), (200.0, 300.0)], |[x, t]| {
        let comps = binary(0.01, 0.1);
        let low = wilson_bubble_pressure(&comps, &[x, 1.0 - x], t).unwrap();
        let high = wilson_bubble_pressure(&comps, &[x, 1.0 - x], t + 1.0).unwrap();
        assert!(high > low, "bubble pressure falls at {x} {t}");
    });
}

#[test]
fn a_two_phase_flash_gives_compositions_that_sum_to_one() {
    law(13, [(0.3, 0.7), (200.0, 260.0)], |[z, t]| {
        let comps = binary(0.01, 0.1);
        let mix = Mixture::new(PR, &comps, &[0.0, 0.02, 0.02, 0.0]).unwrap();
        let (mut w, mut x, mut y) = ([0.0; 128], [0.0; 2], [0.0; 2]);
        let f = pt_flash(&mix, &[z, 1.0 - z], t, 2.0e6, &mut w, &mut x, &mut y).unwrap();
        if f.phase == FlashPhase::TwoPhase {
            close("sum x", x[0] + x[1], 1.0, 1e-9);
            close("sum y", y[0] + y[1], 1.0, 1e-9);
            close("material balance", f.v * y[0] + (1.0 - f.v) * x[0], z, 1e-8);
        }
    });
}

#[test]
fn the_excess_gibbs_form_with_the_plain_kij_matches_the_plain_mixture() {
    law(14, [(0.1, 0.9), (150.0, 300.0)], |[x, t]| {
        let comps = binary(0.01, 0.1);
        let a = [0.0, 0.03, 0.03, 0.0];
        let plain = Mixture::new(PR, &comps, &a).unwrap();
        let ge = MixtureGe::new(PR, &comps, KijModel::new(2, &a, &[], &[]).unwrap()).unwrap();
        let xs = [x, 1.0 - x];
        let p = mixture_params(&plain, &xs, t, &mut [0.0; 16]).unwrap();
        let q = vdw_asym_params(&ge, &xs, t, &mut [0.0; 16]).unwrap();
        close("a", q.a, p.a, 1e-12);
        close("b", q.b, p.b, 1e-12);
    });
}
