//! Capture helper.
#![allow(dead_code)]

thread_local! {
    static PRINTED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

macro_rules! println {
    ($($arg:tt)*) => {
        PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            printed.push_str(&format!($($arg)*));
            printed.push('\n');
        })
    };
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn printed_text() -> String {
    PRINTED.with(|printed| printed.borrow().clone())
}

fn clear_printed() {
    PRINTED.with(|printed| printed.borrow_mut().clear());
}


fn capture(name: &str) {
    let _ = std::fs::write(format!("/tmp/gen-rust-readme/out/{name}.txt"), printed_text());
}

macro_rules! readme_example {
    ($heading:literal, $test:ident, { $($body:tt)* }) => {
        #[test]
        fn $test() -> Result<(), ricemath_cubic_eos::Error> {
            clear_printed();
            { $($body)* }
            capture(stringify!($test));
            Ok(())
        }
    };
}

macro_rules! readme_program {
    ($heading:literal, $test:ident, { $($body:tt)* }) => {
        #[test]
        fn $test() -> Result<(), ricemath_cubic_eos::Error> {
            mod program {
                use super::PRINTED;
                $($body)*
                pub(crate) fn run() -> Result<(), ricemath_cubic_eos::Error> {
                    main()
                }
            }
            clear_printed();
            program::run()?;
            capture(stringify!($test));
            Ok(())
        }
    };
}


readme_program!("### A program that gets a result", readme_example_quick_start_result, {
use ricemath_cubic_eos as eos;

fn main() -> Result<(), eos::Error> {
    let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    println!("Z = {z}");
    Ok(())
}
});

readme_program!("### A program that shows an error", readme_example_quick_start_error, {
use ricemath_cubic_eos as eos;

fn main() -> Result<(), eos::Error> {
    let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
    match eos::pure_a(eos::Family::Pr, &comp, -5.0) {
        Ok(a) => println!("a = {a}"),
        Err(e) => println!("error: {e}"),
    }
    Ok(())
}
});

readme_example!("### `deltas`", readme_example_deltas, {
use ricemath_cubic_eos as eos;
let (d1, d2) = eos::Family::Pr.deltas::<f64>();
println!("d1 = {d1}, d2 = {d2}");
});

readme_example!("### `omega_a`", readme_example_omega_a, {
use ricemath_cubic_eos as eos;
let oa: f64 = eos::omega_a(eos::Family::Pr);
println!("omega_a = {oa}");
});

readme_example!("### `omega_b`", readme_example_omega_b, {
use ricemath_cubic_eos as eos;
let ob: f64 = eos::omega_b(eos::Family::Pr);
println!("omega_b = {ob}");
});

readme_example!("### `m_factor`", readme_example_m_factor, {
use ricemath_cubic_eos as eos;
let m = eos::m_factor(eos::Family::Pr, 0.011_42_f64)?;
println!("m = {m}");
});

readme_example!("### `alpha`", readme_example_alpha, {
use ricemath_cubic_eos as eos;
let a = eos::alpha(eos::Family::Pr, 0.011_42_f64, 0.8)?;
println!("alpha = {a}");
});

readme_example!("### `pure_a`", readme_example_pure_a, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let a = eos::pure_a(eos::Family::Pr, &comp, 300.0)?;
println!("a = {a} Pa m^6/mol^2");
});

readme_example!("### `pure_da_dt`", readme_example_pure_da_dt, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let d = eos::pure_da_dt(eos::Family::Pr, &comp, 300.0)?;
println!("da/dT = {d} Pa m^6/(mol^2 K)");
});

readme_example!("### `pure_b`", readme_example_pure_b, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let b = eos::pure_b(eos::Family::Pr, &comp)?;
println!("b = {b} m^3/mol");
});

readme_example!("### `new`", readme_example_new, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let kij = [0.0, 0.02, 0.02, 0.0];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &kij)?;
println!("{} components", mix.count());
});

readme_example!("### `family`", readme_example_family, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
println!("family = {:?}", mix.family());
});

readme_example!("### `components`", readme_example_components, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let c = mix.components();
println!("tc of component 1 = {} K", c[1].tc);
});

readme_example!("### `count`", readme_example_count, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
println!("count = {}", mix.count());
});

readme_example!("### `kij`", readme_example_kij, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let kij = [0.0, 0.02, 0.02, 0.0];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &kij)?;
println!("kij(0, 1) = {}", mix.kij(0, 1));
});

readme_example!("### `mixture_params`", readme_example_mixture_params, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::MIX_WORK];
let p = eos::mixture_params(&mix, &[0.4, 0.6], 300.0, &mut work)?;
println!("{p:?}");
});

readme_example!("### `mixture_d2a_dt2`", readme_example_mixture_d2a_dt2, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::MIX_WORK];
let d2 = eos::mixing::mixture_d2a_dt2(&mix, &[0.4, 0.6], 300.0, &mut work)?;
println!("d2a/dT2 = {d2} Pa m^6/(mol^2 K^2)");
});

readme_example!("### `reduced`", readme_example_reduced, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
println!("A = {}, B = {}", r.a, r.b);
});

readme_example!("### `log_term`", readme_example_log_term, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
println!("L = {}", r.log_term(eos::Family::Pr, z));
});

readme_example!("### `ln_z_minus_b`", readme_example_ln_z_minus_b, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
println!("ln(Z - B) = {}", r.ln_z_minus_b(z));
});

readme_example!("### `z_roots`", readme_example_z_roots, {
use ricemath_cubic_eos as eos;
let roots = eos::z_roots(eos::Family::Pr, 0.3_f64, 0.03)?;
println!("{} roots: {:?}", roots.count, &roots.z[..roots.count]);
});

readme_example!("### `z_phase`", readme_example_z_phase, {
use ricemath_cubic_eos as eos;
let z = eos::z_phase(eos::Family::Pr, 0.3_f64, 0.03, eos::Phase::Vapor)?;
println!("Z = {z}");
});

readme_example!("### `pressure`", readme_example_pressure, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let p = eos::pressure(&mix, &[1.0], 300.0, 4.0e-4, &mut work)?;
println!("P = {p} Pa");
});

readme_example!("### `translated_volume`", readme_example_translated_volume, {
use ricemath_cubic_eos as eos;
let v = eos::translated_volume(&[0.4_f64, 0.6], &[1.0e-6, 2.0e-6], 1.0e-4)?;
println!("v = {v} m^3/mol");
});

readme_example!("### `ln_phi_shift`", readme_example_ln_phi_shift, {
use ricemath_cubic_eos as eos;
let d = eos::ln_phi_shift(1.0e-6_f64, 300.0, 5e6)?;
println!("shift = {d}");
});

readme_example!("### `ln_phi`", readme_example_ln_phi, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let mut out = [0.0];
eos::ln_phi(&mix, &[1.0], 300.0, 5e6, z, &mut work, &mut out)?;
println!("ln(phi) = {}", out[0]);
});

readme_example!("### `residual_enthalpy`", readme_example_residual_enthalpy, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let h = eos::residual_enthalpy(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
println!("h_res = {h} J/mol");
});

readme_example!("### `residual_entropy`", readme_example_residual_entropy, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let s = eos::residual_entropy(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
println!("s_res = {s} J/(mol K)");
});

readme_example!("### `residual_gibbs`", readme_example_residual_gibbs, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let g = eos::residual_gibbs(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
println!("g_res = {g} J/mol");
});

readme_example!("### `rachford_rice`", readme_example_rachford_rice, {
use ricemath_cubic_eos as eos;
let v = eos::rachford_rice(&[0.5_f64, 0.5], &[2.0, 0.5])?;
println!("V = {v}");
});

readme_example!("### `phase_compositions`", readme_example_phase_compositions, {
use ricemath_cubic_eos as eos;
let (z, k) = ([0.5_f64, 0.5], [2.0, 0.5]);
let v = eos::rachford_rice(&z, &k)?;
let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
eos::phase_compositions(&z, &k, v, &mut x, &mut y)?;
println!("x = {x:?}");
println!("y = {y:?}");
});

readme_example!("### `wilson_k`", readme_example_wilson_k, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let k = eos::wilson_k(&comp, 150.0, 1e5)?;
println!("K = {k}");
});

readme_example!("### `wilson_ln_k`", readme_example_wilson_ln_k, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let k = eos::wilson_ln_k(&comp, 150.0, 1e5)?;
println!("ln K = {k}");
});

readme_example!("### `wilson_pressure`", readme_example_wilson_pressure, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let p = eos::wilson_pressure(&comp, 150.0)?;
println!("P = {p} Pa");
});

readme_example!("### `wilson_bubble_pressure`", readme_example_wilson_bubble_pressure, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let p = eos::wilson::wilson_bubble_pressure(&comps, &[0.4, 0.6], 300.0)?;
println!("P = {p} Pa");
});

readme_example!("### `wilson_bubble_temperature`", readme_example_wilson_bubble_temperature, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let t = eos::wilson::wilson_bubble_temperature(&comps, &[0.4, 0.6], 2e6)?;
println!("T = {t} K");
});

readme_example!("### `wilson_dew_pressure`", readme_example_wilson_dew_pressure, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let p = eos::wilson::wilson_dew_pressure(&comps, &[0.4, 0.6], 300.0)?;
println!("P = {p} Pa");
});

readme_example!("### `wilson_dew_temperature`", readme_example_wilson_dew_temperature, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let t = eos::wilson::wilson_dew_temperature(&comps, &[0.4, 0.6], 2e6)?;
println!("T = {t} K");
});

readme_example!("### `wilson_vapor_fraction`", readme_example_wilson_vapor_fraction, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mut k = [0.0; 2];
let v = eos::wilson::wilson_vapor_fraction(&comps, &[0.5, 0.5], 300.0, 2e6, &mut k)?;
println!("V = {v}");
println!("K = {k:?}");
});

readme_example!("### `wilson_flash`", readme_example_wilson_flash, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let (mut k, mut x, mut y) = ([0.0; 2], [0.0; 2], [0.0; 2]);
let v = eos::wilson::wilson_flash(&comps, &[0.5, 0.5], 300.0, 2e6, &mut k, &mut x, &mut y)?;
println!("V = {v}");
println!("x = {x:?}");
println!("y = {y:?}");
});

readme_example!("### `pt_flash`", readme_example_pt_flash, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
let f = eos::pt_flash(&mix, &[0.5, 0.5], 300.0, 2e6, &mut work, &mut x, &mut y)?;
println!("{:?}, V = {}, iterations = {}", f.phase, f.v, f.iterations);
println!("x = {x:?}");
println!("y = {y:?}");
});

readme_example!("### `tangent_plane_distance`", readme_example_tangent_plane_distance, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let d = eos::fugacity::tangent_plane_distance(&mix, &[0.5, 0.5], &[0.9, 0.1], 300.0, 2e6, &mut work)?;
println!("distance = {d}");
});

readme_example!("### `stability_test`", readme_example_stability_test, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let mut w = [0.0; 2];
let d = eos::fugacity::stability_test(&mix, &[0.5, 0.5], 300.0, 2e6, &mut work, &mut w)?;
println!("distance = {d}");
println!("trial = {w:?}");
});

readme_example!("### `saturation_pressure`", readme_example_saturation_pressure, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let p = eos::fugacity::saturation_pressure(eos::Family::Pr, &comp, 150.0)?;
println!("P = {p} Pa");
});

readme_example!("### `saturation_z`", readme_example_saturation_z, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let z = eos::fugacity::saturation_z(eos::Family::Pr, &comp, 150.0)?;
println!("Z = {z:?}");
});

readme_example!("### `saturation_temperature`", readme_example_saturation_temperature, {
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let t = eos::fugacity::saturation_temperature(eos::Family::Pr, &comp, 1e6)?;
println!("T = {t} K");
});

readme_example!("### `bubble_pressure`", readme_example_bubble_pressure, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let mut y = [0.0; 2];
let p = eos::fugacity::bubble_pressure(&mix, &[0.4, 0.6], 300.0, &mut work, &mut y)?;
println!("P = {p} Pa");
println!("y = {y:?}");
});

readme_example!("### `dew_pressure`", readme_example_dew_pressure, {
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }, eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let mut x = [0.0; 2];
let p = eos::fugacity::dew_pressure(&mix, &[0.4, 0.6], 300.0, &mut work, &mut x)?;
println!("P = {p} Pa");
println!("x = {x:?}");
});

readme_example!("### `from_f64`", readme_example_from_f64, {
use ricemath_cubic_eos::Float;
let v = <f32 as Float>::from_f64(0.1);
println!("f32 value = {v}");
});

readme_example!("### `to_f64`", readme_example_to_f64, {
use ricemath_cubic_eos::Float;
let v = Float::to_f64(0.1_f32);
println!("f64 value = {v}");
});

readme_example!("### `abs`", readme_example_abs, {
use ricemath_cubic_eos::Float;
let v = Float::abs(-2.5_f64);
println!("abs = {v}");
});

readme_example!("### `sqrt`", readme_example_sqrt, {
use ricemath_cubic_eos::Float;
let v = Float::sqrt(2.0_f64);
println!("sqrt = {v}");
});

readme_example!("### `cbrt`", readme_example_cbrt, {
use ricemath_cubic_eos::Float;
let v = Float::cbrt(27.0_f64);
println!("cbrt = {v}");
});

readme_example!("### `exp`", readme_example_exp, {
use ricemath_cubic_eos::Float;
let v = Float::exp(1.0_f64);
println!("exp = {v}");
});

readme_example!("### `ln`", readme_example_ln, {
use ricemath_cubic_eos::Float;
let v = Float::ln(10.0_f64);
println!("ln = {v}");
});

readme_example!("### `ln_1p`", readme_example_ln_1p, {
use ricemath_cubic_eos::Float;
let v = Float::ln_1p(1.0e-10_f64);
println!("ln_1p = {v}");
});

readme_example!("### `cos`", readme_example_cos, {
use ricemath_cubic_eos::Float;
let v = Float::cos(1.0_f64);
println!("cos = {v}");
});

readme_example!("### `acos`", readme_example_acos, {
use ricemath_cubic_eos::Float;
let v = Float::acos(0.5_f64);
println!("acos = {v}");
});

readme_example!("### `mul_add`", readme_example_mul_add, {
use ricemath_cubic_eos::Float;
let v = Float::mul_add(2.0_f64, 3.0, 4.0);
println!("mul_add = {v}");
});

readme_example!("### `is_finite`", readme_example_is_finite, {
use ricemath_cubic_eos::Float;
let v = Float::is_finite(f64::NAN);
println!("is_finite = {v}");
});

