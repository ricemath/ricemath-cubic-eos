import RiceMathCubicEos

let methane = Component(tc: 190.56, pc: 4.599e6, omega: 0.011)
let ethane = Component(tc: 305.32, pc: 4.872e6, omega: 0.099)
let mix = Mixture(family: .pr, comps: [methane, ethane])

func fixed(_ value: Double, _ places: Int) -> String {
    var scale = 1.0
    for _ in 0..<places { scale *= 10 }
    let rounded = (value * scale).rounded() / scale
    let whole = Int(rounded)
    let fraction = Int(((rounded - Double(whole)) * scale).rounded())
    var digits = String(fraction)
    while digits.count < places { digits = "0" + digits }
    return "\(whole).\(digits)"
}

do {
    let flash = try ptFlash(mixture: mix, z: [0.5, 0.5], t: 250.0, p: 2.0e6)
    print("phase \(flash.phase), vapor fraction \(fixed(flash.v, 4))")
    print("liquid x = \(flash.x.map { fixed($0, 4) }.joined(separator: " "))")
    print("vapor  y = \(flash.y.map { fixed($0, 4) }.joined(separator: " "))")
    let a = try pureA(family: .pr, comp: methane, t: 250.0)
    print("pure a of methane at 250 K: \(fixed(a, 5)) Pa m^6/mol^2")
    let measured = try pureA(
        family: .pr,
        comp: MeasuredComponent(tc: Measured(190.56, stdDev: 0.05), pc: Measured(4.599e6, stdDev: 5.0e3),
                                omega: Measured(0.011, stdDev: 0.002)),
        t: Measured(250.0, stdDev: 0.1))
    print("measured a: \(fixed(measured.value, 5)) +- \(fixed(measured.stdDev, 5)), note \(measured.note)")
    _ = try pureB(family: .pr, comp: Component(tc: -1.0, pc: 4.599e6, omega: 0.011))
} catch let error as CubicEosError {
    print("kind \(error.kind), argument \(error.position ?? -1), field \(error.field)")
    print("reason: \(error.reason)")
}
