// DO NOT EDIT. This file is written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.
// It is a thin layer: no calculation of its own.

import RiceMathCubicEos

extension MixParams: Flat {
    var flat: [Double] { [Double(a)] + [Double(b)] + [Double(daDt)] }
}

extension Reduced: Flat {
    var flat: [Double] { [Double(a)] + [Double(b)] }
}

extension Roots: Flat {
    var flat: [Double] { [Double(count)] + (z + [Double](repeating: 0, count: 3)).prefix(3).map { Double($0) } }
}

extension Flash: Flat {
    var flat: [Double] { [Double(phase.rawValue), Double(v), Double(zLiquid), Double(zVapor), Double(iterations)] + x.map { Double($0) } + y.map { Double($0) } }
}

extension PhaseCompositions: Flat {
    var flat: [Double] { x.map { Double($0) } + y.map { Double($0) } }
}

extension Stability: Flat {
    var flat: [Double] { [Double(tm)] + w.map { Double($0) } }
}

extension VaporFraction: Flat {
    var flat: [Double] { [Double(vaporFraction)] }
}

extension WilsonFlash: Flat {
    var flat: [Double] { [Double(vaporFraction)] + x.map { Double($0) } + y.map { Double($0) } }
}

extension BubblePressure: Flat {
    var flat: [Double] { [Double(pressure)] + y.map { Double($0) } }
}

extension DewPressure: Flat {
    var flat: [Double] { [Double(pressure)] + x.map { Double($0) } }
}

extension EnergyFlash: Flat {
    var flat: [Double] { [Double(t)] + flash.flat }
}

extension CriticalPoint: Flat {
    var flat: [Double] { [Double(t)] + [Double(p)] + [Double(v)] }
}

extension MixParamsF32: Flat {
    var flat: [Double] { [Double(a)] + [Double(b)] + [Double(daDt)] }
}

extension ReducedF32: Flat {
    var flat: [Double] { [Double(a)] + [Double(b)] }
}

extension RootsF32: Flat {
    var flat: [Double] { [Double(count)] + (z + [Float](repeating: 0, count: 3)).prefix(3).map { Double($0) } }
}

extension FlashF32: Flat {
    var flat: [Double] { [Double(phase.rawValue), Double(v), Double(zLiquid), Double(zVapor), Double(iterations)] + x.map { Double($0) } + y.map { Double($0) } }
}

extension PhaseCompositionsF32: Flat {
    var flat: [Double] { x.map { Double($0) } + y.map { Double($0) } }
}

extension StabilityF32: Flat {
    var flat: [Double] { [Double(tm)] + w.map { Double($0) } }
}

extension VaporFractionF32: Flat {
    var flat: [Double] { [Double(vaporFraction)] }
}

extension WilsonFlashF32: Flat {
    var flat: [Double] { [Double(vaporFraction)] + x.map { Double($0) } + y.map { Double($0) } }
}

extension BubblePressureF32: Flat {
    var flat: [Double] { [Double(pressure)] + y.map { Double($0) } }
}

extension DewPressureF32: Flat {
    var flat: [Double] { [Double(pressure)] + x.map { Double($0) } }
}

extension EnergyFlashF32: Flat {
    var flat: [Double] { [Double(t)] + flash.flat }
}

extension CriticalPointF32: Flat {
    var flat: [Double] { [Double(t)] + [Double(p)] + [Double(v)] }
}
