// DO NOT EDIT. This file is written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.
// It is a thin layer: no calculation of its own.

import RiceMathCubicEos

enum UncertainTable {
    // swiftlint:disable:next function_parameter_count
    static func call(_ name: String, _ a: UncertainArgs) throws -> [Uncertain]? {
        switch name {
        case "m_factor":
            return try mFactorPropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "alpha":
            return try alphaPropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_a":
            return try pureAPropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_da_dt":
            return try pureDaDtPropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_b":
            return try pureBPropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "wilson_k":
            return try wilsonKPropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "wilson_ln_k":
            return try wilsonLnKPropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "wilson_pressure":
            return try wilsonPressurePropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "ln_phi_shift":
            return try lnPhiShiftPropagate(value: a.value, stdDev: a.stdDev, corr: nil)
        case "z_roots":
            return try zRootsPropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "z_phase":
            return try zPhasePropagate(family: a.family, phase: a.phase, value: a.value, stdDev: a.stdDev, corr: nil)
        case "alpha_derivs":
            return try alphaDerivsPropagate(form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pure_a_derivs":
            return try pureADerivsPropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, value: a.value, stdDev: a.stdDev, corr: nil)
        case "pressure_alpha":
            return try pressureAlphaPropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, value: a.value, stdDev: a.stdDev, corr: nil)
        case "z_alpha":
            return try zAlphaPropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, phase: a.phase, value: a.value, stdDev: a.stdDev, corr: nil)
        case "ln_phi_alpha":
            return try lnPhiAlphaPropagate(family: a.family, form: a.form, f1: a.f1, f2: a.f2, f3: a.f3, phase: a.phase, value: a.value, stdDev: a.stdDev, corr: nil)
        case "saturation_pressure":
            return try saturationPressurePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "saturation_z":
            return try saturationZPropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        case "saturation_temperature":
            return try saturationTemperaturePropagate(family: a.family, value: a.value, stdDev: a.stdDev, corr: nil)
        default: return nil
        }
    }
}
