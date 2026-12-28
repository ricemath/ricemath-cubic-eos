// DO NOT EDIT. This file is written by tools/gen_swift.py from the C headers.
// Change the headers or the tool, then run the tool again.
// It is a thin layer: no calculation of its own.

import CRiceMathCubicEos

/// The model family.
public enum Family: Int32, Sendable, CaseIterable {
    case vanDerWaals = 0, srk = 1, pr = 2, pr78 = 3
}

/// The phase that a call must give.
public enum Phase: Int32, Sendable, CaseIterable {
    case liquid = 0, vapor = 1, stable = 2
}

/// The phase that a flash found.
public enum FlashPhase: Int32, Sendable {
    case liquid = 0, vapor = 1, twoPhase = 2, single = 3, unknown = -1

    /// Make a phase from a code of the C library.
    public init(code: Int32) {
        self = FlashPhase(rawValue: code) ?? .unknown
    }
}

/// The kind of an error.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1, noValue = 2, noConvergence = 3, nullPointer = 4, panic = 5
    case unknownError = 6, badStdDev = 7, badCorrelation = 8, unavailable = 9

    /// Make a kind from a status code.
    public init(status: Int32) {
        self = ErrorKind(rawValue: rm_cubiceos_error_kind(status)) ?? .unknownError
    }
}

/// An error of the C library.
public struct CubicEosError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library.
    public let status: Int32
    /// The position of the argument in the call, from zero, or nil.
    public let position: Int?
    /// The name of the input that the library rejects, or an empty text.
    public let field: String
    /// The reason in words.
    public let reason: String

    public var description: String {
        let name = String(cString: rm_cubiceos_error_kind_name(status))
        return "\(name): \(field) \(reason)"
    }
}

/// A note about a result with a standard deviation.
public enum Note: Sendable, Equatable {
    case normal
    case nearLimit(input: Int?)
    case unavailable(input: Int?)
    case other(code: Int32)

    /// Make a note from a code of the C library.
    public init(code: Int32) {
        let input: Int? = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
        switch code & 255 {
        case 0: self = .normal
        case Int32(RM_CUBICEOS_NOTE_NEAR_LIMIT): self = .nearLimit(input: input)
        case Int32(RM_CUBICEOS_NOTE_UNAVAILABLE): self = .unavailable(input: input)
        default: self = .other(code: code)
        }
    }

    /// The note in words.
    public var text: String {
        switch self {
        case .normal: return String(cString: rm_cubiceos_note_text(0))
        case .nearLimit(let input): return noteText(RM_CUBICEOS_NOTE_NEAR_LIMIT, input)
        case .unavailable(let input): return noteText(RM_CUBICEOS_NOTE_UNAVAILABLE, input)
        case .other(let code): return String(cString: rm_cubiceos_note_text(code))
        }
    }
}

func noteText(_ kind: Int32, _ input: Int?) -> String {
    String(cString: rm_cubiceos_note_text(kind + 256 * Int32((input ?? -1) + 1)))
}

/// The version of the C library.
public func libraryVersion() -> String {
    String(cString: rm_cubiceos_version())
}

/// The largest number of components of a mixture.
public let maxComponents = Int(RM_CUBICEOS_MAX_COMPONENTS)

/// The gas constant in J/(mol K).
public let gasConstant: Double = RM_CUBICEOS_GAS_CONSTANT

func checkStatus(_ status: Int32, _ detail: rm_cubiceos_error_detail) throws {
    if status == 0 { return }
    var copy = detail
    let field = withUnsafePointer(to: &copy.field) {
        $0.withMemoryRebound(to: CChar.self, capacity: 32) { String(cString: $0) }
    }
    let reason = withUnsafePointer(to: &copy.reason) {
        $0.withMemoryRebound(to: CChar.self, capacity: 128) { String(cString: $0) }
    }
    let place = Int(status >> 8) - 1
    throw CubicEosError(kind: ErrorKind(status: status), status: status,
                        position: place >= 0 ? place : nil, field: field, reason: reason)
}

/// One component: critical temperature in K, critical pressure in Pa, acentric factor.
public struct Component: Sendable, Equatable {
    public var tc: Double
    public var pc: Double
    public var omega: Double

    public init(tc: Double, pc: Double, omega: Double) {
        self.tc = tc
        self.pc = pc
        self.omega = omega
    }

    var c: rm_cubiceos_component { rm_cubiceos_component(tc: tc, pc: pc, omega: omega) }
}

/// A mixture: a family, its components and the interaction parameters, n by n, row by row.
public struct Mixture: Sendable, Equatable {
    public var family: Family
    public var comps: [Component]
    public var kij: [Double]

    public init(family: Family, comps: [Component], kij: [Double] = []) {
        self.family = family
        self.comps = comps
        self.kij = kij
    }

    func withC<R>(_ body: (UnsafePointer<rm_cubiceos_mixture>) throws -> R) rethrows -> R {
        let cComps = comps.isEmpty ? [Component(tc: 0, pc: 0, omega: 0).c] : comps.map { $0.c }
        return try cComps.withUnsafeBufferPointer { cp in
            try kij.withUnsafeBufferPointer { kp in
                let mix = rm_cubiceos_mixture(comps: cp.baseAddress, comps_len: comps.count,
                                                 kij: kp.baseAddress, kij_len: kij.count,
                                                 family: family.rawValue)
                return try withUnsafePointer(to: mix) { try body($0) }
            }
        }
    }
}

/// A number with a standard deviation. The standard deviation is zero for an exact number.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A component with measured numbers.
public struct MeasuredComponent: Sendable, Equatable {
    public var tc: Measured
    public var pc: Measured
    public var omega: Measured

    public init(tc: Measured, pc: Measured, omega: Measured) {
        self.tc = tc
        self.pc = pc
        self.omega = omega
    }

    var c: rm_cubiceos_component_u {
        rm_cubiceos_component_u(tc: tc.c, pc: pc.c, omega: omega.c)
    }
}

/// A result with a standard deviation, a note and the gradient with respect to the inputs.
public struct Uncertain: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note
    public let gradient: [Double]

    public init(value: Double, stdDev: Double, note: Note, gradient: [Double] = []) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }

    init(c: rm_measured_out) {
        self.init(value: c.value, stdDev: c.std_dev, note: Note(code: c.note))
    }

    /// True when the output has a value.
    public var isAvailable: Bool {
        if case .unavailable = note { return false }
        return !value.isNaN
    }
}

extension MixParams {
    var c: rm_cubiceos_mix_params { rm_cubiceos_mix_params(a: a, b: b, da_dt: daDt) }
}

/// The result type `MixParams`.
public struct MixParams: Sendable, Equatable {
    public let a: Double
    public let b: Double
    public let daDt: Double
    public init(a: Double, b: Double, daDt: Double) {
        self.a = a
        self.b = b
        self.daDt = daDt
    }
}

/// The result type `Reduced`.
public struct Reduced: Sendable, Equatable {
    public let a: Double
    public let b: Double
    public init(a: Double, b: Double) {
        self.a = a
        self.b = b
    }
}

/// The result type `Roots`.
public struct Roots: Sendable, Equatable {
    public let count: Int
    public let z: [Double]
    public init(count: Int, z: [Double]) {
        self.count = count
        self.z = z
    }
}

/// The result type `Flash`.
public struct Flash: Sendable, Equatable {
    public let v: Double
    public let zLiquid: Double
    public let zVapor: Double
    public let phase: FlashPhase
    public let iterations: Int
    public let x: [Double]
    public let y: [Double]
    public init(v: Double, zLiquid: Double, zVapor: Double, phase: FlashPhase, iterations: Int, x: [Double], y: [Double]) {
        self.v = v
        self.zLiquid = zLiquid
        self.zVapor = zVapor
        self.phase = phase
        self.iterations = iterations
        self.x = x
        self.y = y
    }
}

/// The result type `PhaseCompositions`.
public struct PhaseCompositions: Sendable, Equatable {
    public let x: [Double]
    public let y: [Double]
    public init(x: [Double], y: [Double]) {
        self.x = x
        self.y = y
    }
}

/// The result type `Stability`.
public struct Stability: Sendable, Equatable {
    public let tm: Double
    public let w: [Double]
    public init(tm: Double, w: [Double]) {
        self.tm = tm
        self.w = w
    }
}

/// The result type `VaporFraction`.
public struct VaporFraction: Sendable, Equatable {
    public let vaporFraction: Double
    public let k: [Double]
    public init(vaporFraction: Double, k: [Double]) {
        self.vaporFraction = vaporFraction
        self.k = k
    }
}

/// The result type `WilsonFlash`.
public struct WilsonFlash: Sendable, Equatable {
    public let vaporFraction: Double
    public let k: [Double]
    public let x: [Double]
    public let y: [Double]
    public init(vaporFraction: Double, k: [Double], x: [Double], y: [Double]) {
        self.vaporFraction = vaporFraction
        self.k = k
        self.x = x
        self.y = y
    }
}

/// The result type `BubblePressure`.
public struct BubblePressure: Sendable, Equatable {
    public let pressure: Double
    public let y: [Double]
    public init(pressure: Double, y: [Double]) {
        self.pressure = pressure
        self.y = y
    }
}

/// The result type `DewPressure`.
public struct DewPressure: Sendable, Equatable {
    public let pressure: Double
    public let x: [Double]
    public init(pressure: Double, x: [Double]) {
        self.pressure = pressure
        self.x = x
    }
}

/// The result type `EnergyFlash`.
public struct EnergyFlash: Sendable, Equatable {
    public let t: Double
    public let flash: Flash
    public init(t: Double, flash: Flash) {
        self.t = t
        self.flash = flash
    }
}

/// The result type `CriticalPoint`.
public struct CriticalPoint: Sendable, Equatable {
    public let t: Double
    public let p: Double
    public let v: Double
    public init(t: Double, p: Double, v: Double) {
        self.t = t
        self.p = p
        self.v = v
    }
}

/// One component: critical temperature in K, critical pressure in Pa, acentric factor.
public struct ComponentF32: Sendable, Equatable {
    public var tc: Float
    public var pc: Float
    public var omega: Float

    public init(tc: Float, pc: Float, omega: Float) {
        self.tc = tc
        self.pc = pc
        self.omega = omega
    }

    var c: rm_cubiceos_component_f32 { rm_cubiceos_component_f32(tc: tc, pc: pc, omega: omega) }
}

/// A mixture: a family, its components and the interaction parameters, n by n, row by row.
public struct MixtureF32: Sendable, Equatable {
    public var family: Family
    public var comps: [ComponentF32]
    public var kij: [Float]

    public init(family: Family, comps: [ComponentF32], kij: [Float] = []) {
        self.family = family
        self.comps = comps
        self.kij = kij
    }

    func withC<R>(_ body: (UnsafePointer<rm_cubiceos_mixture_f32>) throws -> R) rethrows -> R {
        let cComps = comps.isEmpty ? [ComponentF32(tc: 0, pc: 0, omega: 0).c] : comps.map { $0.c }
        return try cComps.withUnsafeBufferPointer { cp in
            try kij.withUnsafeBufferPointer { kp in
                let mix = rm_cubiceos_mixture_f32(comps: cp.baseAddress, comps_len: comps.count,
                                                 kij: kp.baseAddress, kij_len: kij.count,
                                                 family: family.rawValue)
                return try withUnsafePointer(to: mix) { try body($0) }
            }
        }
    }
}

/// A number with a standard deviation. The standard deviation is zero for an exact number.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A component with measured numbers.
public struct MeasuredComponentF32: Sendable, Equatable {
    public var tc: MeasuredF32
    public var pc: MeasuredF32
    public var omega: MeasuredF32

    public init(tc: MeasuredF32, pc: MeasuredF32, omega: MeasuredF32) {
        self.tc = tc
        self.pc = pc
        self.omega = omega
    }

    var c: rm_cubiceos_component_f32_u {
        rm_cubiceos_component_f32_u(tc: tc.c, pc: pc.c, omega: omega.c)
    }
}

/// A result with a standard deviation, a note and the gradient with respect to the inputs.
public struct UncertainF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Note
    public let gradient: [Float]

    public init(value: Float, stdDev: Float, note: Note, gradient: [Float] = []) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }

    init(c: rm_measured_out_f32) {
        self.init(value: c.value, stdDev: c.std_dev, note: Note(code: c.note))
    }

    /// True when the output has a value.
    public var isAvailable: Bool {
        if case .unavailable = note { return false }
        return !value.isNaN
    }
}

extension MixParamsF32 {
    var c: rm_cubiceos_mix_params_f32 { rm_cubiceos_mix_params_f32(a: a, b: b, da_dt: daDt) }
}

/// The result type `MixParamsF32`.
public struct MixParamsF32: Sendable, Equatable {
    public let a: Float
    public let b: Float
    public let daDt: Float
    public init(a: Float, b: Float, daDt: Float) {
        self.a = a
        self.b = b
        self.daDt = daDt
    }
}

/// The result type `ReducedF32`.
public struct ReducedF32: Sendable, Equatable {
    public let a: Float
    public let b: Float
    public init(a: Float, b: Float) {
        self.a = a
        self.b = b
    }
}

/// The result type `RootsF32`.
public struct RootsF32: Sendable, Equatable {
    public let count: Int
    public let z: [Float]
    public init(count: Int, z: [Float]) {
        self.count = count
        self.z = z
    }
}

/// The result type `FlashF32`.
public struct FlashF32: Sendable, Equatable {
    public let v: Float
    public let zLiquid: Float
    public let zVapor: Float
    public let phase: FlashPhase
    public let iterations: Int
    public let x: [Float]
    public let y: [Float]
    public init(v: Float, zLiquid: Float, zVapor: Float, phase: FlashPhase, iterations: Int, x: [Float], y: [Float]) {
        self.v = v
        self.zLiquid = zLiquid
        self.zVapor = zVapor
        self.phase = phase
        self.iterations = iterations
        self.x = x
        self.y = y
    }
}

/// The result type `PhaseCompositionsF32`.
public struct PhaseCompositionsF32: Sendable, Equatable {
    public let x: [Float]
    public let y: [Float]
    public init(x: [Float], y: [Float]) {
        self.x = x
        self.y = y
    }
}

/// The result type `StabilityF32`.
public struct StabilityF32: Sendable, Equatable {
    public let tm: Float
    public let w: [Float]
    public init(tm: Float, w: [Float]) {
        self.tm = tm
        self.w = w
    }
}

/// The result type `VaporFractionF32`.
public struct VaporFractionF32: Sendable, Equatable {
    public let vaporFraction: Float
    public let k: [Float]
    public init(vaporFraction: Float, k: [Float]) {
        self.vaporFraction = vaporFraction
        self.k = k
    }
}

/// The result type `WilsonFlashF32`.
public struct WilsonFlashF32: Sendable, Equatable {
    public let vaporFraction: Float
    public let k: [Float]
    public let x: [Float]
    public let y: [Float]
    public init(vaporFraction: Float, k: [Float], x: [Float], y: [Float]) {
        self.vaporFraction = vaporFraction
        self.k = k
        self.x = x
        self.y = y
    }
}

/// The result type `BubblePressureF32`.
public struct BubblePressureF32: Sendable, Equatable {
    public let pressure: Float
    public let y: [Float]
    public init(pressure: Float, y: [Float]) {
        self.pressure = pressure
        self.y = y
    }
}

/// The result type `DewPressureF32`.
public struct DewPressureF32: Sendable, Equatable {
    public let pressure: Float
    public let x: [Float]
    public init(pressure: Float, x: [Float]) {
        self.pressure = pressure
        self.x = x
    }
}

/// The result type `EnergyFlashF32`.
public struct EnergyFlashF32: Sendable, Equatable {
    public let t: Float
    public let flash: FlashF32
    public init(t: Float, flash: FlashF32) {
        self.t = t
        self.flash = flash
    }
}

/// The result type `CriticalPointF32`.
public struct CriticalPointF32: Sendable, Equatable {
    public let t: Float
    public let p: Float
    public let v: Float
    public init(t: Float, p: Float, v: Float) {
        self.t = t
        self.p = p
        self.v = v
    }
}
