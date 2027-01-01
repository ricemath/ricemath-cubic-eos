//! The `_u` forms of the functions with a struct or list input, against the analytic derivative
//! or an independent wide central difference of the plain function.

use ricemath_cubic_eos::mixing::{mixture_d2a_dt2, mixture_d2a_dt2_u};
use ricemath_cubic_eos::residual::{
    residual_enthalpy, residual_enthalpy_u, residual_entropy, residual_entropy_u, residual_gibbs,
    residual_gibbs_u,
};
use ricemath_cubic_eos::uncertain::{Measured, UncertainError};
use ricemath_cubic_eos::volume::{pressure, pressure_u};
use ricemath_cubic_eos::wilson::{
    wilson_bubble_pressure, wilson_bubble_pressure_u, wilson_bubble_temperature,
    wilson_bubble_temperature_u, wilson_dew_pressure, wilson_dew_pressure_u,
    wilson_dew_temperature, wilson_dew_temperature_u,
};
use ricemath_cubic_eos::{Component, Family, GAS_CONSTANT, Mixture};

const C: [Component<f64>; 1] = [Component {
    tc: 190.6,
    pc: 4.6e6,
    omega: 0.011,
}];
const C2: [Component<f64>; 2] = [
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

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} vs {b}");
}

/// Wide central difference, independent of the library step search.
fn diff(f: impl Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-5 * x.abs();
    (f(x + h) - f(x - h)) / (2.0 * h)
}

#[test]
fn pressure_u_matches_the_analytic_van_der_waals_derivative() {
    let mix = Mixture::new(Family::VanDerWaals, &C, &[]).unwrap();
    let (t, v, st, sv) = (300.0, 0.025, 0.5, 1e-4);
    let mut w = [0.0; 128];
    let r = pressure_u(
        &mix,
        &[1.0],
        Measured::new(t, st).unwrap(),
        Measured::new(v, sv).unwrap(),
        &mut w,
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        pressure(&mix, &[1.0], t, v, &mut w).unwrap().to_bits()
    );
    let (tc, pc) = (C[0].tc, C[0].pc);
    let a = 27.0 * GAS_CONSTANT * GAS_CONSTANT * tc * tc / (64.0 * pc);
    let b = GAS_CONSTANT * tc / (8.0 * pc);
    let dt = GAS_CONSTANT / (v - b);
    let dv = -GAS_CONSTANT * t / ((v - b) * (v - b)) + 2.0 * a / (v * v * v);
    close(r.std_dev, (dt * st).hypot(dv * sv), 1e-6);
}

#[test]
fn exact_inputs_give_zero_std_dev_and_the_plain_bits() {
    let mix = Mixture::new(Family::Pr, &C, &[]).unwrap();
    let mut w = [0.0; 128];
    let e = Measured::exact;
    let r = residual_gibbs_u(&mix, &[1.0], e(300.0), e(1e5), e(0.99), &mut w).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let p = residual_gibbs(&mix, &[1.0], 300.0, 1e5, 0.99, &mut w).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
}

#[test]
fn a_plain_error_is_returned_as_plain() {
    let mix = Mixture::new(Family::Pr, &C, &[]).unwrap();
    let mut w = [0.0; 128];
    let r = pressure_u(
        &mix,
        &[1.0],
        Measured::new(300.0, 1.0).unwrap(),
        Measured::new(-1.0, 0.1).unwrap(),
        &mut w,
    );
    assert!(matches!(r, Err(UncertainError::Plain(_))));
}

#[test]
fn residuals_match_a_wide_difference_of_the_plain_function() {
    let mix = Mixture::new(Family::Pr, &C2, &[]).unwrap();
    let x = [0.4, 0.6];
    let (t, p, z) = (300.0, 2e6, 0.9);
    let (st, sp, sz) = (0.5, 1e3, 0.002);
    let mut w = [0.0; 256];
    type Plain = fn(
        &Mixture<'_, f64>,
        &[f64],
        f64,
        f64,
        f64,
        &mut [f64],
    ) -> Result<f64, ricemath_cubic_eos::Error>;
    let plains: [Plain; 3] = [residual_enthalpy, residual_entropy, residual_gibbs];
    let forms = [residual_enthalpy_u, residual_entropy_u, residual_gibbs_u];
    for (plain, form) in plains.iter().zip(forms) {
        let r = form(
            &mix,
            &x,
            Measured::new(t, st).unwrap(),
            Measured::new(p, sp).unwrap(),
            Measured::new(z, sz).unwrap(),
            &mut w,
        )
        .unwrap();
        let f = |a: f64, b: f64, c: f64| plain(&mix, &x, a, b, c, &mut [0.0; 256]).unwrap();
        let dt = diff(|v| f(v, p, z), t);
        let dp = diff(|v| f(t, v, z), p);
        let dz = diff(|v| f(t, p, v), z);
        let want = ((dt * st).powi(2) + (dp * sp).powi(2) + (dz * sz).powi(2)).sqrt();
        close(r.std_dev, want, 1e-5);
    }
}

#[test]
fn d2a_dt2_and_the_wilson_forms_match_a_wide_difference() {
    let mix = Mixture::new(Family::Pr, &C2, &[]).unwrap();
    let x = [0.4, 0.6];
    let mut w = [0.0; 256];
    let r = mixture_d2a_dt2_u(&mix, &x, Measured::new(250.0, 0.5).unwrap(), &mut w).unwrap();
    let d = diff(
        |t| mixture_d2a_dt2(&mix, &x, t, &mut [0.0; 256]).unwrap(),
        250.0,
    );
    close(r.std_dev, (d * 0.5).abs(), 1e-5);

    type Plain = fn(&[Component<f64>], &[f64], f64) -> Result<f64, ricemath_cubic_eos::Error>;
    type Form = fn(
        &[Component<f64>],
        &[f64],
        Measured<f64>,
    ) -> Result<ricemath_cubic_eos::uncertain::Uncertain<f64>, UncertainError>;
    let cases: [(Plain, Form, f64, f64); 4] = [
        (wilson_bubble_pressure, wilson_bubble_pressure_u, 200.0, 0.5),
        (wilson_dew_pressure, wilson_dew_pressure_u, 200.0, 0.5),
        (
            wilson_bubble_temperature,
            wilson_bubble_temperature_u,
            1e5,
            100.0,
        ),
        (wilson_dew_temperature, wilson_dew_temperature_u, 1e5, 100.0),
    ];
    for (plain, form, at, s) in cases {
        let r = form(&C2, &x, Measured::new(at, s).unwrap());
        let value = plain(&C2, &x, at).unwrap();
        match r {
            Ok(u) => {
                assert_eq!(u.value.to_bits(), value.to_bits());
                close(
                    u.std_dev,
                    (diff(|v| plain(&C2, &x, v).unwrap(), at) * s).abs(),
                    1e-4,
                );
            }
            // A slope that is not single and finite is an error, never a wrong number.
            Err(e) => assert!(matches!(e, UncertainError::Unavailable(_)), "{e}"),
        }
    }
}

#[test]
fn bubble_and_dew_pressure_u_match_a_wide_difference() {
    use ricemath_cubic_eos::fugacity::{
        SATURATION_WORK, bubble_pressure, bubble_pressure_u, dew_pressure, dew_pressure_u,
    };
    let mix = Mixture::new(Family::Pr, &C2, &[]).unwrap();
    let x = [0.4, 0.6];
    let (t, s) = (220.0, 0.2);
    let mut w = [0.0; SATURATION_WORK];
    let mut o = [0.0; 2];
    let plain_b =
        |t: f64| bubble_pressure(&mix, &x, t, &mut [0.0; SATURATION_WORK], &mut [0.0; 2]).unwrap();
    let plain_d =
        |t: f64| dew_pressure(&mix, &x, t, &mut [0.0; SATURATION_WORK], &mut [0.0; 2]).unwrap();
    let b = bubble_pressure_u(&mix, &x, Measured::new(t, s).unwrap(), &mut w, &mut o).unwrap();
    assert_eq!(b.value.to_bits(), plain_b(t).to_bits());
    close(b.std_dev, (diff(plain_b, t) * s).abs(), 1e-4);
    let d = dew_pressure_u(&mix, &x, Measured::new(t, s).unwrap(), &mut w, &mut o).unwrap();
    assert_eq!(d.value.to_bits(), plain_d(t).to_bits());
    close(d.std_dev, (diff(plain_d, t) * s).abs(), 1e-4);
}
