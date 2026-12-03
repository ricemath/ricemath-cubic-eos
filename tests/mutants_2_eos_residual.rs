//! Tests that kill mutants of `root_factor` and `Reduced::ln_z_minus_b`.

use ricemath_cubic_eos::{Error, Family, Reduced, alpha, m_factor};

/// A root factor of exactly 0 is an error: `alpha` with `s == 0` must not return 0.
#[test]
fn alpha_rejects_root_factor_exactly_zero() {
    let mut hits = 0_u32;
    for k in 0..2900_u32 {
        let omega = 0.05 + f64::from(k) * 1e-3;
        let m = m_factor(Family::Pr, omega).unwrap();
        // Choose tr so that sqrt(tr) = 1 + 1/m; look for a pair where s is exactly 0.
        let st = 1.0 + 1.0 / m;
        let tr = st * st;
        if tr.sqrt() != st || 1.0 + m * (1.0 - st) != 0.0 {
            continue;
        }
        hits += 1;
        match alpha(Family::Pr, omega, tr) {
            Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "tr"),
            other => panic!("expected InvalidInput for s == 0, got {other:?}"),
        }
    }
    assert!(hits > 0, "no exact zero root factor found");
}

/// At `|(Z - 1) - B| == 1/2` the result is `ln(Z - B)`, not `ln_1p`.
#[test]
fn ln_z_minus_b_at_half_uses_ln() {
    let r = Reduced { a: 0.0_f64, b: 0.0 };
    for z in [1.5_f64, 0.5] {
        assert_eq!(r.ln_z_minus_b(z).to_bits(), libm::log(z).to_bits());
    }
    let r = Reduced { a: 0.0_f64, b: 0.25 };
    for z in [1.75_f64, 0.75] {
        assert_eq!(r.ln_z_minus_b(z).to_bits(), libm::log(z - 0.25).to_bits());
    }
}
