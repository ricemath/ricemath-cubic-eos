// DO NOT EDIT. This file is written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.
// It is a thin layer: no calculation of its own.

import RiceMathCubicEos

enum UncertainTable {
    // swiftlint:disable:next function_parameter_count
    static func call(_ name: String, _ a: UncertainArgs) throws -> [Uncertain]? {
        switch name {
        case "m_factor_propagate":
            return try mFactorPropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "alpha_propagate":
            return try alphaPropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_a_propagate":
            return try pureAPropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_da_dt_propagate":
            return try pureDaDtPropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_b_propagate":
            return try pureBPropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "wilson_k_propagate":
            return try wilsonKPropagatePropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "wilson_ln_k_propagate":
            return try wilsonLnKPropagatePropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "wilson_pressure_propagate":
            return try wilsonPressurePropagatePropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "ln_phi_shift_propagate":
            return try lnPhiShiftPropagatePropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "z_roots_propagate":
            return try zRootsPropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "z_phase_propagate":
            return try zPhasePropagatePropagate(family: a.family, phase: a.phase, value: a.value, stdDev: a.stdDev, corr: nil)
        case "alpha_derivs_propagate":
            return try alphaDerivsPropagatePropagate(form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_a_derivs_propagate":
            return try pureADerivsPropagatePropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pressure_alpha_propagate":
            return try pressureAlphaPropagatePropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, value: a.value, stdDev: a.stdDev, corr: nil)
        case "z_alpha_propagate":
            return try zAlphaPropagatePropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, phase: a.phase, value: a.value, stdDev: a.stdDev, corr: nil)
        case "ln_phi_alpha_propagate":
            return try lnPhiAlphaPropagatePropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, phase: a.phase, value: a.value, stdDev: a.stdDev, corr: nil)
        case "saturation_pressure_propagate":
            return try saturationPressurePropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "saturation_z_propagate":
            return try saturationZPropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "saturation_temperature_propagate":
            return try saturationTemperaturePropagatePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        default: return nil
        }
    }
}
