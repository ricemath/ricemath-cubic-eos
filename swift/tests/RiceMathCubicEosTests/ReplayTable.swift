// DO NOT EDIT. This file is written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.
// It is a thin layer: no calculation of its own.

import RiceMathCubicEos

enum ReplayTable {
    static func call(_ name: String, single: Bool, _ r: inout Reader) throws -> [Double]? {
        switch (name, single) {
        case ("ln_phi", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            let z = Double(r.next())
            _ = n
            return flatten(try lnPhi(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("ln_phi", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            let z = Float(r.next())
            _ = n
            return flatten(try lnPhi(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("residual_enthalpy", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            let z = Double(r.next())
            _ = n
            return flatten(try residualEnthalpy(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("residual_enthalpy", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            let z = Float(r.next())
            _ = n
            return flatten(try residualEnthalpy(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("residual_entropy", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            let z = Double(r.next())
            _ = n
            return flatten(try residualEntropy(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("residual_entropy", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            let z = Float(r.next())
            _ = n
            return flatten(try residualEntropy(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("residual_gibbs", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            let z = Double(r.next())
            _ = n
            return flatten(try residualGibbs(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("residual_gibbs", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            let z = Float(r.next())
            _ = n
            return flatten(try residualGibbs(mixture: mixture, x: x, t: t, p: p, z: z))
        case ("pressure", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let v = Double(r.next())
            _ = n
            return flatten(try pressure(mixture: mixture, x: x, t: t, v: v))
        case ("pressure", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let v = Float(r.next())
            _ = n
            return flatten(try pressure(mixture: mixture, x: x, t: t, v: v))
        case ("phase_compositions", false):
            let n = Int(r.next())
            let z = r.array(Double.self, n)
            let k = r.array(Double.self, n)
            let v = Double(r.next())
            _ = n
            return flatten(try phaseCompositions(z: z, k: k, v: v))
        case ("phase_compositions", true):
            let n = Int(r.next())
            let z = r.array(Float.self, n)
            let k = r.array(Float.self, n)
            let v = Float(r.next())
            _ = n
            return flatten(try phaseCompositions(z: z, k: k, v: v))
        case ("tangent_plane_distance", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            let w = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            _ = n
            return flatten(try tangentPlaneDistance(mixture: mixture, z: z, w: w, t: t, p: p))
        case ("tangent_plane_distance", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            let w = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            _ = n
            return flatten(try tangentPlaneDistance(mixture: mixture, z: z, w: w, t: t, p: p))
        case ("stability_test", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            _ = n
            return flatten(try stabilityTest(mixture: mixture, z: z, t: t, p: p))
        case ("stability_test", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            _ = n
            return flatten(try stabilityTest(mixture: mixture, z: z, t: t, p: p))
        case ("pt_flash", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            _ = n
            return flatten(try ptFlash(mixture: mixture, z: z, t: t, p: p))
        case ("pt_flash", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            _ = n
            return flatten(try ptFlash(mixture: mixture, z: z, t: t, p: p))
        case ("pt_flash_stable", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            _ = n
            return flatten(try ptFlashStable(mixture: mixture, z: z, t: t, p: p))
        case ("pt_flash_stable", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            _ = n
            return flatten(try ptFlashStable(mixture: mixture, z: z, t: t, p: p))
        case ("mixture_pressure_alpha", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let forms = r.array(Double.self, n)
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let v = Double(r.next())
            _ = n
            return flatten(try mixturePressureAlpha(mixture: mixture, forms: forms, x: x, t: t, v: v))
        case ("mixture_pressure_alpha", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let forms = r.array(Float.self, n)
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let v = Float(r.next())
            _ = n
            return flatten(try mixturePressureAlpha(mixture: mixture, forms: forms, x: x, t: t, v: v))
        case ("mixture_z_alpha", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let forms = r.array(Double.self, n)
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            let phase = try Phase(code: Int32(r.next()))
            _ = n
            return flatten(try mixtureZAlpha(mixture: mixture, forms: forms, x: x, t: t, p: p, phase: phase))
        case ("mixture_z_alpha", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let forms = r.array(Float.self, n)
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            let phase = try Phase(code: Int32(r.next()))
            _ = n
            return flatten(try mixtureZAlpha(mixture: mixture, forms: forms, x: x, t: t, p: p, phase: phase))
        case ("mixture_ln_phi_alpha", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let forms = r.array(Double.self, n)
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            let phase = try Phase(code: Int32(r.next()))
            _ = n
            return flatten(try mixtureLnPhiAlpha(mixture: mixture, forms: forms, x: x, t: t, p: p, phase: phase))
        case ("mixture_ln_phi_alpha", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let forms = r.array(Float.self, n)
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            let phase = try Phase(code: Int32(r.next()))
            _ = n
            return flatten(try mixtureLnPhiAlpha(mixture: mixture, forms: forms, x: x, t: t, p: p, phase: phase))
        case ("mixture_check", false):
            let mixture = try r.mixture()
            let n = mixture.count
            _ = n
            return flatten(try mixtureCheck(mixture: mixture))
        case ("mixture_check", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            _ = n
            return flatten(try mixtureCheck(mixture: mixture))
        case ("mixture_params", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            _ = n
            return flatten(try mixtureParams(mixture: mixture, x: x, t: t))
        case ("mixture_params", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            _ = n
            return flatten(try mixtureParams(mixture: mixture, x: x, t: t))
        case ("z_roots", false):
            let family = try Family(code: Int32(r.next()))
            let a = Double(r.next())
            let b = Double(r.next())
            return flatten(try zRoots(family: family, a: a, b: b))
        case ("z_roots", true):
            let family = try Family(code: Int32(r.next()))
            let a = Float(r.next())
            let b = Float(r.next())
            return flatten(try zRoots(family: family, a: a, b: b))
        case ("z_phase", false):
            let family = try Family(code: Int32(r.next()))
            let a = Double(r.next())
            let b = Double(r.next())
            let phase = try Phase(code: Int32(r.next()))
            return flatten(try zPhase(family: family, a: a, b: b, phase: phase))
        case ("z_phase", true):
            let family = try Family(code: Int32(r.next()))
            let a = Float(r.next())
            let b = Float(r.next())
            let phase = try Phase(code: Int32(r.next()))
            return flatten(try zPhase(family: family, a: a, b: b, phase: phase))
        case ("rachford_rice", false):
            let n = Int(r.next())
            let z = r.array(Double.self, n)
            let k = r.array(Double.self, n)
            _ = n
            return flatten(try rachfordRice(z: z, k: k))
        case ("rachford_rice", true):
            let n = Int(r.next())
            let z = r.array(Float.self, n)
            let k = r.array(Float.self, n)
            _ = n
            return flatten(try rachfordRice(z: z, k: k))
        case ("omega_a", false):
            let family = try Family(code: Int32(r.next()))
            return flatten(try omegaA(family: family))
        case ("omega_a", true):
            let family = try Family(code: Int32(r.next()))
            return flatten(try omegaA(family: family))
        case ("omega_b", false):
            let family = try Family(code: Int32(r.next()))
            return flatten(try omegaB(family: family))
        case ("omega_b", true):
            let family = try Family(code: Int32(r.next()))
            return flatten(try omegaB(family: family))
        case ("m_factor", false):
            let family = try Family(code: Int32(r.next()))
            let omega = Double(r.next())
            return flatten(try mFactor(family: family, omega: omega))
        case ("m_factor", true):
            let family = try Family(code: Int32(r.next()))
            let omega = Float(r.next())
            return flatten(try mFactor(family: family, omega: omega))
        case ("alpha", false):
            let family = try Family(code: Int32(r.next()))
            let omega = Double(r.next())
            let tr = Double(r.next())
            return flatten(try alpha(family: family, omega: omega, tr: tr))
        case ("alpha", true):
            let family = try Family(code: Int32(r.next()))
            let omega = Float(r.next())
            let tr = Float(r.next())
            return flatten(try alpha(family: family, omega: omega, tr: tr))
        case ("pure_a", false):
            let family = try Family(code: Int32(r.next()))
            let comp = r.component()
            let t = Double(r.next())
            return flatten(try pureA(family: family, comp: comp, t: t))
        case ("pure_a", true):
            let family = try Family(code: Int32(r.next()))
            let comp = r.componentF32()
            let t = Float(r.next())
            return flatten(try pureA(family: family, comp: comp, t: t))
        case ("pure_da_dt", false):
            let family = try Family(code: Int32(r.next()))
            let comp = r.component()
            let t = Double(r.next())
            return flatten(try pureDaDt(family: family, comp: comp, t: t))
        case ("pure_da_dt", true):
            let family = try Family(code: Int32(r.next()))
            let comp = r.componentF32()
            let t = Float(r.next())
            return flatten(try pureDaDt(family: family, comp: comp, t: t))
        case ("pure_b", false):
            let family = try Family(code: Int32(r.next()))
            let comp = r.component()
            return flatten(try pureB(family: family, comp: comp))
        case ("pure_b", true):
            let family = try Family(code: Int32(r.next()))
            let comp = r.componentF32()
            return flatten(try pureB(family: family, comp: comp))
        case ("wilson_k", false):
            let comp = r.component()
            let t = Double(r.next())
            let p = Double(r.next())
            return flatten(try wilsonK(comp: comp, t: t, p: p))
        case ("wilson_k", true):
            let comp = r.componentF32()
            let t = Float(r.next())
            let p = Float(r.next())
            return flatten(try wilsonK(comp: comp, t: t, p: p))
        case ("wilson_ln_k", false):
            let comp = r.component()
            let t = Double(r.next())
            let p = Double(r.next())
            return flatten(try wilsonLnK(comp: comp, t: t, p: p))
        case ("wilson_ln_k", true):
            let comp = r.componentF32()
            let t = Float(r.next())
            let p = Float(r.next())
            return flatten(try wilsonLnK(comp: comp, t: t, p: p))
        case ("wilson_pressure", false):
            let comp = r.component()
            let t = Double(r.next())
            return flatten(try wilsonPressure(comp: comp, t: t))
        case ("wilson_pressure", true):
            let comp = r.componentF32()
            let t = Float(r.next())
            return flatten(try wilsonPressure(comp: comp, t: t))
        case ("translated_volume", false):
            let n = Int(r.next())
            let x = r.array(Double.self, n)
            let c = r.array(Double.self, n)
            let v = Double(r.next())
            _ = n
            return flatten(try translatedVolume(x: x, c: c, v: v))
        case ("translated_volume", true):
            let n = Int(r.next())
            let x = r.array(Float.self, n)
            let c = r.array(Float.self, n)
            let v = Float(r.next())
            _ = n
            return flatten(try translatedVolume(x: x, c: c, v: v))
        case ("ln_phi_shift", false):
            let c = Double(r.next())
            let t = Double(r.next())
            let p = Double(r.next())
            return flatten(try lnPhiShift(c: c, t: t, p: p))
        case ("ln_phi_shift", true):
            let c = Float(r.next())
            let t = Float(r.next())
            let p = Float(r.next())
            return flatten(try lnPhiShift(c: c, t: t, p: p))
        case ("mixture_d2a_dt2", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            _ = n
            return flatten(try mixtureD2aDt2(mixture: mixture, x: x, t: t))
        case ("mixture_d2a_dt2", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            _ = n
            return flatten(try mixtureD2aDt2(mixture: mixture, x: x, t: t))
        case ("wilson_bubble_pressure", false):
            let n = Int(r.next())
            let comps = try r.components()
            let n = comps.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            _ = n
            return flatten(try wilsonBubblePressure(comps: comps, x: x, t: t))
        case ("wilson_bubble_pressure", true):
            let n = Int(r.next())
            let comps = try r.componentsF32()
            let n = comps.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            _ = n
            return flatten(try wilsonBubblePressure(comps: comps, x: x, t: t))
        case ("wilson_dew_pressure", false):
            let n = Int(r.next())
            let comps = try r.components()
            let n = comps.count
            let y = r.array(Double.self, n)
            let t = Double(r.next())
            _ = n
            return flatten(try wilsonDewPressure(comps: comps, y: y, t: t))
        case ("wilson_dew_pressure", true):
            let n = Int(r.next())
            let comps = try r.componentsF32()
            let n = comps.count
            let y = r.array(Float.self, n)
            let t = Float(r.next())
            _ = n
            return flatten(try wilsonDewPressure(comps: comps, y: y, t: t))
        case ("wilson_bubble_temperature", false):
            let n = Int(r.next())
            let comps = try r.components()
            let n = comps.count
            let x = r.array(Double.self, n)
            let p = Double(r.next())
            _ = n
            return flatten(try wilsonBubbleTemperature(comps: comps, x: x, p: p))
        case ("wilson_bubble_temperature", true):
            let n = Int(r.next())
            let comps = try r.componentsF32()
            let n = comps.count
            let x = r.array(Float.self, n)
            let p = Float(r.next())
            _ = n
            return flatten(try wilsonBubbleTemperature(comps: comps, x: x, p: p))
        case ("wilson_dew_temperature", false):
            let n = Int(r.next())
            let comps = try r.components()
            let n = comps.count
            let y = r.array(Double.self, n)
            let p = Double(r.next())
            _ = n
            return flatten(try wilsonDewTemperature(comps: comps, y: y, p: p))
        case ("wilson_dew_temperature", true):
            let n = Int(r.next())
            let comps = try r.componentsF32()
            let n = comps.count
            let y = r.array(Float.self, n)
            let p = Float(r.next())
            _ = n
            return flatten(try wilsonDewTemperature(comps: comps, y: y, p: p))
        case ("wilson_vapor_fraction", false):
            let n = Int(r.next())
            let comps = try r.components()
            let n = comps.count
            let z = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            _ = n
            return flatten(try wilsonVaporFraction(comps: comps, z: z, t: t, p: p))
        case ("wilson_vapor_fraction", true):
            let n = Int(r.next())
            let comps = try r.componentsF32()
            let n = comps.count
            let z = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            _ = n
            return flatten(try wilsonVaporFraction(comps: comps, z: z, t: t, p: p))
        case ("wilson_flash", false):
            let n = Int(r.next())
            let comps = try r.components()
            let n = comps.count
            let z = r.array(Double.self, n)
            let t = Double(r.next())
            let p = Double(r.next())
            _ = n
            return flatten(try wilsonFlash(comps: comps, z: z, t: t, p: p))
        case ("wilson_flash", true):
            let n = Int(r.next())
            let comps = try r.componentsF32()
            let n = comps.count
            let z = r.array(Float.self, n)
            let t = Float(r.next())
            let p = Float(r.next())
            _ = n
            return flatten(try wilsonFlash(comps: comps, z: z, t: t, p: p))
        case ("saturation_pressure", false):
            let family = try Family(code: Int32(r.next()))
            let comp = r.component()
            let t = Double(r.next())
            return flatten(try saturationPressure(family: family, comp: comp, t: t))
        case ("saturation_pressure", true):
            let family = try Family(code: Int32(r.next()))
            let comp = r.componentF32()
            let t = Float(r.next())
            return flatten(try saturationPressure(family: family, comp: comp, t: t))
        case ("saturation_z", false):
            let family = try Family(code: Int32(r.next()))
            let comp = r.component()
            let t = Double(r.next())
            return flatten(try saturationZ(family: family, comp: comp, t: t))
        case ("saturation_z", true):
            let family = try Family(code: Int32(r.next()))
            let comp = r.componentF32()
            let t = Float(r.next())
            return flatten(try saturationZ(family: family, comp: comp, t: t))
        case ("saturation_temperature", false):
            let family = try Family(code: Int32(r.next()))
            let comp = r.component()
            let p = Double(r.next())
            return flatten(try saturationTemperature(family: family, comp: comp, p: p))
        case ("saturation_temperature", true):
            let family = try Family(code: Int32(r.next()))
            let comp = r.componentF32()
            let p = Float(r.next())
            return flatten(try saturationTemperature(family: family, comp: comp, p: p))
        case ("bubble_pressure", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let x = r.array(Double.self, n)
            let t = Double(r.next())
            _ = n
            return flatten(try bubblePressure(mixture: mixture, x: x, t: t))
        case ("bubble_pressure", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let x = r.array(Float.self, n)
            let t = Float(r.next())
            _ = n
            return flatten(try bubblePressure(mixture: mixture, x: x, t: t))
        case ("dew_pressure", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let y = r.array(Double.self, n)
            let t = Double(r.next())
            _ = n
            return flatten(try dewPressure(mixture: mixture, y: y, t: t))
        case ("dew_pressure", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let y = r.array(Float.self, n)
            let t = Float(r.next())
            _ = n
            return flatten(try dewPressure(mixture: mixture, y: y, t: t))
        case ("ph_flash", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            let coefficients = r.array(Double.self, n)
            let reference = r.array(Double.self, n)
            let p = Double(r.next())
            let target = Double(r.next())
            let tMin = Double(r.next())
            let tMax = Double(r.next())
            _ = n
            return flatten(try phFlash(mixture: mixture, z: z, coefficients: coefficients, reference: reference, p: p, target: target, tMin: tMin, tMax: tMax))
        case ("ph_flash", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            let coefficients = r.array(Float.self, n)
            let reference = r.array(Float.self, n)
            let p = Float(r.next())
            let target = Float(r.next())
            let tMin = Float(r.next())
            let tMax = Float(r.next())
            _ = n
            return flatten(try phFlash(mixture: mixture, z: z, coefficients: coefficients, reference: reference, p: p, target: target, tMin: tMin, tMax: tMax))
        case ("ps_flash", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            let coefficients = r.array(Double.self, n)
            let reference = r.array(Double.self, n)
            let p = Double(r.next())
            let target = Double(r.next())
            let tMin = Double(r.next())
            let tMax = Double(r.next())
            _ = n
            return flatten(try psFlash(mixture: mixture, z: z, coefficients: coefficients, reference: reference, p: p, target: target, tMin: tMin, tMax: tMax))
        case ("ps_flash", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            let coefficients = r.array(Float.self, n)
            let reference = r.array(Float.self, n)
            let p = Float(r.next())
            let target = Float(r.next())
            let tMin = Float(r.next())
            let tMax = Float(r.next())
            _ = n
            return flatten(try psFlash(mixture: mixture, z: z, coefficients: coefficients, reference: reference, p: p, target: target, tMin: tMin, tMax: tMax))
        case ("critical_point", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            _ = n
            return flatten(try criticalPoint(mixture: mixture, z: z))
        case ("critical_point", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            _ = n
            return flatten(try criticalPoint(mixture: mixture, z: z))
        case ("critical_point_from", false):
            let mixture = try r.mixture()
            let n = mixture.count
            let z = r.array(Double.self, n)
            let tGuess = Double(r.next())
            let vGuess = Double(r.next())
            _ = n
            return flatten(try criticalPointFrom(mixture: mixture, z: z, tGuess: tGuess, vGuess: vGuess))
        case ("critical_point_from", true):
            let mixture = try r.mixtureF32()
            let n = mixture.count
            let z = r.array(Float.self, n)
            let tGuess = Float(r.next())
            let vGuess = Float(r.next())
            _ = n
            return flatten(try criticalPointFrom(mixture: mixture, z: z, tGuess: tGuess, vGuess: vGuess))
        default: return nil
        }
    }
}
