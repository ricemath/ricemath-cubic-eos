//! Route P thermodynamic identities, using caller inputs rather than reference outputs.
use core::time::Duration;
use std::time::Instant;

use ricemath_cubic_eos::fugacity::tangent_plane_distance;
use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
use ricemath_cubic_eos::wilson::wilson_bubble_pressure;
use ricemath_cubic_eos::{
    Component, Family, FlashPhase, Float, GAS_CONSTANT, Mixture, Phase, ln_phi, mixture_params,
    pt_flash, residual_enthalpy, residual_entropy, residual_gibbs, wilson_k, z_phase, z_roots,
};

fn components<T: Float>() -> [Component<T>; 4] {
    // Recalled test inputs near light/heavy hydrocarbons, not a property table.
    [
        (190.6, 4.6e6, 0.011),
        (425.1, 3.8e6, 0.201),
        (369.9, 4.25e6, 0.152),
        (723.0, 1.4e6, 0.717),
    ]
    .map(|(tc, pc, omega)| Component {
        tc: T::from_f64(tc),
        pc: T::from_f64(pc),
        omega: T::from_f64(omega),
    })
}

fn close(label: &str, actual: f64, expected: f64, bound: f64) {
    assert!(
        (actual - expected).abs() <= bound,
        "{label}: actual={actual:e}, expected={expected:e}, error={:e}, bound={bound:e}",
        (actual - expected).abs()
    );
}

fn grid<T: Float>(mut check: impl FnMut(&Mixture<'_, T>, &[T], T, T)) {
    let comps = components::<T>();
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for n in 1..=4 {
            for interaction in [0.0, 0.1] {
                let mut kij = [T::ZERO; 16];
                for i in 0..n {
                    for j in 0..n {
                        if i != j {
                            kij[i * n + j] = T::from_f64(interaction);
                        }
                    }
                }
                let mix = Mixture::new(family, &comps[..n], &kij[..n * n]).unwrap();
                // Nonuniform positive fractions, exactly normalized in both types.
                let weights = [1.0, 1.0, 2.0, 4.0].map(T::from_f64);
                let total = weights[..n].iter().fold(T::ZERO, |s, &v| s + v);
                let x = weights.map(|v| v / total);
                for t in [180.0, 300.0, 450.0] {
                    for p in [1e3, 1e5, 1e6, 5e6] {
                        check(&mix, &x[..n], T::from_f64(t), T::from_f64(p));
                    }
                }
            }
        }
    }
}

fn phase_phi<T: Float>(mix: &Mixture<'_, T>, x: &[T], t: T, p: T, phase: Phase) -> (T, [T; 4]) {
    let mut work = [T::ZERO; 12];
    let r = mixture_params(mix, x, t, &mut work).unwrap().reduced(t, p);
    let z = z_phase(mix.family(), r.a, r.b, phase).unwrap();
    let mut phi = [T::ZERO; 4];
    ln_phi(mix, x, t, p, z, &mut work, &mut phi).unwrap();
    (z, phi)
}

fn algebra<T: Float>() {
    let start = Instant::now();
    let eps = T::EPSILON.to_f64();
    let mut three_roots = 0;
    grid::<T>(|mix, x, t, p| {
        let mut work = [T::ZERO; 20];
        let r = mixture_params(mix, x, t, &mut work).unwrap().reduced(t, p);
        let roots = z_roots(mix.family(), r.a, r.b).unwrap();
        three_roots += usize::from(roots.count == 3);
        // Independently expand (Z-B)(Z+d1 B)(Z+d2 B) -
        // (Z+d1 B)(Z+d2 B) + A(Z-B) in f64 for the backward error.
        let (d1, d2) = mix.family().deltas::<f64>();
        let (a, b) = (r.a.to_f64(), r.b.to_f64());
        let (u, w) = (d1 + d2, d1 * d2);
        let (c2, c1, c0) = (
            (u - 1.0) * b - 1.0,
            a + w * b * b - u * b * (b + 1.0),
            -a * b - w * b * b * (b + 1.0),
        );
        for root in roots.z.iter().take(roots.count) {
            let z = root.to_f64();
            let scale = z.abs().powi(3) + (c2 * z * z).abs() + (c1 * z).abs() + c0.abs();
            close(
                "(g) cubic",
                ((z + c2) * z + c1) * z + c0,
                0.0,
                64.0 * eps * scale,
            );
        }
        for phase in [Phase::Liquid, Phase::Vapor, Phase::Stable] {
            let (z, phi) = phase_phi(mix, x, t, p, phase);
            let g = residual_gibbs(mix, x, t, p, z, &mut work).unwrap().to_f64();
            let h = residual_enthalpy(mix, x, t, p, z, &mut work)
                .unwrap()
                .to_f64();
            let ts = t.to_f64()
                * residual_entropy(mix, x, t, p, z, &mut work)
                    .unwrap()
                    .to_f64();
            let sum: f64 = x
                .iter()
                .zip(phi)
                .map(|(&xi, lp)| xi.to_f64() * lp.to_f64())
                .sum();
            let rt = GAS_CONSTANT * t.to_f64();
            // Absolute dimensionless scale near zero; h and Ts set the cancellation scale.
            close(
                "(a) Gibbs/fugacity",
                g / rt,
                sum,
                512.0 * eps * (1.0 + sum.abs()),
            );
            close(
                "(b) g=h-Ts",
                g,
                h - ts,
                32.0 * eps * (rt + h.abs() + ts.abs()),
            );
        }
        let tpd = tangent_plane_distance(mix, x, x, t, p, &mut work).unwrap();
        close("(f) feed TPD", tpd.to_f64(), 0.0, 16.0 * eps);
    });
    assert!(three_roots > 0, "grid must include multiple-root states");
    assert!(start.elapsed() < Duration::from_secs(5));
}

fn differentials<T: Float>() {
    let start = Instant::now();
    // Central differences: relative pressure step 1e-4 / 1e-2 and composition
    // transfer 1e-5 / 2e-3 (f64 / f32). Bounds include truncation and rounding.
    let double = T::MANTISSA_DIGITS == 53;
    let hp = T::from_f64(if double { 1e-4 } else { 1e-2 });
    let hx = T::from_f64(if double { 1e-5 } else { 2e-3 });
    grid::<T>(|mix, x, t, p| {
        for phase in [Phase::Liquid, Phase::Vapor] {
            let (z, _) = phase_phi(mix, x, t, p, phase);
            let dp = p * hp;
            let (_, plus) = phase_phi(mix, x, t, p + dp, phase);
            let (_, minus) = phase_phi(mix, x, t, p - dp, phase);
            // Multiply (c) by p so the bound is dimensionless, meaningful at low P.
            let derivative: f64 = x
                .iter()
                .zip(plus.iter().zip(minus))
                .map(|(&xi, (&a, b))| xi.to_f64() * (a - b).to_f64() / (2.0 * hp.to_f64()))
                .sum();
            close(
                "(c) pressure derivative",
                derivative,
                z.to_f64() - 1.0,
                if double { 2e-7 } else { 1e-2 },
            );
            if x.len() > 1 {
                // Every independent composition direction, conserving sum x.
                for j in 1..x.len() {
                    let mut xp = [T::ZERO; 4];
                    xp[..x.len()].copy_from_slice(x);
                    let mut xm = xp;
                    xp[0] = xp[0] + hx;
                    xp[j] = xp[j] - hx;
                    xm[0] = xm[0] - hx;
                    xm[j] = xm[j] + hx;
                    let (_, plus) = phase_phi(mix, &xp[..x.len()], t, p, phase);
                    let (_, minus) = phase_phi(mix, &xm[..x.len()], t, p, phase);
                    let gd: f64 = x
                        .iter()
                        .zip(plus.iter().zip(minus))
                        .map(|(&xi, (&a, b))| xi.to_f64() * (a - b).to_f64() / (2.0 * hx.to_f64()))
                        .sum();
                    let scale: f64 = x
                        .iter()
                        .zip(plus.iter().zip(minus))
                        .map(|(&xi, (&a, b))| {
                            (xi.to_f64() * (a - b).to_f64() / (2.0 * hx.to_f64())).abs()
                        })
                        .sum();
                    // f32 endpoint rounding is amplified by 1/h. Scale it with the
                    // weighted log-coefficients; include O(h^2) truncation separately.
                    let phi_scale: f64 = x
                        .iter()
                        .zip(plus.iter().zip(minus))
                        .map(|(&xi, (&a, b))| xi.to_f64() * a.to_f64().abs().max(b.to_f64().abs()))
                        .sum();
                    let step = hx.to_f64();
                    let bound = if double {
                        2e-6
                    } else {
                        32.0 * T::EPSILON.to_f64() / step * (1.0 + phi_scale)
                            + 64.0 * step * step * scale.max(1.0)
                    };
                    assert!(
                        gd.abs() <= bound,
                        "GD: {:?}, x={x:?}, t={t}, p={p}, phase={phase:?}, j={j}, error={gd:e}, bound={bound:e}, scale={scale:e}",
                        mix.family()
                    );
                }
            }
        }
    });
    assert!(start.elapsed() < Duration::from_secs(5));
}

fn thermal_wilson<T: Float>() {
    let start = Instant::now();
    let double = T::MANTISSA_DIGITS == 53;
    grid::<T>(|mix, x, t, _| {
        let mut work = [T::ZERO; 12];
        let dt = t * T::from_f64(if double { 1e-4 } else { 1e-2 });
        let plus = mixture_params(mix, x, t + dt, &mut work).unwrap().da_dt;
        let minus = mixture_params(mix, x, t - dt, &mut work).unwrap().da_dt;
        let numerical = (plus - minus) / (T::TWO * dt);
        let exact = mixture_d2a_dt2(mix, x, t, &mut work).unwrap();
        // Relative central-difference bounds, including exact zero for van der Waals.
        close(
            "(h) d2a/dT2",
            numerical.to_f64(),
            exact.to_f64(),
            if double { 3e-8 } else { 3e-4 } * exact.to_f64().abs(),
        );
        let bubble = wilson_bubble_pressure(mix.components(), x, t).unwrap();
        let sum: T = mix
            .components()
            .iter()
            .zip(x)
            .fold(T::ZERO, |sum, (c, &xi)| {
                sum + xi * wilson_k(c, t, bubble).unwrap()
            });
        close(
            "(i) Wilson bubble",
            sum.to_f64(),
            1.0,
            32.0 * T::EPSILON.to_f64(),
        );
    });
    assert!(start.elapsed() < Duration::from_secs(5));
}

fn flash<T: Float>() {
    let start = Instant::now();
    let comps = components::<T>();
    let eps = T::EPSILON.to_f64();
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        for n in 2..=4 {
            for interaction in [0.0, 0.1] {
                let mut kij = [T::ZERO; 16];
                for i in 0..n {
                    for j in 0..n {
                        if i != j {
                            kij[i * n + j] = T::from_f64(interaction);
                        }
                    }
                }
                let mix = Mixture::new(family, &comps[..n], &kij[..n * n]).unwrap();
                let feed = match n {
                    2 => [0.5, 0.5, 0.0, 0.0],
                    3 => [0.5, 0.25, 0.25, 0.0],
                    _ => [0.5, 0.125, 0.125, 0.25],
                }
                .map(T::from_f64);
                let mut two_phase = 0;
                for temp in [180.0, 250.0, 350.0] {
                    let (t, p) = (T::from_f64(temp), T::from_f64(1e6));
                    let mut work = [T::ZERO; 24];
                    let (mut x, mut y) = ([T::ZERO; 4], [T::ZERO; 4]);
                    let f = pt_flash(&mix, &feed[..n], t, p, &mut work, &mut x, &mut y).unwrap();
                    if f.phase != FlashPhase::TwoPhase {
                        continue;
                    }
                    two_phase += 1;
                    assert!(f.v > T::ZERO && f.v < T::ONE);
                    let (mut lpl, mut lpv) = ([T::ZERO; 4], [T::ZERO; 4]);
                    ln_phi(&mix, &x[..n], t, p, f.z_liquid, &mut work, &mut lpl).unwrap();
                    ln_phi(&mix, &y[..n], t, p, f.z_vapor, &mut work, &mut lpv).unwrap();
                    for i in 0..n {
                        let fl = x[i] * lpl[i].exp();
                        let fv = y[i] * lpv[i].exp();
                        close(
                            "(e) fugacity equilibrium",
                            fl.to_f64(),
                            fv.to_f64(),
                            8192.0 * eps * fl.to_f64().abs().max(fv.to_f64().abs()),
                        );
                        let balance = (T::ONE - f.v) * x[i] + f.v * y[i];
                        close(
                            "(e) material balance",
                            balance.to_f64(),
                            feed[i].to_f64(),
                            64.0 * eps * feed[i].to_f64(),
                        );
                    }
                    for phase in [&x[..n], &y[..n]] {
                        let sum: f64 = phase.iter().map(|v| v.to_f64()).sum();
                        close("(e) phase normalization", sum, 1.0, 64.0 * eps);
                    }
                }
                assert!(
                    two_phase > 0,
                    "two-phase coverage: {family:?}, n={n}, kij={interaction}"
                );
            }
        }
    }
    assert!(start.elapsed() < Duration::from_secs(5));
}

/// Given the fixed grid, when residuals, fugacities, roots and TPD are evaluated,
/// then identities (a), (b), (f), (g) meet their stated epsilon bounds.
#[test]
fn algebra_f64() {
    algebra::<f64>();
}
#[test]
fn algebra_f32() {
    algebra::<f32>();
}
/// Given fixed phase branches, when pressure and composition are perturbed,
/// then central differences satisfy (c) and (d) within the stated bounds.
#[test]
fn differentials_f64() {
    differentials::<f64>();
}
#[test]
fn differentials_f32() {
    differentials::<f32>();
}
/// Given the grid, when da/dT is differenced and Wilson bubble pressure is used,
/// then (h) and (i) satisfy the stated bounds.
#[test]
fn thermal_wilson_f64() {
    thermal_wilson::<f64>();
}
#[test]
fn thermal_wilson_f32() {
    thermal_wilson::<f32>();
}
/// Given each mixture family and interaction, when a flash returns two phases,
/// then (e) holds and at least one two-phase state is checked per mixture.
#[test]
fn flash_f64() {
    flash::<f64>();
}
#[test]
fn flash_f32() {
    flash::<f32>();
}
