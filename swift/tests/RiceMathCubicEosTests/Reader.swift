import Foundation
import RiceMathCubicEos

struct ReplayError: Error, CustomStringConvertible {
    let description: String
}

protocol Flat {
    var flat: [Double] { get }
}

func flatten(_ value: Double) -> [Double] { [value] }
func flatten(_ value: Float) -> [Double] { [Double(value)] }
func flatten(_ value: [Double]) -> [Double] { value }
func flatten(_ value: [Float]) -> [Double] { value.map { Double($0) } }
func flatten(_ value: Void) -> [Double] { [] }
func flatten<T: Flat>(_ value: T) -> [Double] { value.flat }

/// Reads the numbers of one replay row, in the order that the Java replay reads them.
struct Reader {
    var values: [Double]
    var position = 0

    init(values: [Double]) {
        self.values = values
    }

    mutating func next() -> Double {
        defer { position += 1 }
        return position < values.count ? values[position] : 0
    }

    mutating func array<T: BinaryFloatingPoint>(_ type: T.Type, _ count: Int) -> [T] {
        (0..<count).map { _ in T(next()) }
    }

    mutating func enumValue<E: RawRepresentable>(_ type: E.Type) throws -> E where E.RawValue == Int32 {
        let code = Int32(next())
        guard let value = E(rawValue: code) else { throw ReplayError(description: "bad code \(code)") }
        return value
    }

    mutating func component() -> Component {
        let tc = next(), pc = next(), omega = next()
        return Component(tc: tc, pc: pc, omega: omega)
    }

    mutating func componentF32() -> ComponentF32 {
        let tc = next(), pc = next(), omega = next()
        return ComponentF32(tc: Float(tc), pc: Float(pc), omega: Float(omega))
    }

    mutating func components() throws -> [Component] {
        let count = Int(next())
        return (0..<count).map { _ in component() }
    }

    mutating func componentsF32() throws -> [ComponentF32] {
        let count = Int(next())
        return (0..<count).map { _ in componentF32() }
    }

    mutating func mixture() throws -> Mixture {
        let family = try enumValue(Family.self)
        let comps = try components()
        let kij = array(Double.self, Int(next()))
        return Mixture(family: family, comps: comps, kij: kij)
    }

    mutating func mixtureF32() throws -> MixtureF32 {
        let family = try enumValue(Family.self)
        let comps = try componentsF32()
        let kij = array(Float.self, Int(next()))
        return MixtureF32(family: family, comps: comps, kij: kij)
    }
}

/// The arguments that are not numbers with a standard deviation, for the uncertain replay.
struct UncertainArgs {
    var family: Family
    var form: Int32
    var f1: Double
    var f2: Double
    var f3: Double
    var phase: Phase
    var value: [Double]
    var stdDev: [Double]
}
