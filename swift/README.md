# cubiceos, for Swift
**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)


## In plain words

This package lets a Swift program calculate how gases and liquids behave. You give it the critical temperature, the critical pressure and the acentric factor of each substance. It gives back volumes, fugacities, saturation points, flash results and more, with the cubic equations of state van der Waals, SRK, Peng-Robinson and Peng-Robinson 1978. It is a thin layer over the C library of this project: the Swift code does no calculation of its own.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 or later on Linux, and the Rust tool `cargo`. The package is not on a package index. Build the C library, then use the `swift/` folder of this repository as a path dependency.

```text
cargo build --release -p ricemath-cubic-eos-capi
```

Add the dependency to your `Package.swift`:

```text
.package(path: "path/to/ricemath-cubic-eos/swift")
```

Add the library to your target with `.product(name: "RiceMathCubicEos", package: "swift")`. When you build and run, tell the linker where the C library is, for example:

```text
swift build -Xlinker -Lpath/to/ricemath-cubic-eos/target/release -Xlinker -rpath -Xlinker path/to/ricemath-cubic-eos/target/release
```

## Example

This program flashes a mixture of methane and ethane at 250 K and 2 MPa, reads one pure-substance value, reads the same value with a standard deviation, and then shows a rejected input. It is the file `swift/Sources/RiceMathCubicEosExample/main.swift`. The output is shown under it.

```swift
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
```

<!-- expected output of swift/Sources/RiceMathCubicEosExample/main.swift -->
```text
phase vapor, vapor fraction 1.0000
liquid x = 0.5000 0.5000
vapor  y = 0.5000 0.5000
pure a of methane at 250 K: 0.22197 Pa m^6/mol^2
measured a: 0.22197 +- 0.00035, note normal
kind invalidInput, argument 1, field tc
reason: must be finite and greater than 0
```

## Errors

A call that the library rejects throws `CubicEosError`. Use `do` and `catch`. Read these parts of it:

- `kind` is an `ErrorKind`: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`.
- `field` is the name of the input that broke a rule, and `reason` says why in plain words.
- `position` is the zero-based position of that input in the C call, or `nil`.
- `status` is the status code of the C library.

The program does not stop: catch the error and go on. The example above shows `kind`, `position`, `field` and `reason` of one error.

## Results with a standard deviation

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

Plain calls do not change. A second form of a scoped function takes `Measured` inputs, each a value with a standard deviation, for example `Measured(250.0, stdDev: 0.1)`. A component with measured numbers is a `MeasuredComponent`. The function name is the same. The result is an `Uncertain` value:

- `value` is the number. It is not a number (`nan`) when the result has no value; check `isAvailable` first.
- `stdDev` is the standard deviation of the result.
- `note` is a `Note`. A result near a corner or an input limit has the note `nearLimit`. The note `unavailable` means that this output has no value. The note `normal` means that the library has no remark. `note.text` says it in words.
- `gradient` is the slope of the result for each input. It has values only for the calls that end in `Propagate`.

Each scoped function also has a `...Propagate` form that takes arrays of values and standard deviations and an optional correlation matrix, and gives an array of `Uncertain` values, one for each output.

## How to call

- Each function is a global function of the module `RiceMathCubicEos`. Names are lowerCamelCase. Use the argument labels, for example `pureA(family: .pr, comp: methane, t: 250.0)`.
- Numbers are `Double`. Where the library has a `Float` form, the same name takes `Float` arguments and gives `Float` results; the types for it end in `F32`, for example `ComponentF32` and `MixtureF32`. A function whose inputs do not tell the two forms apart ends in `F32` (`omegaAF32`, `omegaBF32`).
- A list of numbers is an `[Double]` or an `[Float]`. `Component(tc:pc:omega:)` makes a substance. `Mixture(family:comps:kij:)` makes a mixture; `kij` is a row-major n by n array, and it is empty by default for no interaction.
- A result with several parts is a struct with named fields, for example `Flash` with `v`, `zLiquid`, `zVapor`, `phase`, `iterations`, `x` and `y`. All result types are `Sendable`.
- Every call uses its own memory and keeps none after it. The functions keep no state and are safe on several threads.
- Units: K, Pa, m^3/mol, Pa m^6/mol^2, J/mol, J/(mol K).

The functions of the C library that this package does not have are listed with the reason in the file `swift/not-in-this-package.tsv`. The Swift functions are written by a tool from the C headers; do not edit them.

## Functions

The table has one line for each function. The `Float` and uncertain forms share the line of the function. Below the table, the signature of each function is shown above its text.

<!-- swift-function-table:begin -->
| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `alpha` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive. | The dimensionless attraction multiplier. |
| `alphaDerivs` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0. | Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K². |
| `bubblePressure` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries. | Pressure in Pa and the normalized new-phase composition in y. |
| `criticalPoint` | Double, Float | A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally. | A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol. |
| `criticalPointFrom` | Double, Float | A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries. | Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon. |
| `dewPressure` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries. | Pressure in Pa and the normalized new-phase composition in x. |
| `geLnPhi` | Double, Float | see the page of the function | see the page |
| `geParams` | Double, Float | see the page of the function | see the page |
| `kijValue` | Double, Float | see the page of the function | see the page |
| `lnPhi` | Double, Float | see the page of the function | see the page |
| `lnPhiAlpha` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`. | The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit. |
| `lnPhiShift` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | An additive dimensionless correction to ln phi. |
| `mFactor` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. | The dimensionless factor m. |
| `mixtureCheck` | Double, Float | see the page of the function | see the page |
| `mixtureD2aDt2` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. | The second derivative of a in Pa m⁶/(mol² K²). |
| `mixtureLnPhiAlpha` | Double, Float | The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`. | The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture. |
| `mixtureParams` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. | MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K). |
| `mixturePressureAlpha` | Double, Float | A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture). | The pressure of the mixture in Pa. A finite negative model pressure can be returned. |
| `mixtureZAlpha` | Double, Float | A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable). | The compressibility factor Z of the mixture for the chosen phase, without unit. |
| `noteText` | Double | see the page of the function | see the page |
| `omegaA` | Double, Float | `family` (no unit): any Family choice. | The dimensionless attraction constant. |
| `omegaB` | Double, Float | `family` (no unit): any Family choice. | The dimensionless co-volume constant. |
| `phFlash` | Double, Float | Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices. | Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions. |
| `phaseCompositions` | Double, Float | `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry. | Writes liquid x and vapor y; with a balance root, each phase sums to one. |
| `pressure` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). | Pressure in Pa; the returned finite value can be negative. |
| `pressureAlpha` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b). | The pressure in Pa. A finite negative model pressure can be returned. |
| `psFlash` | Double, Float | Caller heat-capacity polynomials and references, pressure in Pa, entropy in J/(mol K), positive temperature bounds in K, feed amounts and caller scratch/output slices. | Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions. |
| `ptFlash` | Double, Float | see the page of the function | see the page |
| `ptFlashStable` | Double, Float | see the page of the function | see the page |
| `pureA` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive. | Attraction a in Pa m⁶/mol². |
| `pureADerivs` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0. | Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²). |
| `pureB` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. | Co-volume b in m³/mol. |
| `pureDaDt` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive. | The derivative da/dT in Pa m⁶/(mol² K). |
| `rachfordRice` | Double, Float | `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. | A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash. |
| `reduced` | Double, Float | `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | Reduced with dimensionless A and B. |
| `residualEnthalpy` | Double, Float | see the page of the function | see the page |
| `residualEntropy` | Double, Float | see the page of the function | see the page |
| `residualGibbs` | Double, Float | see the page of the function | see the page |
| `saturationPressure` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc. | Saturation pressure in Pa. |
| `saturationTemperature` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc. | Saturation temperature in K. |
| `saturationZ` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc. | Two dimensionless Z values in liquid, vapor order. |
| `stabilityTest` | Double, Float | see the page of the function | see the page |
| `tangentPlaneDistance` | Double, Float | see the page of the function | see the page |
| `translatedVolume` | Double, Float | `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign. | The shifted molar volume in m³/mol; it can be zero or negative. |
| `version` | Double | see the page of the function | see the page |
| `wilsonBubblePressure` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. | The estimated bubble pressure in Pa. |
| `wilsonBubbleTemperature` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0. | The estimated bubble temperature in K. |
| `wilsonDewPressure` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. | The estimated dew pressure in Pa. |
| `wilsonDewTemperature` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0. | The estimated dew temperature in K. |
| `wilsonFlash` | Double, Float | see the page of the function | see the page |
| `wilsonK` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | A dimensionless K estimate. |
| `wilsonLnK` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | The dimensionless natural logarithm of the K estimate. |
| `wilsonPressure` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. | An estimated vapor pressure in Pa. |
| `wilsonVaporFraction` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries. | A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1]. |
| `zAlpha` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable). | The compressibility factor Z of the chosen phase, without unit. |
| `zPhase` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie. | One dimensionless compressibility factor Z > B. |
| `zRoots` | Double, Float, propagate, propagate Float, uncertain, uncertain Float | `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. | Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots. |
<!-- swift-function-table:end -->

<!-- swift-function-sections:begin -->
### omega_a

**Swift:** `omegaA(family: Family) throws -> Double`

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### omega_b

**Swift:** `omegaB(family: Family) throws -> Double`

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### m_factor

**Swift:** `mFactor(family: Family, omega: Double) throws -> Double`

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3].

**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### alpha

**Swift:** `alpha(family: Family, omega: Double, tr: Double) throws -> Double`

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.

**Method:** Squares the temperature root factor.

### pure_a

**Swift:** `pureA(family: Family, comp: Component, t: Double) throws -> Double`

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Scales the critical attraction parameter by alpha.

### pure_da_dt

**Swift:** `pureDaDt(family: Family, comp: Component, t: Double) throws -> Double`

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the attraction rule analytically.

### pure_b

**Swift:** `pureB(family: Family, comp: Component) throws -> Double`

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite.

**Method:** Scales the critical molar volume by the family constant.

### new

**Swift:** `Mixture(family: Family, comps: [Component], kij: [Double] = [])`

**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

**Inputs:** `family` (no unit): any Family choice. `comps` (components): at least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `kij` (1): empty for zeros, or n * n finite entries, row by row.

**Result:** A `Mixture` value. A call that uses it checks it again.

**It fails when:** Components are empty, a component is invalid, or kij breaks a stated rule. The call that uses the mixture throws the error.

**Method:** Keeps the family, the components and the interaction table; the C library checks them in each call.

### mixture_params

**Swift:** `mixtureParams(mixture: Mixture, x: [Double], t: Double) throws -> MixParams`

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### mixture_d2a_dt2

**Swift:** `mixtureD2aDt2(mixture: Mixture, x: [Double], t: Double) throws -> Double`

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### reduced

**Swift:** `reduced(params: MixParams, t: Double, p: Double) throws -> Reduced`

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.

**Method:** Scales a and b with temperature, pressure and the gas constant.

### z_roots

**Swift:** `zRoots(family: Family, a: Double, b: Double) throws -> Roots`

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### z_phase

**Swift:** `zPhase(family: Family, a: Double, b: Double, phase: Phase) throws -> Double`

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Selects from z_roots by size or residual Gibbs energy.

### pressure

**Swift:** `pressure(mixture: Mixture, x: [Double], t: Double, v: Double) throws -> Double`

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Evaluates the chosen cubic pressure model without volume translation.

### translated_volume

**Swift:** `translatedVolume(x: [Double], c: [Double], v: Double) throws -> Double`

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.

**Method:** Subtracts the composition-weighted shift from v.

### ln_phi_shift

**Swift:** `lnPhiShift(c: Double, t: Double, p: Double) throws -> Double`

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite.

**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### ln_phi

**Swift:** `lnPhi(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> [Double]`

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Inputs:** 

**Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### residual_enthalpy

**Swift:** `residualEnthalpy(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> Double`

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Inputs:** 

**Result:** Residual enthalpy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### residual_entropy

**Swift:** `residualEntropy(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> Double`

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Inputs:** 

**Result:** Residual entropy in J/(mol K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### residual_gibbs

**Swift:** `residualGibbs(mixture: Mixture, x: [Double], t: Double, p: Double, z: Double) throws -> Double`

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Inputs:** 

**Result:** Residual Gibbs energy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### rachford_rice

**Swift:** `rachfordRice(z: [Double], k: [Double]) throws -> Double`

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.

**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### phase_compositions

**Swift:** `phaseCompositions(z: [Double], k: [Double], v: Double) throws -> PhaseCompositions`

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite.

**Method:** Uses the component amount balance and multiplies liquid fractions by K.

### wilson_k

**Swift:** `wilsonK(comp: Component, t: Double, p: Double) throws -> Double`

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_ln_k

**Swift:** `wilsonLnK(comp: Component, t: Double, p: Double) throws -> Double`

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_pressure

**Swift:** `wilsonPressure(comp: Component, t: Double) throws -> Double`

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_bubble_pressure

**Swift:** `wilsonBubblePressure(comps: [Component], x: [Double], t: Double) throws -> Double`

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_bubble_temperature

**Swift:** `wilsonBubbleTemperature(comps: [Component], x: [Double], p: Double) throws -> Double`

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_dew_pressure

**Swift:** `wilsonDewPressure(comps: [Component], y: [Double], t: Double) throws -> Double`

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_dew_temperature

**Swift:** `wilsonDewTemperature(comps: [Component], y: [Double], p: Double) throws -> Double`

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_vapor_fraction

**Swift:** `wilsonVaporFraction(comps: [Component], z: [Double], t: Double, p: Double) throws -> VaporFraction`

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### wilson_flash

**Swift:** `wilsonFlash(comps: [Component], z: [Double], t: Double, p: Double) throws -> WilsonFlash`

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Inputs:** 

**Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### pt_flash

**Swift:** `ptFlash(mixture: Mixture, z: [Double], t: Double, p: Double) throws -> Flash`

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Inputs:** 

**Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**It fails when:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point.

**Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### tangent_plane_distance

**Swift:** `tangentPlaneDistance(mixture: Mixture, z: [Double], w: [Double], t: Double, p: Double) throws -> Double`

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Inputs:** 

**Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**It fails when:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite.

**Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### stability_test

**Swift:** `stabilityTest(mixture: Mixture, z: [Double], t: Double, p: Double) throws -> Stability`

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Inputs:** 

**Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**It fails when:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps.

**Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### saturation_pressure

**Swift:** `saturationPressure(family: Family, comp: Component, t: Double) throws -> Double`

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### saturation_z

**Swift:** `saturationZ(family: Family, comp: Component, t: Double) throws -> [Double]`

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves saturation pressure, then selects the smallest and largest roots.

### saturation_temperature

**Swift:** `saturationTemperature(family: Family, comp: Component, p: Double) throws -> Double`

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### bubble_pressure

**Swift:** `bubblePressure(mixture: Mixture, x: [Double], t: Double) throws -> BubblePressure`

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### dew_pressure

**Swift:** `dewPressure(mixture: Mixture, y: [Double], t: Double) throws -> DewPressure`

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### ph_flash

**Swift:** `phFlash(mixture: Mixture, z: [Double], coefficients: [Double], reference: [Double], p: Double, target: Double, tMin: Double, tMax: Double) throws -> EnergyFlash`

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### ps_flash

**Swift:** `psFlash(mixture: Mixture, z: [Double], coefficients: [Double], reference: [Double], p: Double, target: Double, tMin: Double, tMax: Double) throws -> EnergyFlash`

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, entropy in J/(mol K), positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### pt_flash_stable

**Swift:** `ptFlashStable(mixture: Mixture, z: [Double], t: Double, p: Double) throws -> Flash`

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A mixture with at most 64 components, nonnegative feed amounts with positive sum,

**Result:** Dimensionless vapor fraction and roots, phase code, iteration count, and

**It fails when:** Inputs are invalid, a property is unavailable, or stability or

**Method:** Two stability trials precede accelerated substitution and safeguarded

### critical_point

**Swift:** `criticalPoint(mixture: Mixture, z: [Double]) throws -> CriticalPoint`

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

### critical_point_from

**Swift:** `criticalPointFrom(mixture: Mixture, z: [Double], tGuess: Double, vGuess: Double) throws -> CriticalPoint`

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

### alpha_derivs

**Swift:** `alphaDerivs(form: Int32, f1: Double, f2: Double, f3: Double, tc: Double, t: Double) throws -> [Double]`

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

**Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

**It fails when:** The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite. Java throws `CubicEosException`.

**Method:** Evaluates the chosen alpha definition and its analytic first and second temperature derivatives.

### pure_a_derivs

**Swift:** `pureADerivs(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double) throws -> [Double]`

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

**Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite. Java throws `CubicEosException`.

**Method:** Scales `alpha_derivs` by the critical attraction constant of the selected family.

### pressure_alpha

**Swift:** `pressureAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double, v: Double) throws -> Double`

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

**Result:** The pressure in Pa. A finite negative model pressure can be returned.

**It fails when:** The component, the temperature, a form parameter or the volume is not valid, or a result is not finite. Java throws `CubicEosException`.

**Method:** Uses the attraction from `pure_a_derivs` in the cubic pressure equation.

### z_alpha

**Swift:** `zAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double, p: Double, phase: Phase) throws -> Double`

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the chosen phase, without unit.

**It fails when:** An input or the root factor is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

**Method:** Builds reduced attraction and co-volume, then selects a cubic root with `z_phase`.

### ln_phi_alpha

**Swift:** `lnPhiAlpha(family: Family, form: Int32, f1: Double, f2: Double, f3: Double, comp: Component, t: Double, p: Double, phase: Phase) throws -> [Double]`

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

**It fails when:** An input is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

**Method:** Selects the phase root and evaluates the residual Helmholtz derivative for that root.

### mixture_pressure_alpha

**Swift:** `mixturePressureAlpha(mixture: Mixture, forms: [Double], x: [Double], t: Double, v: Double) throws -> Double`

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

**Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

**It fails when:** An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite. Java throws `CubicEosException`.

**Method:** Normalizes amounts and mixes attraction by geometric means with the supplied kij and co-volume by mole fractions before evaluating pressure.

### mixture_z_alpha

**Swift:** `mixtureZAlpha(mixture: Mixture, forms: [Double], x: [Double], t: Double, p: Double, phase: Phase) throws -> Double`

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

**Method:** Mixes attraction and co-volume, builds reduced parameters, and selects the phase root.

### mixture_ln_phi_alpha

**Swift:** `mixtureLnPhiAlpha(mixture: Mixture, forms: [Double], x: [Double], t: Double, p: Double, phase: Phase) throws -> [Double]`

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

**Method:** Uses geometric-mean mixture attraction and the residual Helmholtz composition derivative at the selected phase root.

<!-- swift-function-sections:end -->

Not in this language: deltas, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite, phase_envelope, phase_envelope_with_options, full_phase_envelope.

## Release notes

This is the first release of the Swift package. It has the plain calls with `Double` and `Float`, the calls with a standard deviation, and the `Propagate` calls. The three phase envelope calls are not in it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
