//! Tests that kill the work-length mutants of `src/residual.rs` and `src/volume.rs`.
use ricemath_cubic_eos::{Component, Error, Family, Mixture};
use ricemath_cubic_eos::{pressure, residual_enthalpy};

fn trio() -> [Component<f64>; 3] {
    [
        Component {
            tc: 190.564,
            pc: 4_599_200.0,
            omega: 0.01142,
        },
        Component {
            tc: 305.32,
            pc: 4_872_200.0,
            omega: 0.0995,
        },
        Component {
            tc: 617.7,
            pc: 2.103e6,
            omega: 0.4884,
        },
    ]
}

fn rejects_work<T>(r: &Result<T, Error>) -> bool {
    matches!(*r, Err(Error::InvalidInput { name: "work", .. }))
}

/// Given 2 and 3 components, when `work` is one entry short of 3 n, then the residual call rejects `work`.
#[test]
fn residual_work_length_is_exactly_three_n() {
    let comps = trio();
    let x = [1.0 / 3.0; 3];
    for n in 2..=3usize {
        let mix = Mixture::new(Family::Pr, &comps[..n], &[]).unwrap();
        let xs = &x[..n];
        let mut short = vec![0.0; 3 * n - 1];
        let r = residual_enthalpy(&mix, xs, 300.0, 1e5, 0.99, &mut short);
        assert!(rejects_work(&r));
        let mut ok = vec![0.0; 3 * n];
        assert!(residual_enthalpy(&mix, xs, 300.0, 1e5, 0.99, &mut ok).is_ok());
    }
}

/// Given 2 and 3 components, when `work` is one entry short of 3 n, then `pressure` rejects `work`.
#[test]
fn pressure_work_length_is_exactly_three_n() {
    let comps = trio();
    let x = [1.0 / 3.0; 3];
    for n in 2..=3usize {
        let mix = Mixture::new(Family::Pr, &comps[..n], &[]).unwrap();
        let xs = &x[..n];
        let mut short = vec![0.0; 3 * n - 1];
        assert!(rejects_work(&pressure(&mix, xs, 300.0, 1e-3, &mut short)));
        let mut ok = vec![0.0; 3 * n];
        assert!(pressure(&mix, xs, 300.0, 1e-3, &mut ok).is_ok());
    }
}
