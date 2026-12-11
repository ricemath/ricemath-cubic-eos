//! Tests that kill mutants of `src/residual.rs` and `src/volume.rs`.
use ricemath_cubic_eos::{Component, Error, Family, Mixture};
use ricemath_cubic_eos::{pressure, residual_enthalpy};

fn pair() -> [Component<f64>; 2] {
    [
        Component {
            tc: 190.564,
            pc: 4_599_200.0,
            omega: 0.01142,
        },
        Component {
            tc: 617.7,
            pc: 2.103e6,
            omega: 0.4884,
        },
    ]
}

fn is_work_error<T>(r: &Result<T, Error>) -> bool {
    matches!(*r, Err(Error::InvalidInput { name: "work", .. }))
}

/// Given two components, when `work` has 5 entries (less than 3 n), then the residual call rejects `work`.
#[test]
fn residual_work_needs_three_per_component() {
    let comps = pair();
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let r = residual_enthalpy(&mix, &[0.5, 0.5], 300.0, 1e5, 0.99, &mut [0.0; 5]);
    assert!(is_work_error(&r));
    let ok = residual_enthalpy(&mix, &[0.5, 0.5], 300.0, 1e5, 0.99, &mut [0.0; 6]);
    assert!(ok.is_ok());
}

/// Given two components, when `work` has 5 entries, then `pressure` rejects `work`.
#[test]
fn pressure_work_needs_three_per_component() {
    let comps = pair();
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let r = pressure(&mix, &[0.5, 0.5], 300.0, 1e-3, &mut [0.0; 5]);
    assert!(is_work_error(&r));
    let ok = pressure(&mix, &[0.5, 0.5], 300.0, 1e-3, &mut [0.0; 6]);
    assert!(ok.is_ok());
}
