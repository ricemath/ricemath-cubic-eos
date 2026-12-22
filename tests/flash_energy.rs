//! Given caloric targets, recover temperature and phase equilibrium without allocation.
use ricemath_cubic_eos::flash_energy::{EnergyFlashInput, IdealGasCp, ph_flash, ps_flash};
use ricemath_cubic_eos::{Component, Family, Mixture};

#[test]
fn given_unreachable_target_when_flashing_then_no_value() {
    let comps = [Component {
        tc: 190.6_f64,
        pc: 4.6e6,
        omega: 0.011,
    }];
    let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
    let cp = [IdealGasCp {
        coefficients: &[30.0],
        t_ref: 300.0,
        p_ref: 1e5,
        h_ref: 0.0,
        s_ref: 0.0,
    }];
    let input = EnergyFlashInput {
        p: 1e5,
        target: 1e20,
        t_min: 250.0,
        t_max: 400.0,
    };
    for solve in [ph_flash, ps_flash] {
        assert!(
            solve(
                &mix,
                &[1.0],
                &cp,
                input,
                &mut [0.0; 6],
                &mut [0.0],
                &mut [0.0]
            )
            .is_err()
        );
    }
}
