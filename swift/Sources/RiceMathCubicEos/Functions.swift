// DO NOT EDIT. This file is written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.
// It is a thin layer: no calculation of its own.

import CRiceMathCubicEos

/// Calls `rm_cubiceos_ln_phi`.
public func lnPhi(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: mixture.comps.count)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_ln_phi(mp, x, x.count, t, p, z, &out, out.count, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ln_phi_f32`.
public func lnPhi(mixture: MixtureF32, x: [Float], t: Float, p: Float, z: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: mixture.comps.count)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_ln_phi_f32(mp, x, x.count, t, p, z, &out, out.count, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_residual_enthalpy`.
public func residualEnthalpy(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_residual_enthalpy(mp, x, x.count, t, p, z, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_residual_enthalpy_f32`.
public func residualEnthalpy(mixture: MixtureF32, x: [Float], t: Float, p: Float, z: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_residual_enthalpy_f32(mp, x, x.count, t, p, z, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_residual_entropy`.
public func residualEntropy(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_residual_entropy(mp, x, x.count, t, p, z, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_residual_entropy_f32`.
public func residualEntropy(mixture: MixtureF32, x: [Float], t: Float, p: Float, z: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_residual_entropy_f32(mp, x, x.count, t, p, z, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_residual_gibbs`.
public func residualGibbs(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_residual_gibbs(mp, x, x.count, t, p, z, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_residual_gibbs_f32`.
public func residualGibbs(mixture: MixtureF32, x: [Float], t: Float, p: Float, z: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_residual_gibbs_f32(mp, x, x.count, t, p, z, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pressure`.
public func pressure(mixture: Mixture, x: [Double], t: Double, v: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_pressure(mp, x, x.count, t, v, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pressure_f32`.
public func pressure(mixture: MixtureF32, x: [Float], t: Float, v: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_pressure_f32(mp, x, x.count, t, v, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_phase_compositions`.
public func phaseCompositions(z: [Double], k: [Double], v: Double) throws -> PhaseCompositions {
    var x = [Double](repeating: 0, count: z.count)
    var y = [Double](repeating: 0, count: z.count)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_phase_compositions(z, z.count, k, k.count, v, &x, &y, z.count, &detail)
    try checkStatus(status, detail)
    return PhaseCompositions(x: x, y: y)
}

/// Calls `rm_cubiceos_phase_compositions_f32`.
public func phaseCompositions(z: [Float], k: [Float], v: Float) throws -> PhaseCompositionsF32 {
    var x = [Float](repeating: 0, count: z.count)
    var y = [Float](repeating: 0, count: z.count)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_phase_compositions_f32(z, z.count, k, k.count, v, &x, &y, z.count, &detail)
    try checkStatus(status, detail)
    return PhaseCompositionsF32(x: x, y: y)
}

/// Calls `rm_cubiceos_tangent_plane_distance`.
public func tangentPlaneDistance(mixture: Mixture, z: [Double], w: [Double], t: Double, p: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_tangent_plane_distance(mp, z, z.count, w, w.count, t, p, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_tangent_plane_distance_f32`.
public func tangentPlaneDistance(mixture: MixtureF32, z: [Float], w: [Float], t: Float, p: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_tangent_plane_distance_f32(mp, z, z.count, w, w.count, t, p, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_stability_test`.
public func stabilityTest(mixture: Mixture, z: [Double], t: Double, p: Double) throws -> Stability {
    var out = [Double](repeating: 0, count: mixture.comps.count)
    var tm: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_stability_test(mp, z, z.count, t, p, &out, out.count, &tm, &detail) }
    try checkStatus(status, detail)
    return Stability(tm: tm, w: out)
}

/// Calls `rm_cubiceos_stability_test_f32`.
public func stabilityTest(mixture: MixtureF32, z: [Float], t: Float, p: Float) throws -> StabilityF32 {
    var out = [Float](repeating: 0, count: mixture.comps.count)
    var tm: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_stability_test_f32(mp, z, z.count, t, p, &out, out.count, &tm, &detail) }
    try checkStatus(status, detail)
    return StabilityF32(tm: tm, w: out)
}

/// Calls `rm_cubiceos_pt_flash`.
public func ptFlash(mixture: Mixture, z: [Double], t: Double, p: Double) throws -> Flash {
    var x = [Double](repeating: 0, count: mixture.comps.count)
    var y = [Double](repeating: 0, count: mixture.comps.count)
    var out = rm_cubiceos_flash()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_pt_flash(mp, z, z.count, t, p, &x, &y, mixture.comps.count, &out, &detail) }
    try checkStatus(status, detail)
    return Flash(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y)
}

/// Calls `rm_cubiceos_pt_flash_f32`.
public func ptFlash(mixture: MixtureF32, z: [Float], t: Float, p: Float) throws -> FlashF32 {
    var x = [Float](repeating: 0, count: mixture.comps.count)
    var y = [Float](repeating: 0, count: mixture.comps.count)
    var out = rm_cubiceos_flash_f32()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_pt_flash_f32(mp, z, z.count, t, p, &x, &y, mixture.comps.count, &out, &detail) }
    try checkStatus(status, detail)
    return FlashF32(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y)
}

/// Calls `rm_cubiceos_pt_flash_stable`.
public func ptFlashStable(mixture: Mixture, z: [Double], t: Double, p: Double) throws -> Flash {
    var x = [Double](repeating: 0, count: mixture.comps.count)
    var y = [Double](repeating: 0, count: mixture.comps.count)
    var out = rm_cubiceos_flash()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_pt_flash_stable(mp, z, z.count, t, p, &x, &y, mixture.comps.count, &out, &detail) }
    try checkStatus(status, detail)
    return Flash(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y)
}

/// Calls `rm_cubiceos_pt_flash_stable_f32`.
public func ptFlashStable(mixture: MixtureF32, z: [Float], t: Float, p: Float) throws -> FlashF32 {
    var x = [Float](repeating: 0, count: mixture.comps.count)
    var y = [Float](repeating: 0, count: mixture.comps.count)
    var out = rm_cubiceos_flash_f32()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_pt_flash_stable_f32(mp, z, z.count, t, p, &x, &y, mixture.comps.count, &out, &detail) }
    try checkStatus(status, detail)
    return FlashF32(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y)
}

/// Calls `rm_cubiceos_alpha_derivs`.
public func alphaDerivs(form: Int32, f1: Double, f2: Double, f3: Double, tc: Double, t: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_derivs(form, f1, f2, f3, tc, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_alpha_derivs_f32`.
public func alphaDerivs(form: Int32, f1: Float, f2: Float, f3: Float, tc: Float, t: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_derivs_f32(form, f1, f2, f3, tc, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_a_derivs`.
public func pureADerivs(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double) throws -> [Double] {
    var c_comp = comp.c
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_derivs(family.rawValue, form, f1, f2, f3, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_a_derivs_f32`.
public func pureADerivs(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: ComponentF32, t: Float) throws -> [Float] {
    var c_comp = comp.c
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_derivs_f32(family.rawValue, form, f1, f2, f3, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pressure_alpha`.
public func pressureAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double, v: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pressure_alpha(family.rawValue, form, f1, f2, f3, &c_comp, t, v, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pressure_alpha_f32`.
public func pressureAlpha(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: ComponentF32, t: Float, v: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pressure_alpha_f32(family.rawValue, form, f1, f2, f3, &c_comp, t, v, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_z_alpha`.
public func zAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double, p: Double, phase: Phase) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_alpha(family.rawValue, form, f1, f2, f3, &c_comp, t, p, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_z_alpha_f32`.
public func zAlpha(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: ComponentF32, t: Float, p: Float, phase: Phase) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_alpha_f32(family.rawValue, form, f1, f2, f3, &c_comp, t, p, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ln_phi_alpha`.
public func lnPhiAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double, p: Double, phase: Phase) throws -> [Double] {
    var c_comp = comp.c
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_alpha(family.rawValue, form, f1, f2, f3, &c_comp, t, p, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ln_phi_alpha_f32`.
public func lnPhiAlpha(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: ComponentF32, t: Float, p: Float, phase: Phase) throws -> [Float] {
    var c_comp = comp.c
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_alpha_f32(family.rawValue, form, f1, f2, f3, &c_comp, t, p, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_pressure_alpha`.
public func mixturePressureAlpha(mixture: Mixture, forms: [Double], x: [Double], t: Double, v: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_pressure_alpha(mp, forms, forms.count, x, x.count, t, v, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_pressure_alpha_f32`.
public func mixturePressureAlpha(mixture: MixtureF32, forms: [Float], x: [Float], t: Float, v: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_pressure_alpha_f32(mp, forms, forms.count, x, x.count, t, v, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_z_alpha`.
public func mixtureZAlpha(mixture: Mixture, forms: [Double], x: [Double], t: Double, p: Double, phase: Phase) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_z_alpha(mp, forms, forms.count, x, x.count, t, p, phase.rawValue, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_z_alpha_f32`.
public func mixtureZAlpha(mixture: MixtureF32, forms: [Float], x: [Float], t: Float, p: Float, phase: Phase) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_z_alpha_f32(mp, forms, forms.count, x, x.count, t, p, phase.rawValue, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_ln_phi_alpha`.
public func mixtureLnPhiAlpha(mixture: Mixture, forms: [Double], x: [Double], t: Double, p: Double, phase: Phase) throws -> [Double] {
    var out = [Double](repeating: 0, count: mixture.comps.count)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_ln_phi_alpha(mp, forms, forms.count, x, x.count, t, p, phase.rawValue, &out, out.count, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_ln_phi_alpha_f32`.
public func mixtureLnPhiAlpha(mixture: MixtureF32, forms: [Float], x: [Float], t: Float, p: Float, phase: Phase) throws -> [Float] {
    var out = [Float](repeating: 0, count: mixture.comps.count)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_ln_phi_alpha_f32(mp, forms, forms.count, x, x.count, t, p, phase.rawValue, &out, out.count, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ge_params`.
public func geParams(method: Int32, family: Family, comps: [Component], ka: [Double], kb: [Double], kc: [Double], x: [Double], t: Double, ge: Double, lnGamma: [Double]) throws -> [Double] {
    let c_comps = comps.map { $0.c }
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ge_params(method, family.rawValue, c_comps, comps.count, ka, kb, kc, ka.count, x, x.count, t, ge, lnGamma, lnGamma.count, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ge_params_f32`.
public func geParams(method: Int32, family: Family, comps: [ComponentF32], ka: [Float], kb: [Float], kc: [Float], x: [Float], t: Float, ge: Float, lnGamma: [Float]) throws -> [Float] {
    let c_comps = comps.map { $0.c }
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ge_params_f32(method, family.rawValue, c_comps, comps.count, ka, kb, kc, ka.count, x, x.count, t, ge, lnGamma, lnGamma.count, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ge_ln_phi`.
public func geLnPhi(method: Int32, family: Family, comps: [Component], ka: [Double], kb: [Double], kc: [Double], x: [Double], t: Double, p: Double, phase: Phase, ge: Double, lnGamma: [Double]) throws -> [Double] {
    let c_comps = comps.map { $0.c }
    var out = [Double](repeating: 0, count: comps.count)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ge_ln_phi(method, family.rawValue, c_comps, comps.count, ka, kb, kc, ka.count, x, x.count, t, p, phase.rawValue, ge, lnGamma, lnGamma.count, &out, out.count, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ge_ln_phi_f32`.
public func geLnPhi(method: Int32, family: Family, comps: [ComponentF32], ka: [Float], kb: [Float], kc: [Float], x: [Float], t: Float, p: Float, phase: Phase, ge: Float, lnGamma: [Float]) throws -> [Float] {
    let c_comps = comps.map { $0.c }
    var out = [Float](repeating: 0, count: comps.count)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ge_ln_phi_f32(method, family.rawValue, c_comps, comps.count, ka, kb, kc, ka.count, x, x.count, t, p, phase.rawValue, ge, lnGamma, lnGamma.count, &out, out.count, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_kij_value`.
public func kijValue(n: Int, ka: [Double], kb: [Double], kc: [Double], i: Int, j: Int, t: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_kij_value(n, ka, kb, kc, ka.count, i, j, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_kij_value_f32`.
public func kijValue(n: Int, ka: [Float], kb: [Float], kc: [Float], i: Int, j: Int, t: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_kij_value_f32(n, ka, kb, kc, ka.count, i, j, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_check`.
public func mixtureCheck(mixture: Mixture) throws -> Void {
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_check(mp, &detail) }
    try checkStatus(status, detail)
}

/// Calls `rm_cubiceos_mixture_check_f32`.
public func mixtureCheck(mixture: MixtureF32) throws -> Void {
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_check_f32(mp, &detail) }
    try checkStatus(status, detail)
}

/// Calls `rm_cubiceos_mixture_params`.
public func mixtureParams(mixture: Mixture, x: [Double], t: Double) throws -> MixParams {
    var work = [Double](repeating: 0, count: 3 * mixture.comps.count)
    var out = rm_cubiceos_mix_params()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_params(mp, x, x.count, t, &work, work.count, &out, &detail) }
    try checkStatus(status, detail)
    return MixParams(a: out.a, b: out.b, daDt: out.da_dt)
}

/// Calls `rm_cubiceos_mixture_params_f32`.
public func mixtureParams(mixture: MixtureF32, x: [Float], t: Float) throws -> MixParamsF32 {
    var work = [Float](repeating: 0, count: 3 * mixture.comps.count)
    var out = rm_cubiceos_mix_params_f32()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_params_f32(mp, x, x.count, t, &work, work.count, &out, &detail) }
    try checkStatus(status, detail)
    return MixParamsF32(a: out.a, b: out.b, daDt: out.da_dt)
}

/// Calls `rm_cubiceos_reduced`.
public func reduced(params: MixParams, t: Double, p: Double) throws -> Reduced {
    var c_params = params.c
    var out = rm_cubiceos_reduced_values()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_reduced(&c_params, t, p, &out, &detail)
    try checkStatus(status, detail)
    return Reduced(a: out.a, b: out.b)
}

/// Calls `rm_cubiceos_reduced_f32`.
public func reduced(params: MixParamsF32, t: Float, p: Float) throws -> ReducedF32 {
    var c_params = params.c
    var out = rm_cubiceos_reduced_values_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_reduced_f32(&c_params, t, p, &out, &detail)
    try checkStatus(status, detail)
    return ReducedF32(a: out.a, b: out.b)
}

/// Calls `rm_cubiceos_z_roots`.
public func zRoots(family: Family, a: Double, b: Double) throws -> Roots {
    var out = rm_cubiceos_roots()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_roots(family.rawValue, a, b, &out, &detail)
    try checkStatus(status, detail)
    return Roots(count: Int(out.count), z: withUnsafeBytes(of: out.z) { Array($0.bindMemory(to: Double.self).prefix(Int(out.count))) })
}

/// Calls `rm_cubiceos_z_roots_f32`.
public func zRoots(family: Family, a: Float, b: Float) throws -> RootsF32 {
    var out = rm_cubiceos_roots_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_roots_f32(family.rawValue, a, b, &out, &detail)
    try checkStatus(status, detail)
    return RootsF32(count: Int(out.count), z: withUnsafeBytes(of: out.z) { Array($0.bindMemory(to: Float.self).prefix(Int(out.count))) })
}

/// Calls `rm_cubiceos_z_phase`.
public func zPhase(family: Family, a: Double, b: Double, phase: Phase) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_phase(family.rawValue, a, b, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_z_phase_f32`.
public func zPhase(family: Family, a: Float, b: Float, phase: Phase) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_phase_f32(family.rawValue, a, b, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_rachford_rice`.
public func rachfordRice(z: [Double], k: [Double]) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_rachford_rice(z, z.count, k, k.count, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_rachford_rice_f32`.
public func rachfordRice(z: [Float], k: [Float]) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_rachford_rice_f32(z, z.count, k, k.count, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_omega_a`.
public func omegaA(family: Family) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_omega_a(family.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_omega_a_f32`.
public func omegaA(family: Family) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_omega_a_f32(family.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_omega_b`.
public func omegaB(family: Family) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_omega_b(family.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_omega_b_f32`.
public func omegaB(family: Family) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_omega_b_f32(family.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_m_factor`.
public func mFactor(family: Family, omega: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_m_factor(family.rawValue, omega, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_m_factor_f32`.
public func mFactor(family: Family, omega: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_m_factor_f32(family.rawValue, omega, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_alpha`.
public func alpha(family: Family, omega: Double, tr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha(family.rawValue, omega, tr, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_alpha_f32`.
public func alpha(family: Family, omega: Float, tr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_f32(family.rawValue, omega, tr, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_a`.
public func pureA(family: Family, comp: Component, t: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_a_f32`.
public func pureA(family: Family, comp: ComponentF32, t: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_f32(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_da_dt`.
public func pureDaDt(family: Family, comp: Component, t: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_da_dt(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_da_dt_f32`.
public func pureDaDt(family: Family, comp: ComponentF32, t: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_da_dt_f32(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_b`.
public func pureB(family: Family, comp: Component) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_b(family.rawValue, &c_comp, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_pure_b_f32`.
public func pureB(family: Family, comp: ComponentF32) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_b_f32(family.rawValue, &c_comp, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_k`.
public func wilsonK(comp: Component, t: Double, p: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_k(&c_comp, t, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_k_f32`.
public func wilsonK(comp: ComponentF32, t: Float, p: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_k_f32(&c_comp, t, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_ln_k`.
public func wilsonLnK(comp: Component, t: Double, p: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_ln_k(&c_comp, t, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_ln_k_f32`.
public func wilsonLnK(comp: ComponentF32, t: Float, p: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_ln_k_f32(&c_comp, t, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_pressure`.
public func wilsonPressure(comp: Component, t: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_pressure(&c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_pressure_f32`.
public func wilsonPressure(comp: ComponentF32, t: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_pressure_f32(&c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_translated_volume`.
public func translatedVolume(x: [Double], c: [Double], v: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_translated_volume(x, x.count, c, c.count, v, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_translated_volume_f32`.
public func translatedVolume(x: [Float], c: [Float], v: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_translated_volume_f32(x, x.count, c, c.count, v, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ln_phi_shift`.
public func lnPhiShift(c: Double, t: Double, p: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_shift(c, t, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_ln_phi_shift_f32`.
public func lnPhiShift(c: Float, t: Float, p: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_shift_f32(c, t, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_d2a_dt2`.
public func mixtureD2aDt2(mixture: Mixture, x: [Double], t: Double) throws -> Double {
    var work = [Double](repeating: 0, count: 3 * mixture.comps.count)
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_d2a_dt2(mp, x, x.count, t, &work, work.count, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_mixture_d2a_dt2_f32`.
public func mixtureD2aDt2(mixture: MixtureF32, x: [Float], t: Float) throws -> Float {
    var work = [Float](repeating: 0, count: 3 * mixture.comps.count)
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_mixture_d2a_dt2_f32(mp, x, x.count, t, &work, work.count, &out, &detail) }
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_bubble_pressure`.
public func wilsonBubblePressure(comps: [Component], x: [Double], t: Double) throws -> Double {
    let c_comps = comps.map { $0.c }
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_bubble_pressure(c_comps, comps.count, x, x.count, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_bubble_pressure_f32`.
public func wilsonBubblePressure(comps: [ComponentF32], x: [Float], t: Float) throws -> Float {
    let c_comps = comps.map { $0.c }
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_bubble_pressure_f32(c_comps, comps.count, x, x.count, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_dew_pressure`.
public func wilsonDewPressure(comps: [Component], y: [Double], t: Double) throws -> Double {
    let c_comps = comps.map { $0.c }
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_dew_pressure(c_comps, comps.count, y, y.count, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_dew_pressure_f32`.
public func wilsonDewPressure(comps: [ComponentF32], y: [Float], t: Float) throws -> Float {
    let c_comps = comps.map { $0.c }
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_dew_pressure_f32(c_comps, comps.count, y, y.count, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_bubble_temperature`.
public func wilsonBubbleTemperature(comps: [Component], x: [Double], p: Double) throws -> Double {
    let c_comps = comps.map { $0.c }
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_bubble_temperature(c_comps, comps.count, x, x.count, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_bubble_temperature_f32`.
public func wilsonBubbleTemperature(comps: [ComponentF32], x: [Float], p: Float) throws -> Float {
    let c_comps = comps.map { $0.c }
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_bubble_temperature_f32(c_comps, comps.count, x, x.count, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_dew_temperature`.
public func wilsonDewTemperature(comps: [Component], y: [Double], p: Double) throws -> Double {
    let c_comps = comps.map { $0.c }
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_dew_temperature(c_comps, comps.count, y, y.count, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_dew_temperature_f32`.
public func wilsonDewTemperature(comps: [ComponentF32], y: [Float], p: Float) throws -> Float {
    let c_comps = comps.map { $0.c }
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_dew_temperature_f32(c_comps, comps.count, y, y.count, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_wilson_vapor_fraction`.
public func wilsonVaporFraction(comps: [Component], z: [Double], t: Double, p: Double) throws -> VaporFraction {
    let c_comps = comps.map { $0.c }
    var k = [Double](repeating: 0, count: comps.count)
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_vapor_fraction(c_comps, comps.count, z, z.count, t, p, &k, k.count, &out, &detail)
    try checkStatus(status, detail)
    return VaporFraction(vaporFraction: out, k: k)
}

/// Calls `rm_cubiceos_wilson_vapor_fraction_f32`.
public func wilsonVaporFraction(comps: [ComponentF32], z: [Float], t: Float, p: Float) throws -> VaporFractionF32 {
    let c_comps = comps.map { $0.c }
    var k = [Float](repeating: 0, count: comps.count)
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_vapor_fraction_f32(c_comps, comps.count, z, z.count, t, p, &k, k.count, &out, &detail)
    try checkStatus(status, detail)
    return VaporFractionF32(vaporFraction: out, k: k)
}

/// Calls `rm_cubiceos_wilson_flash`.
public func wilsonFlash(comps: [Component], z: [Double], t: Double, p: Double) throws -> WilsonFlash {
    let c_comps = comps.map { $0.c }
    var k = [Double](repeating: 0, count: comps.count)
    var x = [Double](repeating: 0, count: comps.count)
    var y = [Double](repeating: 0, count: comps.count)
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_flash(c_comps, comps.count, z, z.count, t, p, &k, &x, &y, comps.count, &out, &detail)
    try checkStatus(status, detail)
    return WilsonFlash(vaporFraction: out, k: k, x: x, y: y)
}

/// Calls `rm_cubiceos_wilson_flash_f32`.
public func wilsonFlash(comps: [ComponentF32], z: [Float], t: Float, p: Float) throws -> WilsonFlashF32 {
    let c_comps = comps.map { $0.c }
    var k = [Float](repeating: 0, count: comps.count)
    var x = [Float](repeating: 0, count: comps.count)
    var y = [Float](repeating: 0, count: comps.count)
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_flash_f32(c_comps, comps.count, z, z.count, t, p, &k, &x, &y, comps.count, &out, &detail)
    try checkStatus(status, detail)
    return WilsonFlashF32(vaporFraction: out, k: k, x: x, y: y)
}

/// Calls `rm_cubiceos_saturation_pressure`.
public func saturationPressure(family: Family, comp: Component, t: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_pressure(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_saturation_pressure_f32`.
public func saturationPressure(family: Family, comp: ComponentF32, t: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_pressure_f32(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_saturation_z`.
public func saturationZ(family: Family, comp: Component, t: Double) throws -> [Double] {
    var c_comp = comp.c
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_z(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_saturation_z_f32`.
public func saturationZ(family: Family, comp: ComponentF32, t: Float) throws -> [Float] {
    var c_comp = comp.c
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_z_f32(family.rawValue, &c_comp, t, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_saturation_temperature`.
public func saturationTemperature(family: Family, comp: Component, p: Double) throws -> Double {
    var c_comp = comp.c
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_temperature(family.rawValue, &c_comp, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_saturation_temperature_f32`.
public func saturationTemperature(family: Family, comp: ComponentF32, p: Float) throws -> Float {
    var c_comp = comp.c
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_temperature_f32(family.rawValue, &c_comp, p, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_cubiceos_bubble_pressure`.
public func bubblePressure(mixture: Mixture, x: [Double], t: Double) throws -> BubblePressure {
    var y = [Double](repeating: 0, count: mixture.comps.count)
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_bubble_pressure(mp, x, x.count, t, &y, y.count, &out, &detail) }
    try checkStatus(status, detail)
    return BubblePressure(pressure: out, y: y)
}

/// Calls `rm_cubiceos_bubble_pressure_f32`.
public func bubblePressure(mixture: MixtureF32, x: [Float], t: Float) throws -> BubblePressureF32 {
    var y = [Float](repeating: 0, count: mixture.comps.count)
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_bubble_pressure_f32(mp, x, x.count, t, &y, y.count, &out, &detail) }
    try checkStatus(status, detail)
    return BubblePressureF32(pressure: out, y: y)
}

/// Calls `rm_cubiceos_dew_pressure`.
public func dewPressure(mixture: Mixture, y: [Double], t: Double) throws -> DewPressure {
    var x = [Double](repeating: 0, count: mixture.comps.count)
    var out: Double = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_dew_pressure(mp, y, y.count, t, &x, x.count, &out, &detail) }
    try checkStatus(status, detail)
    return DewPressure(pressure: out, x: x)
}

/// Calls `rm_cubiceos_dew_pressure_f32`.
public func dewPressure(mixture: MixtureF32, y: [Float], t: Float) throws -> DewPressureF32 {
    var x = [Float](repeating: 0, count: mixture.comps.count)
    var out: Float = 0
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_dew_pressure_f32(mp, y, y.count, t, &x, x.count, &out, &detail) }
    try checkStatus(status, detail)
    return DewPressureF32(pressure: out, x: x)
}

/// Calls `rm_cubiceos_ph_flash`.
public func phFlash(mixture: Mixture, z: [Double], coefficients: [Double], reference: [Double], p: Double, target: Double, tMin: Double, tMax: Double) throws -> EnergyFlash {
    var x = [Double](repeating: 0, count: mixture.comps.count)
    var y = [Double](repeating: 0, count: mixture.comps.count)
    var tOut: Double = 0
    var out = rm_cubiceos_flash()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_ph_flash(mp, z, z.count, coefficients, coefficients.count, reference, reference.count, p, target, tMin, tMax, &x, &y, mixture.comps.count, &tOut, &out, &detail) }
    try checkStatus(status, detail)
    return EnergyFlash(t: tOut, flash: Flash(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y))
}

/// Calls `rm_cubiceos_ph_flash_f32`.
public func phFlash(mixture: MixtureF32, z: [Float], coefficients: [Float], reference: [Float], p: Float, target: Float, tMin: Float, tMax: Float) throws -> EnergyFlashF32 {
    var x = [Float](repeating: 0, count: mixture.comps.count)
    var y = [Float](repeating: 0, count: mixture.comps.count)
    var tOut: Float = 0
    var out = rm_cubiceos_flash_f32()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_ph_flash_f32(mp, z, z.count, coefficients, coefficients.count, reference, reference.count, p, target, tMin, tMax, &x, &y, mixture.comps.count, &tOut, &out, &detail) }
    try checkStatus(status, detail)
    return EnergyFlashF32(t: tOut, flash: FlashF32(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y))
}

/// Calls `rm_cubiceos_ps_flash`.
public func psFlash(mixture: Mixture, z: [Double], coefficients: [Double], reference: [Double], p: Double, target: Double, tMin: Double, tMax: Double) throws -> EnergyFlash {
    var x = [Double](repeating: 0, count: mixture.comps.count)
    var y = [Double](repeating: 0, count: mixture.comps.count)
    var tOut: Double = 0
    var out = rm_cubiceos_flash()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_ps_flash(mp, z, z.count, coefficients, coefficients.count, reference, reference.count, p, target, tMin, tMax, &x, &y, mixture.comps.count, &tOut, &out, &detail) }
    try checkStatus(status, detail)
    return EnergyFlash(t: tOut, flash: Flash(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y))
}

/// Calls `rm_cubiceos_ps_flash_f32`.
public func psFlash(mixture: MixtureF32, z: [Float], coefficients: [Float], reference: [Float], p: Float, target: Float, tMin: Float, tMax: Float) throws -> EnergyFlashF32 {
    var x = [Float](repeating: 0, count: mixture.comps.count)
    var y = [Float](repeating: 0, count: mixture.comps.count)
    var tOut: Float = 0
    var out = rm_cubiceos_flash_f32()
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_ps_flash_f32(mp, z, z.count, coefficients, coefficients.count, reference, reference.count, p, target, tMin, tMax, &x, &y, mixture.comps.count, &tOut, &out, &detail) }
    try checkStatus(status, detail)
    return EnergyFlashF32(t: tOut, flash: FlashF32(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y))
}

/// Calls `rm_cubiceos_critical_point`.
public func criticalPoint(mixture: Mixture, z: [Double]) throws -> CriticalPoint {
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_critical_point(mp, z, z.count, &out, &detail) }
    try checkStatus(status, detail)
    return CriticalPoint(t: out[0], p: out[1], v: out[2])
}

/// Calls `rm_cubiceos_critical_point_f32`.
public func criticalPoint(mixture: MixtureF32, z: [Float]) throws -> CriticalPointF32 {
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_critical_point_f32(mp, z, z.count, &out, &detail) }
    try checkStatus(status, detail)
    return CriticalPointF32(t: out[0], p: out[1], v: out[2])
}

/// Calls `rm_cubiceos_critical_point_from`.
public func criticalPointFrom(mixture: Mixture, z: [Double], tGuess: Double, vGuess: Double) throws -> CriticalPoint {
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_critical_point_from(mp, z, z.count, tGuess, vGuess, &out, &detail) }
    try checkStatus(status, detail)
    return CriticalPoint(t: out[0], p: out[1], v: out[2])
}

/// Calls `rm_cubiceos_critical_point_from_f32`.
public func criticalPointFrom(mixture: MixtureF32, z: [Float], tGuess: Float, vGuess: Float) throws -> CriticalPointF32 {
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = mixture.withC { mp in rm_cubiceos_critical_point_from_f32(mp, z, z.count, tGuess, vGuess, &out, &detail) }
    try checkStatus(status, detail)
    return CriticalPointF32(t: out[0], p: out[1], v: out[2])
}

/// Calls `rm_cubiceos_m_factor_propagate`.
public func mFactorPropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_m_factor_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_m_factor_propagate_f32`.
public func mFactorPropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_m_factor_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_alpha_propagate`.
public func alphaPropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_alpha_propagate_f32`.
public func alphaPropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_a_propagate`.
public func pureAPropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_a_propagate_f32`.
public func pureAPropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_da_dt_propagate`.
public func pureDaDtPropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_da_dt_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_da_dt_propagate_f32`.
public func pureDaDtPropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_da_dt_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_b_propagate`.
public func pureBPropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_b_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_b_propagate_f32`.
public func pureBPropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_b_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_wilson_k_propagate`.
public func wilsonKPropagatePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_k_propagate(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_wilson_k_propagate_f32`.
public func wilsonKPropagatePropagate(value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_k_propagate_f32(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_wilson_ln_k_propagate`.
public func wilsonLnKPropagatePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_ln_k_propagate(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_wilson_ln_k_propagate_f32`.
public func wilsonLnKPropagatePropagate(value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_ln_k_propagate_f32(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_wilson_pressure_propagate`.
public func wilsonPressurePropagatePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_pressure_propagate(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_wilson_pressure_propagate_f32`.
public func wilsonPressurePropagatePropagate(value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_pressure_propagate_f32(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_ln_phi_shift_propagate`.
public func lnPhiShiftPropagatePropagate(value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_shift_propagate(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_ln_phi_shift_propagate_f32`.
public func lnPhiShiftPropagatePropagate(value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_shift_propagate_f32(value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_z_roots_propagate`.
public func zRootsPropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_roots_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_z_roots_propagate_f32`.
public func zRootsPropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_roots_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_z_phase_propagate`.
public func zPhasePropagatePropagate(family: Family, phase: Phase, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_phase_propagate(family.rawValue, phase.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_z_phase_propagate_f32`.
public func zPhasePropagatePropagate(family: Family, phase: Phase, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_phase_propagate_f32(family.rawValue, phase.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_alpha_derivs_propagate`.
public func alphaDerivsPropagatePropagate(form: Int32, f1: Double, f2: Double, f3: Double, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_derivs_propagate(form, f1, f2, f3, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_alpha_derivs_propagate_f32`.
public func alphaDerivsPropagatePropagate(form: Int32, f1: Float, f2: Float, f3: Float, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_derivs_propagate_f32(form, f1, f2, f3, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_a_derivs_propagate`.
public func pureADerivsPropagatePropagate(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_derivs_propagate(family.rawValue, form, f1, f2, f3, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pure_a_derivs_propagate_f32`.
public func pureADerivsPropagatePropagate(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_derivs_propagate_f32(family.rawValue, form, f1, f2, f3, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pressure_alpha_propagate`.
public func pressureAlphaPropagatePropagate(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pressure_alpha_propagate(family.rawValue, form, f1, f2, f3, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_pressure_alpha_propagate_f32`.
public func pressureAlphaPropagatePropagate(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pressure_alpha_propagate_f32(family.rawValue, form, f1, f2, f3, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_z_alpha_propagate`.
public func zAlphaPropagatePropagate(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, phase: Phase, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_alpha_propagate(family.rawValue, form, f1, f2, f3, phase.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_z_alpha_propagate_f32`.
public func zAlphaPropagatePropagate(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, phase: Phase, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_alpha_propagate_f32(family.rawValue, form, f1, f2, f3, phase.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_ln_phi_alpha_propagate`.
public func lnPhiAlphaPropagatePropagate(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, phase: Phase, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_alpha_propagate(family.rawValue, form, f1, f2, f3, phase.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_ln_phi_alpha_propagate_f32`.
public func lnPhiAlphaPropagatePropagate(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, phase: Phase, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_alpha_propagate_f32(family.rawValue, form, f1, f2, f3, phase.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_saturation_pressure_propagate`.
public func saturationPressurePropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_pressure_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_saturation_pressure_propagate_f32`.
public func saturationPressurePropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_pressure_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_saturation_z_propagate`.
public func saturationZPropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_z_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_saturation_z_propagate_f32`.
public func saturationZPropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_z_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_saturation_temperature_propagate`.
public func saturationTemperaturePropagatePropagate(family: Family, value: [Double], stdDev: [Double], corr: [[Double]]? = nil) throws -> [Uncertain] {
    let count = value.count
    let flatCorr: [Double]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_temperature_propagate(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { Uncertain(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_saturation_temperature_propagate_f32`.
public func saturationTemperaturePropagatePropagate(family: Family, value: [Float], stdDev: [Float], corr: [[Float]]? = nil) throws -> [UncertainF32] {
    let count = value.count
    let flatCorr: [Float]? = corr.map { $0.flatMap { $0 } }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 1 * count)
    var outNote = [Int32](repeating: 0, count: 1)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_temperature_propagate_f32(family.rawValue, value, stdDev, flatCorr, &outValue, &outStdDev, &outGrad, &outNote, &detail)
    try checkStatus(status, detail)
    return (0..<1).map { UncertainF32(value: outValue[$0], stdDev: outStdDev[$0], note: Note(code: outNote[$0]), gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }
}

/// Calls `rm_cubiceos_m_factor_u`.
public func mFactor(family: Family, omega: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_m_factor_u(family.rawValue, omega.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_m_factor_f32_u`.
public func mFactor(family: Family, omega: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_m_factor_f32_u(family.rawValue, omega.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_alpha_u`.
public func alpha(family: Family, omega: Measured, tr: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_u(family.rawValue, omega.c, tr.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_alpha_f32_u`.
public func alpha(family: Family, omega: MeasuredF32, tr: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_f32_u(family.rawValue, omega.c, tr.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_pure_a_u`.
public func pureA(family: Family, comp: MeasuredComponent, t: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_pure_a_f32_u`.
public func pureA(family: Family, comp: MeasuredComponentF32, t: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_f32_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_pure_da_dt_u`.
public func pureDaDt(family: Family, comp: MeasuredComponent, t: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_da_dt_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_pure_da_dt_f32_u`.
public func pureDaDt(family: Family, comp: MeasuredComponentF32, t: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_da_dt_f32_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_pure_b_u`.
public func pureB(family: Family, comp: MeasuredComponent) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_b_u(family.rawValue, &c_comp, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_pure_b_f32_u`.
public func pureB(family: Family, comp: MeasuredComponentF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_b_f32_u(family.rawValue, &c_comp, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_wilson_k_u`.
public func wilsonK(comp: MeasuredComponent, t: Measured, p: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_k_u(&c_comp, t.c, p.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_wilson_k_f32_u`.
public func wilsonK(comp: MeasuredComponentF32, t: MeasuredF32, p: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_k_f32_u(&c_comp, t.c, p.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_wilson_ln_k_u`.
public func wilsonLnK(comp: MeasuredComponent, t: Measured, p: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_ln_k_u(&c_comp, t.c, p.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_wilson_ln_k_f32_u`.
public func wilsonLnK(comp: MeasuredComponentF32, t: MeasuredF32, p: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_ln_k_f32_u(&c_comp, t.c, p.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_wilson_pressure_u`.
public func wilsonPressure(comp: MeasuredComponent, t: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_pressure_u(&c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_wilson_pressure_f32_u`.
public func wilsonPressure(comp: MeasuredComponentF32, t: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_wilson_pressure_f32_u(&c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_ln_phi_shift_u`.
public func lnPhiShift(c: Measured, t: Measured, p: Measured) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_shift_u(c.c, t.c, p.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_ln_phi_shift_f32_u`.
public func lnPhiShift(c: MeasuredF32, t: MeasuredF32, p: MeasuredF32) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_shift_f32_u(c.c, t.c, p.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_z_roots_u`.
public func zRoots(family: Family, a: Measured, b: Measured) throws -> [Uncertain] {
    var out = [rm_measured_out](repeating: .init(), count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_roots_u(family.rawValue, a.c, b.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { Uncertain(c: $0) }
}

/// Calls `rm_cubiceos_z_roots_f32_u`.
public func zRoots(family: Family, a: MeasuredF32, b: MeasuredF32) throws -> [UncertainF32] {
    var out = [rm_measured_out_f32](repeating: .init(), count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_roots_f32_u(family.rawValue, a.c, b.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { UncertainF32(c: $0) }
}

/// Calls `rm_cubiceos_z_phase_u`.
public func zPhase(family: Family, a: Measured, b: Measured, phase: Phase) throws -> Uncertain {
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_phase_u(family.rawValue, a.c, b.c, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_z_phase_f32_u`.
public func zPhase(family: Family, a: MeasuredF32, b: MeasuredF32, phase: Phase) throws -> UncertainF32 {
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_phase_f32_u(family.rawValue, a.c, b.c, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_alpha_derivs_u`.
public func alphaDerivs(form: Int32, f1: Double, f2: Double, f3: Double, tc: Measured, t: Measured) throws -> [Uncertain] {
    var out = [rm_measured_out](repeating: .init(), count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_derivs_u(form, f1, f2, f3, tc.c, t.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { Uncertain(c: $0) }
}

/// Calls `rm_cubiceos_alpha_derivs_f32_u`.
public func alphaDerivs(form: Int32, f1: Float, f2: Float, f3: Float, tc: MeasuredF32, t: MeasuredF32) throws -> [UncertainF32] {
    var out = [rm_measured_out_f32](repeating: .init(), count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_alpha_derivs_f32_u(form, f1, f2, f3, tc.c, t.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { UncertainF32(c: $0) }
}

/// Calls `rm_cubiceos_pure_a_derivs_u`.
public func pureADerivs(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: MeasuredComponent, t: Measured) throws -> [Uncertain] {
    var c_comp = comp.c
    var out = [rm_measured_out](repeating: .init(), count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_derivs_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { Uncertain(c: $0) }
}

/// Calls `rm_cubiceos_pure_a_derivs_f32_u`.
public func pureADerivs(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: MeasuredComponentF32, t: MeasuredF32) throws -> [UncertainF32] {
    var c_comp = comp.c
    var out = [rm_measured_out_f32](repeating: .init(), count: 3)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pure_a_derivs_f32_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { UncertainF32(c: $0) }
}

/// Calls `rm_cubiceos_pressure_alpha_u`.
public func pressureAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: MeasuredComponent, t: Measured, v: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pressure_alpha_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, v.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_pressure_alpha_f32_u`.
public func pressureAlpha(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: MeasuredComponentF32, t: MeasuredF32, v: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_pressure_alpha_f32_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, v.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_z_alpha_u`.
public func zAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: MeasuredComponent, t: Measured, p: Measured, phase: Phase) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_alpha_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, p.c, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_z_alpha_f32_u`.
public func zAlpha(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: MeasuredComponentF32, t: MeasuredF32, p: MeasuredF32, phase: Phase) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_z_alpha_f32_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, p.c, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_ln_phi_alpha_u`.
public func lnPhiAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: MeasuredComponent, t: Measured, p: Measured, phase: Phase) throws -> [Uncertain] {
    var c_comp = comp.c
    var out = [rm_measured_out](repeating: .init(), count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_alpha_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, p.c, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out.map { Uncertain(c: $0) }
}

/// Calls `rm_cubiceos_ln_phi_alpha_f32_u`.
public func lnPhiAlpha(family: Family, form: Int32, f1: Float, f2: Float, f3: Float, comp: MeasuredComponentF32, t: MeasuredF32, p: MeasuredF32, phase: Phase) throws -> [UncertainF32] {
    var c_comp = comp.c
    var out = [rm_measured_out_f32](repeating: .init(), count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_ln_phi_alpha_f32_u(family.rawValue, form, f1, f2, f3, &c_comp, t.c, p.c, phase.rawValue, &out, &detail)
    try checkStatus(status, detail)
    return out.map { UncertainF32(c: $0) }
}

/// Calls `rm_cubiceos_saturation_pressure_u`.
public func saturationPressure(family: Family, comp: MeasuredComponent, t: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_pressure_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_saturation_pressure_f32_u`.
public func saturationPressure(family: Family, comp: MeasuredComponentF32, t: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_pressure_f32_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}

/// Calls `rm_cubiceos_saturation_z_u`.
public func saturationZ(family: Family, comp: MeasuredComponent, t: Measured) throws -> [Uncertain] {
    var c_comp = comp.c
    var out = [rm_measured_out](repeating: .init(), count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_z_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { Uncertain(c: $0) }
}

/// Calls `rm_cubiceos_saturation_z_f32_u`.
public func saturationZ(family: Family, comp: MeasuredComponentF32, t: MeasuredF32) throws -> [UncertainF32] {
    var c_comp = comp.c
    var out = [rm_measured_out_f32](repeating: .init(), count: 2)
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_z_f32_u(family.rawValue, &c_comp, t.c, &out, &detail)
    try checkStatus(status, detail)
    return out.map { UncertainF32(c: $0) }
}

/// Calls `rm_cubiceos_saturation_temperature_u`.
public func saturationTemperature(family: Family, comp: MeasuredComponent, p: Measured) throws -> Uncertain {
    var c_comp = comp.c
    var out = rm_measured_out()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_temperature_u(family.rawValue, &c_comp, p.c, &out, &detail)
    try checkStatus(status, detail)
    return Uncertain(c: out)
}

/// Calls `rm_cubiceos_saturation_temperature_f32_u`.
public func saturationTemperature(family: Family, comp: MeasuredComponentF32, p: MeasuredF32) throws -> UncertainF32 {
    var c_comp = comp.c
    var out = rm_measured_out_f32()
    var detail = rm_cubiceos_error_detail()
    let status = rm_cubiceos_saturation_temperature_f32_u(family.rawValue, &c_comp, p.c, &out, &detail)
    try checkStatus(status, detail)
    return UncertainF32(c: out)
}
