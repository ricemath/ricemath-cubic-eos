//! Given exact-number inputs, check the public number-form adapters.
use ricemath_cubic_eos::{
    Family, Fraction, alpha_ratio, m_factor_ratio, pure_a_ratio, pure_da_dt_ratio,
    rachford_rice_ratio, translated_volume_ratio, wilson_k_ratio, wilson_ln_k_ratio,
    wilson_pressure_ratio, z_roots_ratio,
};

/// Given exact inputs of each supported integer width, when converted, then results keep plain bits.
#[test]
fn public_ratio_forms_accept_integer_widths_and_fractions() {
    let plain: f64 = ricemath_cubic_eos::alpha(Family::Pr, 0.0, 1.0).unwrap();
    for value in [
        alpha_ratio(Family::Pr, 0_i32, 1_i32),
        alpha_ratio(Family::Pr, 0_i64, 1_i64),
        alpha_ratio(Family::Pr, 0_u32, 1_u32),
        alpha_ratio(Family::Pr, 0_u64, 1_u64),
        alpha_ratio(Family::Pr, (0, 1), (2, 2)),
        alpha_ratio(Family::Pr, Fraction::new(0, 1).unwrap(), (1, 1)),
    ] {
        assert_eq!(value.unwrap().to_bits(), plain.to_bits());
    }
    assert_eq!(
        translated_volume_ratio(&[(1, 2), (1, 2)], &[(0, 1), (0, 1)], (1, 8), &mut [0.0; 4])
            .unwrap()
            .to_bits(),
        0.125_f64.to_bits()
    );
    assert!(alpha_ratio(Family::Pr, (1, 0), 1_i32).is_err());
    assert!(alpha_ratio(Family::Pr, 9_007_199_254_740_993_i64, 1_i32).is_err());
    assert!(m_factor_ratio(Family::Pr, (1, 10)).is_ok());
    assert!(z_roots_ratio(Family::Pr, 0_i32, (1, 8)).is_ok());
    assert!(rachford_rice_ratio(&[(1, 2), (1, 2)], &[(2, 1), (1, 2)], &mut [0.0; 4]).is_ok());
    let comp = ricemath_cubic_eos::Component {
        tc: 190.6,
        pc: 4.6e6,
        omega: 0.011,
    };
    assert!(pure_a_ratio(Family::Pr, &comp, 300_i32).is_ok());
    assert!(pure_da_dt_ratio(Family::Pr, &comp, 300_i64).is_ok());
    assert!(wilson_k_ratio(&comp, 300_u32, 100_000_u64).is_ok());
    assert!(wilson_ln_k_ratio(&comp, 300_i64, 100_000_i32).is_ok());
    assert!(wilson_pressure_ratio(&comp, 300_i32).is_ok());
    assert!(ricemath_cubic_eos::ln_phi_shift_ratio((3, 100_000), 300_i32, 100_000_i64).is_ok());
    // Given c = R and t = p = 1, the exact formula cancels to -1.
    let exact: Fraction = ricemath_cubic_eos::ln_phi_shift_ratio(
        (831_446_261_815_324_i64, 100_000_000_000_000_i64),
        1_i32,
        1_i64,
    )
    .unwrap();
    assert_eq!(exact, Fraction::new(-1, 1).unwrap());
}
