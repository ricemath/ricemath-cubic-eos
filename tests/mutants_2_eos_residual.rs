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
        let s = 1.0 + m * (1.0 - st);
        if tr.sqrt().to_bits() != st.to_bits() || s.to_bits() != 0.0_f64.to_bits() {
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
    let mut differ = 0_u32;
    for k in 0..2000_u32 {
        let b = f64::from(k) / 997.0;
        let r = Reduced { a: 0.0_f64, b };
        for z in [1.5 + b, 0.5 + b] {
            let w = (z - 1.0) - b;
            if w.abs().to_bits() != 0.5_f64.to_bits() {
                continue;
            }
            let want = libm::log(z - b);
            assert_eq!(r.ln_z_minus_b(z).to_bits(), want.to_bits());
            if want.to_bits() != libm::log1p(w).to_bits() {
                differ += 1;
            }
        }
    }
    assert!(
        differ > 0,
        "ln and ln_1p agree on every case: the test cannot tell them apart"
    );
}
