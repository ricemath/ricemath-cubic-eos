import Foundation
import XCTest
@testable import RiceMathCubicEos

struct SetupError: Error, CustomStringConvertible {
    let description: String
}

/// Read a variable that the gate sets. A missing variable is a failure.
func required(_ name: String) throws -> String {
    guard let value = ProcessInfo.processInfo.environment[name], !value.isEmpty else {
        throw SetupError(description: "the variable \(name) is not set")
    }
    return value
}

func readText(_ path: String) throws -> String {
    try String(contentsOfFile: path, encoding: .utf8)
}

func hexValues(_ text: String) -> [Double] {
    if text == "-" { return [] }
    return text.split(separator: ",").map { Double(bitPattern: UInt64($0, radix: 16) ?? 0) }
}

func decimalValues(_ text: String) -> [Double] {
    text.split(separator: ",").compactMap { Double($0) }
}

final class CubicEosTests: XCTestCase {
    let methane = Component(tc: 190.56, pc: 4.599e6, omega: 0.011)
    let ethane = Component(tc: 305.32, pc: 4.872e6, omega: 0.099)

    /// Every C function has a call in the wrapper or a line with a reason.
    func testCoverage() throws {
        let root = try required("RICEMATH_ROOT")
        var names: [String] = []
        for header in ["ricemath_cubiceos.h", "ricemath_cubic_eos_uncertain.h"] {
            let text = try readText("\(root)/capi/include/\(header)")
            let pattern = try NSRegularExpression(
                pattern: #"^(?:const )?(?:int32_t|char \*|const char \*)\s*(rm_cubiceos_\w+)\("#,
                options: [.anchorsMatchLines])
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                if let found = Range(match.range(at: 1), in: text) { names.append(String(text[found])) }
            }
        }
        XCTAssertFalse(names.isEmpty, "no function was found in the C headers")
        let folder = "\(root)/swift/Sources/RiceMathCubicEos"
        var source = ""
        for file in try FileManager.default.contentsOfDirectory(atPath: folder).sorted()
        where file.hasSuffix(".swift") {
            source += try readText("\(folder)/\(file)")
        }
        let listed = try readText("\(root)/swift/not-in-this-package.tsv")
            .split(separator: "\n").filter { !$0.hasPrefix("#") }
            .map { String($0.split(separator: "\t", maxSplits: 1)[0]) }
        var missing: [String] = []
        for name in names where !source.contains("\(name)(") && !listed.contains(name) {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "functions with no Swift call and no reason: \(missing)")
        for line in try readText("\(root)/swift/not-in-this-package.tsv").split(separator: "\n")
        where !line.hasPrefix("#") {
            XCTAssertEqual(line.split(separator: "\t").count, 2, "a line has no reason: \(line)")
        }
    }

    /// Replay the results of the Rust crate for every row of the test fixtures.
    func testReplay() throws {
        let root = try required("RICEMATH_ROOT")
        let rows = try readText(try required("RICEMATH_FIXTURE_RESULTS")).split(separator: "\n")
        let library = try readText("\(root)/wasm/src/lib.rs")
        let block = try XCTUnwrap(library.range(of: "FUNCTION_NAMES: [&CStr; "))
        let tail = library[block.upperBound...]
        let list = String(tail[..<(try XCTUnwrap(tail.range(of: "];"))).lowerBound])
        let pattern = try NSRegularExpression(pattern: #"c"(\w+)""#)
        let names = pattern.matches(in: list, range: NSRange(list.startIndex..., in: list)).compactMap {
            Range($0.range(at: 1), in: list).map { String(list[$0]) }
        }
        XCTAssertFalse(names.isEmpty, "no function names in wasm/src/lib.rs")
        var declared = -1, total = 0, replayed = 0, rejected = 0, bad = 0
        var noData: Set<String> = []
        var seen: Set<String> = []
        for line in rows {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if line.hasPrefix("END ") {
                declared = Int(line.dropFirst(4).trimmingCharacters(in: .whitespaces)) ?? -1
            }
            if f[0] != "R" { continue }
            total += 1
            let single = f[1] == "f32"
            let name = names[Int(f[2]) ?? 0]
            seen.insert(name)
            var reader = Reader(values: hexValues(f[4]))
            let want = hexValues(f[5])
            let status = Int32(f[6]) ?? 0
            let tolerance = single ? 1e-6 : 1e-12
            do {
                guard let got = try ReplayTable.call(name, single: single, &reader) else {
                    noData.insert(name)
                    continue
                }
                replayed += 1
                if status != 0 { bad += 1; print("\(f[3]): expected an error, got a result"); continue }
                var ok = got.count == want.count
                for (g, w) in zip(got, want) where ok {
                    ok = (g.isNaN && w.isNaN) || abs(g - w) <= tolerance * max(1.0, abs(w))
                }
                if !ok { bad += 1; print("\(f[3]) \(name): got \(got) want \(want)") }
            } catch let error as CubicEosError {
                replayed += 1
                if status != 0, error.kind.rawValue == status & 255 { rejected += 1 } else {
                    bad += 1
                    print("\(f[3]) \(name): \(error)")
                }
            }
        }
        for name in names.sorted() where noData.contains(name) || !seen.contains(name) {
            print("replay: no replay data for \(name): the fixture file has no row for it")
        }
        XCTAssertEqual(bad, 0)
        XCTAssertGreaterThan(replayed, 0)
        XCTAssertEqual(declared, total, "the number of rows is not the declared number")
        print("replay: \(replayed) of \(total) rows agree (\(rejected) rejected as in the fixtures)")
    }

    /// Replay the uncertainty reference table at the tolerances of the Java test.
    func testUncertainReplay() throws {
        let path = "\(try required("RICEMATH_ROOT"))/tests/data/uncertain_reference.tsv"
        var count = 0
        for line in try readText(path).split(separator: "\n") {
            if line.hasPrefix("#") || line.hasPrefix("function") { continue }
            let row = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let name = row[0]
            let family = try XCTUnwrap(Family(rawValue: Int32(row[1]) ?? -1))
            let phase = row[3] == "-" ? Phase.liquid : try XCTUnwrap(Phase(rawValue: Int32(row[3]) ?? -1))
            let xs = decimalValues(row[4])
            let value = Double(row[6]) ?? .nan
            let grad = decimalValues(row[7])
            let sd = xs.map { abs($0) * 1e-6 + 1e-12 }
            var code: Int32 = 0
            var f: [Double] = [0, 0, 0]
            if row[2].hasPrefix("twu") || row[2].hasPrefix("mc") {
                code = row[2].hasPrefix("twu") ? 1 : 2
                f = decimalValues(String(row[2].split(separator: ":")[1]))
            }
            let args = UncertainArgs(family: family, form: code, f1: f[0], f2: f[1], f3: f[2],
                                     phase: phase, value: xs, stdDev: sd)
            let results = try XCTUnwrap(try UncertainTable.call(name, args), "unknown function \(name)")
            let id = "\(name) \(row[1]) \(row[2]) \(row[3]) \(row[4]) \(row[5])"
            var picked: Uncertain?
            if name == "z_roots" {
                for r in results where r.isAvailable {
                    if picked == nil || abs(r.value - value) < abs(picked!.value - value) { picked = r }
                }
            } else {
                let index = ["z_v", "d1", "z"].contains(row[5]) ? (results.count > 1 ? 1 : 0)
                    : (row[5] == "d2" ? 2 : 0)
                picked = results[index]
            }
            let r = try XCTUnwrap(picked, "unavailable: \(id)")
            XCTAssertTrue(r.isAvailable, "unavailable: \(id)")
            XCTAssertLessThanOrEqual(abs(r.value - value),
                                     1e-9 * max(abs(r.value), abs(value)) + 1e-300, "value for \(id)")
            var variance = 0.0
            for i in 0..<grad.count {
                let have = i < r.gradient.count ? r.gradient[i] : 0.0
                let tol = 1e-6 * max(abs(grad[i]), abs(value) / max(abs(xs[i]), 1e-300)) + 1e-14
                XCTAssertLessThanOrEqual(abs(have - grad[i]), tol, "gradient \(i) for \(id)")
                variance += grad[i] * grad[i] * sd[i] * sd[i]
            }
            let want = variance.squareRoot()
            XCTAssertLessThanOrEqual(abs(r.stdDev - want), 1e-5 * want + 1e-14, "stdDev for \(id)")
            count += 1
        }
        XCTAssertGreaterThanOrEqual(count, 380, "only \(count) rows replayed")
        print("uncertain replay: \(count) rows agree")
    }

    /// The call with measured inputs gives the same value as the propagate call.
    func testMeasuredForm() throws {
        let t = Measured(250.0, stdDev: 0.1)
        let comp = MeasuredComponent(tc: Measured(190.56, stdDev: 0.05), pc: Measured(4.599e6, stdDev: 5e3),
                                     omega: Measured(0.011, stdDev: 0.002))
        let measured = try pureA(family: .pr, comp: comp, t: t)
        let propagated = try pureAPropagate(family: .pr, value: [190.56, 4.599e6, 0.011, 250.0],
                                            stdDev: [0.05, 5e3, 0.002, 0.1])[0]
        XCTAssertEqual(measured.value, propagated.value, accuracy: 1e-12)
        XCTAssertEqual(measured.stdDev, propagated.stdDev, accuracy: 1e-9 * propagated.stdDev)
        XCTAssertEqual(propagated.gradient.count, 4)
        XCTAssertEqual(measured.note, .normal)
    }

    /// A rejected input gives an error with its kind, position and name.
    func testErrors() throws {
        let bad = Component(tc: -1.0, pc: 4.599e6, omega: 0.011)
        XCTAssertThrowsError(try pureB(family: .pr, comp: bad)) { error in
            guard let e = error as? CubicEosError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "tc")
            XCTAssertEqual(e.position, 1)
            XCTAssertFalse(e.reason.isEmpty)
        }
        XCTAssertThrowsError(try pureAPropagate(family: .pr, value: [190.56, 4.599e6, 0.011, 250.0],
                                                stdDev: [-1, 0, 0, 0])) { error in
            XCTAssertEqual((error as? CubicEosError)?.kind, .badStdDev)
        }
        XCTAssertThrowsError(try pureB(family: .pr, comp: bad)) { error in
            XCTAssertFalse("\(error)".isEmpty)
        }
        XCTAssertFalse(libraryVersion().isEmpty)
        XCTAssertEqual(maxComponents, 64)
    }

    /// Four tasks that run at the same time give the same result as one call.
    func testFourThreads() async throws {
        let mix = Mixture(family: .pr, comps: [methane, ethane])
        let reference = try ptFlash(mixture: mix, z: [0.5, 0.5], t: 250.0, p: 2.0e6)
        let results = await withTaskGroup(of: [Flash].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    (0..<200).compactMap { _ in try? ptFlash(mixture: mix, z: [0.5, 0.5], t: 250.0, p: 2.0e6) }
                }
            }
            var all: [Flash] = []
            for await part in group { all += part }
            return all
        }
        XCTAssertEqual(results.count, 800)
        XCTAssertTrue(results.allSatisfy { $0 == reference })
    }
}
