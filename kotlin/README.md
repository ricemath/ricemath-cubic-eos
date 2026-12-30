# cubiceos, for Kotlin
**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

## In plain words

This package lets a Kotlin program calculate how gases and liquids behave. You give it the critical temperature, the critical pressure and the acentric factor of each substance. It gives back volumes, fugacities, saturation points and phase splits. The package is a thin layer over the Java package of this project, which calls the C library, so the numbers are the same as in the other languages.

## Install

You need Java 22 or later, on a desktop or a server. The package does not run on Android. Build it from the source folder of this repository with `kotlinc` and `javac`. These steps make the C library, the Java classes and the Kotlin classes:

```text
cargo build --release -p ricemath-cubic-eos-capi
javac --release 22 -d out/java java/src/main/java/com/ricemath/cubiceos/*.java
kotlinc -jvm-target 22 -cp out/java -d out/main kotlin/src/main/kotlin/com/ricemath/cubiceos/kotlin/*.kt
kotlinc -jvm-target 22 -cp out/java:out/main -d out/example kotlin/example/Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.cubic-eos.lib=target/release/libricemath_cubic_eos_capi.so -cp out/java:out/main:out/example:<kotlin-stdlib.jar> ExampleKt
```

Replace `<kotlin-stdlib.jar>` with the file `kotlin-stdlib.jar` in the `lib` folder of your Kotlin compiler. The system property `ricemath.cubic-eos.lib` names the C library that `cargo build` made. On macOS the file is `libricemath_cubic_eos_capi.dylib`. On Windows it is `ricemath_cubic_eos_capi.dll`, and the class path uses `;` in place of `:`.

## Example

This program flashes a mixture of methane and ethane at 250 K and 2 MPa, reads one pure-substance value, reads the same value with a standard deviation, and then shows a rejected input. It is the file `kotlin/example/Example.kt`.

```kotlin
import com.ricemath.cubiceos.kotlin.CubicEosException
import com.ricemath.cubiceos.kotlin.Family
import com.ricemath.cubiceos.kotlin.component
import com.ricemath.cubiceos.kotlin.measured
import com.ricemath.cubiceos.kotlin.mixture
import com.ricemath.cubiceos.kotlin.pureA
import com.ricemath.cubiceos.kotlin.pureB
import com.ricemath.cubiceos.kotlin.ptFlash

fun main() {
    val methane = component(tc = 190.56, pc = 4.599e6, omega = 0.011)
    val ethane = component(tc = 305.32, pc = 4.872e6, omega = 0.099)
    val mix = mixture(Family.PR, arrayOf(methane, ethane))
    val flash = ptFlash(mix, doubleArrayOf(0.5, 0.5), t = 250.0, p = 2.0e6)
    println("phase ${flash.phase()}, vapor fraction ${"%.4f".format(flash.v())}")
    println("liquid x = ${flash.x().joinToString(" ") { "%.4f".format(it) }}")
    println("vapor  y = ${flash.y().joinToString(" ") { "%.4f".format(it) }}")
    println("pure a of methane at 250 K: ${"%.5f".format(pureA(Family.PR, methane, 250.0))} Pa m^6/mol^2")
    val a = pureA(
        Family.PR,
        tc = measured(190.56, 0.05),
        pc = measured(4.599e6, 5.0e3),
        omega = measured(0.011, 0.002),
        t = measured(250.0, 0.1),
    )
    println("measured a: ${"%.5f".format(a.value())} +- ${"%.5f".format(a.stdDev())}, warnings ${a.warnings()}")
    try {
        pureB(Family.PR, component(tc = -1.0, pc = 4.599e6, omega = 0.011))
    } catch (e: CubicEosException) {
        println("kind ${e.kind()}, argument ${e.argumentPosition()}, field ${e.field()}")
        println("reason: ${e.reason()}")
    }
}
```

<!-- expected output of kotlin/example/Example.kt -->
```text
phase VAPOR, vapor fraction 1.0000
liquid x = 0.5000 0.5000
vapor  y = 0.5000 0.5000
pure a of methane at 250 K: 0.22197 Pa m^6/mol^2
measured a: 0.22197 +- 0.00035, warnings []
kind INVALID_INPUT, argument 1, field tc
reason: must be finite and greater than 0
```

## Errors

A call that the library rejects throws `CubicEosException`, an unchecked exception. Read these parts of it:

- `kind()` is an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()` is the name of the input that broke a rule, and `reason()` says why in plain words.
- `argumentPosition()` is the zero-based position of that input in the C call, or -1.

The process does not stop: catch the exception and go on. The example above shows `kind`, `argumentPosition`, `field` and `reason` of one error.

## How to call

- Each function is a top-level function of the package `com.ricemath.cubiceos.kotlin`. Names are lowerCamelCase and are the names of the Java methods. Use named arguments, for example `component(tc = 190.56, pc = 4.599e6, omega = 0.011)`.
- Numbers are `Double`. Where the library has an f32 form, the same name takes `Float` arguments and gives `Float` results. A function whose inputs do not tell the two forms apart ends in `F32` (`omegaAF32`, `omegaBF32`).
- A list of numbers is a `DoubleArray` or a `FloatArray`. `component(tc, pc, omega)` makes a substance. `mixture(family, comps, kij)` makes a mixture; `kij` is a row-major n by n array, and it has the default `null`, which means no interaction. `measured(value, stdDev)` makes a measured number; `stdDev` has the default `0.0`.
- The inputs `form`, `f1`, `f2` and `f3` of the alpha functions have the default `0`, `0.0`, `0.0` and `0.0`: the standard form.
- A result with several parts is a record with named fields, for example `Flash` with `v()`, `zLiquid()`, `zVapor()`, `phase()`, `iterations()`, `x()` and `y()`.
- Every call uses its own memory and keeps none after it. The functions keep no state and are safe on several threads.
- Units: K, Pa, m^3/mol, Pa m^6/mol^2, J/mol, J/(mol K).

The functions of the C library that this package does not have are listed with the reason in the file `kotlin/not-in-this-package.tsv`. The Kotlin functions are written by a tool from the Java sources; do not edit them.

## Uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

Plain calls do not change. A second form of a scoped function takes `Measured` inputs, each a value with a standard deviation, and returns an `UncertainResult`. The function name is the same. The example above calls `pureA` in both forms. Read the result like this:

- `value()` is the number. It throws `CubicEosException` with kind `NO_VALUE` when the result has no value; check `isAvailable` first.
- `stdDev()` is the standard deviation of the result.
- `gradient()` is the slope of the result for each input.
- `warnings()` is a list of notes. A result near a corner or an input limit carries a `near_limit` note. An empty list means that the library has no note.

Each scoped function also has a `...Propagate` form that takes arrays of values and standard deviations and an optional correlation matrix.

## Functions

The table has one line for each function. The `Float` and uncertain forms share the line of the function. Below the table, the signature of each function is shown above its text. Result types are the Java records of the `Cubiceos` class, with the same names, and each has a Kotlin type name in the package `com.ricemath.cubiceos.kotlin`.

<!-- kotlin-function-table:begin -->
| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `alpha` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive. | The dimensionless attraction multiplier. |
| `alphaDerivs` | Double, Float, uncertain, propagate | `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0. | Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K². |
| `bubblePressure` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries. | Pressure in Pa and the normalized new-phase composition in y. |
| `criticalPoint` | Double | A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally. | A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol. |
| `criticalPointFrom` | Double | A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries. | Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon. |
| `dewPressure` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries. | Pressure in Pa and the normalized new-phase composition in x. |
| `fullPhaseEnvelope` | Double | A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point. | Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa. |
| `geLnPhi` | Double, Float | see the function sections below | see below |
| `geParams` | Double, Float | see the function sections below | see below |
| `kijValue` | Double, Float | see the function sections below | see below |
| `lnPhi` | Double, Float | see the function sections below | see below |
| `lnPhiAlpha` | Double, Float, uncertain, propagate | The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`. | The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit. |
| `lnPhiShift` | Double, Float, uncertain, propagate | `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | An additive dimensionless correction to ln phi. |
| `mFactor` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. | The dimensionless factor m. |
| `mixtureCheck` | Double, Float | see the function sections below | see below |
| `mixtureD2aDt2` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. | The second derivative of a in Pa m⁶/(mol² K²). |
| `mixtureLnPhiAlpha` | Double, Float | The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`. | The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture. |
| `mixtureParams` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. | MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K). |
| `mixturePressureAlpha` | Double, Float | A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture). | The pressure of the mixture in Pa. A finite negative model pressure can be returned. |
| `mixtureZAlpha` | Double, Float | A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable). | The compressibility factor Z of the mixture for the chosen phase, without unit. |
| `omegaA` | Double, Float | `family` (no unit): any Family choice. | The dimensionless attraction constant. |
| `omegaB` | Double, Float | `family` (no unit): any Family choice. | The dimensionless co-volume constant. |
| `phFlash` | Double | Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices. | Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions. |
| `phaseCompositions` | Double, Float | `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry. | Writes liquid x and vapor y; with a balance root, each phase sums to one. |
| `phaseEnvelope` | Double | A mixture, feed amounts, seed temperature in K, scratch with `(n+2)^2+8*(n+2)+7*n` entries, a point buffer, and a flat composition buffer. Feed amounts must be finite, nonnegative, with positive finite sum. Temperature must be finite and positive. | Bubble points with temperature in K, pressure in Pa, dimensionless phase roots, and normalized vapor compositions. The summary marks the highest temperature and pressure among returned samples only. It does not locate a critical point or the global extrema of an envelope. |
| `phaseEnvelopeWithOptions` | Double | The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer. | A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified. |
| `pressure` | Double, Float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). | Pressure in Pa; the returned finite value can be negative. |
| `pressureAlpha` | Double, Float, uncertain, propagate | `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b). | The pressure in Pa. A finite negative model pressure can be returned. |
| `psFlash` | Double | Caller heat-capacity polynomials and references, pressure in Pa, entropy in J/(mol K), positive temperature bounds in K, feed amounts and caller scratch/output slices. | Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions. |
| `ptFlash` | Double, Float | see the function sections below | see below |
| `ptFlashStable` | Double, Float | see the function sections below | see below |
| `pureA` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive. | Attraction a in Pa m⁶/mol². |
| `pureADerivs` | Double, Float, uncertain, propagate | `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0. | Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²). |
| `pureB` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. | Co-volume b in m³/mol. |
| `pureDaDt` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive. | The derivative da/dT in Pa m⁶/(mol² K). |
| `rachfordRice` | Double, Float | `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. | A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash. |
| `reduced` | Double, Float | `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | Reduced with dimensionless A and B. |
| `residualEnthalpy` | Double, Float | see the function sections below | see below |
| `residualEntropy` | Double, Float | see the function sections below | see below |
| `residualGibbs` | Double, Float | see the function sections below | see below |
| `saturationPressure` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc. | Saturation pressure in Pa. |
| `saturationTemperature` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc. | Saturation temperature in K. |
| `saturationZ` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc. | Two dimensionless Z values in liquid, vapor order. |
| `stabilityTest` | Double, Float | see the function sections below | see below |
| `tangentPlaneDistance` | Double, Float | see the function sections below | see below |
| `translatedVolume` | Double, Float | `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign. | The shifted molar volume in m³/mol; it can be zero or negative. |
| `version` | Double | see the function sections below | see below |
| `wilsonBubblePressure` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. | The estimated bubble pressure in Pa. |
| `wilsonBubbleTemperature` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0. | The estimated bubble temperature in K. |
| `wilsonDewPressure` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. | The estimated dew pressure in Pa. |
| `wilsonDewTemperature` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0. | The estimated dew temperature in K. |
| `wilsonFlash` | Double, Float | see the function sections below | see below |
| `wilsonK` | Double, Float, uncertain, propagate | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | A dimensionless K estimate. |
| `wilsonLnK` | Double, Float, uncertain, propagate | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | The dimensionless natural logarithm of the K estimate. |
| `wilsonPressure` | Double, Float, uncertain, propagate | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. | An estimated vapor pressure in Pa. |
| `wilsonVaporFraction` | Double, Float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries. | A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1]. |
| `zAlpha` | Double, Float, uncertain, propagate | `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable). | The compressibility factor Z of the chosen phase, without unit. |
| `zPhase` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie. | One dimensionless compressibility factor Z > B. |
| `zRoots` | Double, Float, uncertain, propagate | `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. | Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots. |
<!-- kotlin-function-table:end -->

### omega_a

**Kotlin:** `omegaA(family: Family): Double` (`omegaAF32` for float)

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### omega_b

**Kotlin:** `omegaB(family: Family): Double` (`omegaBF32` for float)

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### m_factor

**Kotlin:** `mFactor(family: Family, omega: Double): Double`

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3].

**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### alpha

**Kotlin:** `alpha(family: Family, omega: Double, tr: Double): Double`

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.

**Method:** Squares the temperature root factor.

### pure_a

**Kotlin:** `pureA(family: Family, comp: Component, t: Double): Double`

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Scales the critical attraction parameter by alpha.

### pure_da_dt

**Kotlin:** `pureDaDt(family: Family, comp: Component, t: Double): Double`

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the attraction rule analytically.

### pure_b

**Kotlin:** `pureB(family: Family, comp: Component): Double`

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite.

**Method:** Scales the critical molar volume by the family constant.

### new

**Kotlin:** `new Cubiceos.Mixture(Family family, Cubiceos.Component[] comps, double[] kij)`

**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

**Inputs:** `family` (no unit): any Family choice. `comps` (components): at least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `kij` (1): empty for zeros, or n * n finite entries < 1 in row order; exact symmetry and zero diagonal.

**Result:** A Mixture that borrows the input slices.

**It fails when:** Components are empty, a component is invalid, or kij breaks a stated rule.

**Method:** Validates the component fields and interaction table before borrowing them.

### mixture_params

**Kotlin:** `mixtureParams(mixture: Mixture, x: DoubleArray, t: Double): MixParams`

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### mixture_d2a_dt2

**Kotlin:** `mixtureD2aDt2(mixture: Mixture, x: DoubleArray, t: Double): Double`

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### reduced

**Kotlin:** `reduced(params: MixParams, t: Double, p: Double): Reduced`

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.

**Method:** Scales a and b with temperature, pressure and the gas constant.

### z_roots

**Kotlin:** `zRoots(family: Family, a: Double, b: Double): Roots`

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### z_phase

**Kotlin:** `zPhase(family: Family, a: Double, b: Double, phase: Phase): Double`

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Selects from z_roots by size or residual Gibbs energy.

### pressure

**Kotlin:** `pressure(mixture: Mixture, x: DoubleArray, t: Double, v: Double): Double`

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Evaluates the chosen cubic pressure model without volume translation.

### translated_volume

**Kotlin:** `translatedVolume(x: DoubleArray, c: DoubleArray, v: Double): Double`

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.

**Method:** Subtracts the composition-weighted shift from v.

### ln_phi_shift

**Kotlin:** `lnPhiShift(c: Double, t: Double, p: Double): Double`

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite.

**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### ln_phi

**Kotlin:** `lnPhi(mixture: Mixture, x: DoubleArray, t: Double, p: Double, z: Double): DoubleArray`

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).
- `out` (1): writable output with at least n entries.

**Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### residual_enthalpy

**Kotlin:** `residualEnthalpy(mixture: Mixture, x: DoubleArray, t: Double, p: Double, z: Double): Double`

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual enthalpy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### residual_entropy

**Kotlin:** `residualEntropy(mixture: Mixture, x: DoubleArray, t: Double, p: Double, z: Double): Double`

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual entropy in J/(mol K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### residual_gibbs

**Kotlin:** `residualGibbs(mixture: Mixture, x: DoubleArray, t: Double, p: Double, z: Double): Double`

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual Gibbs energy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### rachford_rice

**Kotlin:** `rachfordRice(z: DoubleArray, k: DoubleArray): Double`

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.

**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### phase_compositions

**Kotlin:** `phaseCompositions(z: DoubleArray, k: DoubleArray, v: Double): PhaseCompositions`

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite.

**Method:** Uses the component amount balance and multiplies liquid fractions by K.

### wilson_k

**Kotlin:** `wilsonK(comp: Component, t: Double, p: Double): Double`

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_ln_k

**Kotlin:** `wilsonLnK(comp: Component, t: Double, p: Double): Double`

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_pressure

**Kotlin:** `wilsonPressure(comp: Component, t: Double): Double`

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_bubble_pressure

**Kotlin:** `wilsonBubblePressure(comps: Array<Component>, x: DoubleArray, t: Double): Double`

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_bubble_temperature

**Kotlin:** `wilsonBubbleTemperature(comps: Array<Component>, x: DoubleArray, p: Double): Double`

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_dew_pressure

**Kotlin:** `wilsonDewPressure(comps: Array<Component>, y: DoubleArray, t: Double): Double`

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_dew_temperature

**Kotlin:** `wilsonDewTemperature(comps: Array<Component>, y: DoubleArray, p: Double): Double`

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_vapor_fraction

**Kotlin:** `wilsonVaporFraction(comps: Array<Component>, z: DoubleArray, t: Double, p: Double): VaporFraction`

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### wilson_flash

**Kotlin:** `wilsonFlash(comps: Array<Component>, z: DoubleArray, t: Double, p: Double): WilsonFlash`

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Inputs:**

- `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `k` (1): writable K output with at least n entries.
- `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

**Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### pt_flash

**Kotlin:** `ptFlash(mixture: Mixture, z: DoubleArray, t: Double, p: Double): Flash`

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `work` (temporary values): at least 6 * n entries (FLASH_WORK * n).
- `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

**Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**It fails when:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point.

**Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### tangent_plane_distance

**Kotlin:** `tangentPlaneDistance(mixture: Mixture, z: DoubleArray, w: DoubleArray, t: Double, p: Double): Double`

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `w` (1 or mol): trial composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `work` (temporary values): at least 5 * n entries.

**Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**It fails when:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite.

**Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### stability_test

**Kotlin:** `stabilityTest(mixture: Mixture, z: DoubleArray, t: Double, p: Double): Stability`

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `work` (temporary values): at least 6 * n entries.
- `out` (1): writable trial-composition output with at least n entries.

**Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**It fails when:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps.

**Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### saturation_pressure

**Kotlin:** `saturationPressure(family: Family, comp: Component, t: Double): Double`

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### saturation_z

**Kotlin:** `saturationZ(family: Family, comp: Component, t: Double): DoubleArray`

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves saturation pressure, then selects the smallest and largest roots.

### saturation_temperature

**Kotlin:** `saturationTemperature(family: Family, comp: Component, p: Double): Double`

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### bubble_pressure

**Kotlin:** `bubblePressure(mixture: Mixture, x: DoubleArray, t: Double): BubblePressure`

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### dew_pressure

**Kotlin:** `dewPressure(mixture: Mixture, y: DoubleArray, t: Double): DewPressure`

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### mixtureCheck

**Kotlin:** `Cubiceos.mixtureCheck(Mixture mixture)` returns nothing

**In plain words:** Checks a mixture and throws when it breaks a rule. Every other call that takes a mixture checks it too.
### ph_flash
**Kotlin:** `phFlash(mixture: Mixture, z: DoubleArray, coefficients: DoubleArray, reference: DoubleArray, p: Double, target: Double, tMin: Double, tMax: Double): EnergyFlash` (t and a `Flash` with x and y); only the `double` form is offered  
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.
### ps_flash
**Kotlin:** `psFlash(mixture: Mixture, z: DoubleArray, coefficients: DoubleArray, reference: DoubleArray, p: Double, target: Double, tMin: Double, tMax: Double): EnergyFlash`; only the `double` form is offered  
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, entropy in J/(mol K), positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.


## Pressure–enthalpy and pressure–entropy flashes (Rust)

Call `flash_energy::ph_flash` with pressure in Pa and molar enthalpy in J/mol, or
`flash_energy::ps_flash` with molar entropy in J/(mol K). Both return temperature in
K and the phase split, and write liquid/vapor compositions into caller slices.

```rust
use ricemath_cubic_eos::{Component, Family, Mixture};
use ricemath_cubic_eos::flash_energy::{ph_flash, ps_flash, EnergyFlashInput, IdealGasCp};
let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
let cp = [IdealGasCp { coefficients: &[30.0], t_ref: 300.0, p_ref: 1e5,
    h_ref: 0.0, s_ref: 0.0 }];
let input = EnergyFlashInput { p: 1e5, target: 0.0, t_min: 250.0, t_max: 400.0 };
let h = ph_flash(&mix, &[1.0], &cp, input,
    &mut [0.0; 6], &mut [0.0], &mut [0.0]).unwrap();
let s = ps_flash(&mix, &[1.0], &cp, input,
    &mut [0.0; 6], &mut [0.0], &mut [0.0]).unwrap();
assert!(h.t > 300.0 && s.t > 300.0);
```

Supply one `IdealGasCp` per component. Its nonempty finite polynomial coefficients
are in ascending powers of T; coefficient k has units J/(mol K^(k+1)). References
use K, Pa, J/mol and J/(mol K). The caller ensures the polynomial is valid over the
entire interval. `0 < t_min < t_max` and pressure must be finite and positive;
the target and caloric references must be finite. Feed amounts must be finite,
nonnegative and have positive sum. Scratch space needs `FLASH_WORK * n` entries;
composition outputs need n each.

Invalid arguments return `InvalidInput`. Targets without an endpoint sign bracket
return `NoValue` (pure coexistence has a separate saturation/lever-rule path).
Overflow and inner EOS errors pass through; unresolved caloric residuals return
`NoConvergence`. Mixtures inherit PT flash limitations. Multiple roots are not
searched globally. The embedded Flash iteration count is zero for pure saturation.
See [the expansion note](../docs/expansion/x58-ph-flash-ps-flash.md) for signatures and limits.
### critical_point
**Kotlin:** `criticalPoint(mixture: Mixture, z: DoubleArray): CriticalPoint` (t, p, v); only the `double` form is offered  
**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.


**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.
### critical_point_from
**Kotlin:** `criticalPointFrom(mixture: Mixture, z: DoubleArray, tGuess: Double, vGuess: Double): CriticalPoint`; only the `double` form is offered  
**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.


**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.
### phase_envelope
**Kotlin:** `phaseEnvelope(mixture: Mixture, z: DoubleArray, t: Double, points: Int): PhaseEnvelope`; only the `double` form is offered  
**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.


**Inputs:** A mixture, feed amounts, seed temperature in K, scratch with `(n+2)^2+8*(n+2)+7*n` entries, a point buffer, and a flat composition buffer. Feed amounts must be finite, nonnegative, with positive finite sum. Temperature must be finite and positive.

**Result:** Bubble points with temperature in K, pressure in Pa, dimensionless phase roots, and normalized vapor compositions. The summary marks the highest temperature and pressure among returned samples only. It does not locate a critical point or the global extrema of an envelope.

**It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written.

**Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

```rust
use ricemath_cubic_eos::{Component, Family, Mixture};
use ricemath_cubic_eos::envelope::{phase_envelope, EnvelopePoint};
let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
let mut points = [EnvelopePoint::default(); 4];
let summary = phase_envelope(&mix, &[1.0], 140.0, &mut [0.0; 40],
    &mut points, &mut [0.0; 4]).unwrap();
assert_eq!(summary.written, 4);
```
### phase_envelope_with_options
**Kotlin:** `phaseEnvelopeWithOptions(mixture: Mixture, z: DoubleArray, t: Double, branch: EnvelopeBranch, step: Double, points: Int): PhaseEnvelope`; only the `double` form is offered  
**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.


**Inputs:** The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer.

**Result:** A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified.

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.
### full_phase_envelope
**Kotlin:** `fullPhaseEnvelope(mixture: Mixture, z: DoubleArray, t: Double, step: Double, npoints: Int): FullPhaseEnvelope`; only the `double` form is offered  
**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.


**Inputs:** A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point.

**Result:** Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

## Excess-Gibbs mixing rules and asymmetric interaction matrices

Import from `mixing_ge`. Call `value` on a KijModel; `new` makes a KijModel or a MixtureGe.

Not in this language: deltas, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
