# cubiceos, for Visual Basic
**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)
## In plain words

This package lets a Visual Basic (VB.NET) program calculate how gases and liquids behave. You give it the critical temperature, the critical pressure and the acentric factor of each substance. It gives back volumes, fugacities, saturation points and phase splits. Visual Basic calls the C# assembly `RiceMath.CubicEos`, which calls the C library of this project. The numbers are the same as in the other languages.

This page is for VB.NET on .NET 10 or newer. VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md).

## Install

You need .NET 10 or newer. The package is not on a package index yet, so build it from the source. In a copy of this repository, run these steps:

```text
cargo build --release -p ricemath-cubic-eos-capi
dotnet build csharp/src/RiceMath.CubicEos.csproj
```

Add a project reference to `csharp/src/RiceMath.CubicEos.csproj` in the project file of your program:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.CubicEos.csproj" />
</ItemGroup>
```

Use the path from your project file to that file. Then set the environment variable `RICEMATH_CUBIC_EOS_LIB` to the full path of the C library that `cargo build` made (in `target/release/`), for example `target/release/libricemath_cubic_eos_capi.so` on Linux.

The assembly needs no other package. It loads the native library `ricemath_cubic_eos_capi` (`libricemath_cubic_eos_capi.so` on Linux, `libricemath_cubic_eos_capi.dylib` on macOS, `ricemath_cubic_eos_capi.dll` on Windows) in this order:

1. The file named by the environment variable `RICEMATH_CUBIC_EOS_LIB`.
2. The library that is next to the assembly.
3. The system search path.

When none of these works, the error message names the variable and the file name it expected.

## Example

The file `vb/example/Program.vb` is this program. It uses `Option Strict On`.

```vb
Imports System.Globalization
Imports RiceMath.CubicEos

Module Program
    Sub Main()
        Dim methane As New Component(Of Double)(190.56, 4.599E6, 0.0115)
        Dim z As Double = CubicEos.ZPhase(Family.Pr, 0.2, 0.03, Phase.Vapor)
        Console.WriteLine("Z = " & z.ToString("F4", CultureInfo.InvariantCulture))

        Dim measured As New Component(Of Measured)(
            New Measured(190.56, 0.05), New Measured(4.599E6, 5.0E3), New Measured(0.0115, 0.002))
        Dim plain As Double = CubicEos.PureA(Family.Pr, methane, 150.0)
        Dim result As UncertainResult = CubicEos.PureA(Family.Pr, measured, New Measured(150.0, 0.5))
        Console.WriteLine("plain a: " & plain.ToString("G6", CultureInfo.InvariantCulture))
        Console.WriteLine("measured a: " & result.Value.ToString("G6", CultureInfo.InvariantCulture) &
                          " +/- " & result.StdDev.ToString("G2", CultureInfo.InvariantCulture))
        Dim near As UncertainResult = CubicEos.PureA(Family.Pr, measured, New Measured(1.0, 0.6))
        Console.WriteLine("near limit: " & near.Warnings(0))

        Try
            CubicEos.PureA(Family.Pr, methane, -1.0)
        Catch e As CubicEosException
            Console.WriteLine("error kind: " & e.Kind.ToString() & ", field: " & e.Field)
        End Try
    End Sub
End Module
```

<!-- expected output of vb/example/Program.vb -->
```text
Z = 0.8078
plain a: 0.272155
measured a: 0.272155 +/- 0.00049
near limit: near_limit: an input is near a limit or a corner of the formula (input t)
error kind: InvalidInput, field: t
```

## Errors

A call that the library rejects throws `CubicEosException`. Read these properties of it:

- `Kind` is an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
- `Field` is the name of the input that broke a rule, and `Reason` says why in plain words.
- `Position` is the zero-based position of that input in the C call, or `Nothing`.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` carry numbers when the library sets them; each is `Nothing` when it is not set.

```vb
Try
    CubicEos.PureA(Family.Pr, methane, -1.0)
Catch e As CubicEosException
    Console.WriteLine(e.Kind.ToString() & ": " & e.Field & " " & e.Reason)
End Try
```

The status code of the C library never reaches your code as a number. The process does not stop: catch the exception and go on.

## Numbers with an uncertainty

Plain calls do not change. This section is for a caller who knows the spread of each input. Use the same method name, and give one `New Measured(value, stdDev)` for each real input, in the order of the plain method. `Measured.Exact(x)` is an exact input. A component is a `Component(Of Measured)`.

The example above shows such a call. The result has `Value` (the same bits as the plain result), `StdDev`, `Gradient` and `Warnings`. A method with more than one output gives an array of results. An output that jumps across a seam has `IsAvailable` false, and reading its `Value` throws `CubicEosException` with the reason. A `StdDev` that is negative, infinite or NaN throws an exception of kind `BadStdDev`.

When an input is within 2 standard deviations of its range limit, the call returns the full result and a warning that names the input. The warning is in `Warnings`, and the example prints it on the line that starts with `near limit:`.

## How to call

- Each function is a shared method of `CubicEos`. Names are PascalCase.
- Numbers are `Double`. Where the library has an f32 form, the same method name takes `Single` arguments and gives `Single` results. Methods whose inputs do not tell the two forms apart end in `F32` (`OmegaAF32`, `OmegaBF32`).
- A list of numbers is a `Double()` array or a `Single()` array; the methods take them as `ReadOnlySpan(Of Double)` or `ReadOnlySpan(Of Single)`, and Visual Basic converts an array to a span. A substance is a `Component(Of Double)(Tc, Pc, Omega)` and a mixture is a `Mixture(Of Double)(Family, Comps, Kij)`; `Kij` is a row-major n by n array or `Nothing` for no interactions.
- A result with several parts is a structure, for example `Roots(Of Double)`.
- Every call uses its own memory and keeps none after it. The methods keep no state and are safe on several threads.
- The C library has no callbacks, so no method takes a delegate.
- Units: K, Pa, m^3/mol, Pa m^6/mol^2, J/mol, J/(mol K).

Not in Visual Basic: `rm_cubiceos_error_kind` and `rm_cubiceos_error_kind_name`. They turn a status code into a kind or a name, and a status code never goes back to the caller; the exception holds the kind instead.

Not in Visual Basic: `rm_cubiceos_ph_flash_f32`, `rm_cubiceos_ps_flash_f32`, `rm_cubiceos_critical_point_f32`, `rm_cubiceos_critical_point_from_f32`, `rm_cubiceos_phase_envelope_f32`, `rm_cubiceos_phase_envelope_with_options_f32`, `rm_cubiceos_full_phase_envelope_f32` and `rm_cubiceos_phase_envelope_size`. The methods `PhFlash`, `PsFlash`, `CriticalPoint`, `CriticalPointFrom`, `PhaseEnvelope`, `PhaseEnvelopeWithOptions` and `FullPhaseEnvelope` take `double` only, so the `_f32` form has no method. The methods size their own buffers, so `rm_cubiceos_phase_envelope_size` has no method.

## Functions

| Function | Visual Basic call |
| --- | --- |
| `omega_a` | `CubicEos.OmegaA(family As Family)` |
| `omega_b` | `CubicEos.OmegaB(family As Family)` |
| `m_factor` | `CubicEos.MFactor(family As Family, omega As Double)` |
| `alpha` | `CubicEos.Alpha(family As Family, omega As Double, tr As Double)` |
| `pure_a` | `CubicEos.PureA(family As Family, comp As Component(Of Double), t As Double)` |
| `pure_da_dt` | `CubicEos.PureDaDt(family As Family, comp As Component(Of Double), t As Double)` |
| `pure_b` | `CubicEos.PureB(family As Family, comp As Component(Of Double))` |
| `new` | `New Mixture(Of Double)(family As Family, comps As Component(Of Double)(), Optional kij As Double() = Nothing)` |
| `mixture_params` | `CubicEos.MixtureParams(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double)` |
| `mixture_d2a_dt2` | `CubicEos.MixtureD2aDt2(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double)` |
| `reduced` | `CubicEos.Reduced(parameters As MixParams(Of Double), t As Double, p As Double)` |
| `z_roots` | `CubicEos.ZRoots(family As Family, a As Double, b As Double)` |
| `z_phase` | `CubicEos.ZPhase(family As Family, a As Double, b As Double, phase As Phase)` |
| `pressure` | `CubicEos.Pressure(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, v As Double)` |
| `translated_volume` | `CubicEos.TranslatedVolume(x As ReadOnlySpan(Of Double), c As ReadOnlySpan(Of Double), v As Double)` |
| `ln_phi_shift` | `CubicEos.LnPhiShift(c As Double, t As Double, p As Double)` |
| `ln_phi` | `CubicEos.LnPhi(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` |
| `residual_enthalpy` | `CubicEos.ResidualEnthalpy(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` |
| `residual_entropy` | `CubicEos.ResidualEntropy(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` |
| `residual_gibbs` | `CubicEos.ResidualGibbs(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` |
| `rachford_rice` | `CubicEos.RachfordRice(z As ReadOnlySpan(Of Double), k As ReadOnlySpan(Of Double))` |
| `phase_compositions` | `CubicEos.PhaseCompositions(z As ReadOnlySpan(Of Double), k As ReadOnlySpan(Of Double), v As Double)` |
| `wilson_k` | `CubicEos.WilsonK(comp As Component(Of Double), t As Double, p As Double)` |
| `wilson_ln_k` | `CubicEos.WilsonLnK(comp As Component(Of Double), t As Double, p As Double)` |
| `wilson_pressure` | `CubicEos.WilsonPressure(comp As Component(Of Double), t As Double)` |
| `wilson_bubble_pressure` | `CubicEos.WilsonBubblePressure(comps As ReadOnlySpan(Of Component(Of Double)), x As ReadOnlySpan(Of Double), t As Double)` |
| `wilson_bubble_temperature` | `CubicEos.WilsonBubbleTemperature(comps As ReadOnlySpan(Of Component(Of Double)), x As ReadOnlySpan(Of Double), p As Double)` |
| `wilson_dew_pressure` | `CubicEos.WilsonDewPressure(comps As ReadOnlySpan(Of Component(Of Double)), y As ReadOnlySpan(Of Double), t As Double)` |
| `wilson_dew_temperature` | `CubicEos.WilsonDewTemperature(comps As ReadOnlySpan(Of Component(Of Double)), y As ReadOnlySpan(Of Double), p As Double)` |
| `wilson_vapor_fraction` | `CubicEos.WilsonVaporFraction(comps As ReadOnlySpan(Of Component(Of Double)), z As ReadOnlySpan(Of Double), t As Double, p As Double)` |
| `wilson_flash` | `CubicEos.WilsonFlash(comps As ReadOnlySpan(Of Component(Of Double)), z As ReadOnlySpan(Of Double), t As Double, p As Double)` |
| `pt_flash` | `CubicEos.PtFlash(mixture As Mixture(Of Double), z As ReadOnlySpan(Of Double), t As Double, p As Double)` |
| `tangent_plane_distance` | `CubicEos.TangentPlaneDistance(mixture As Mixture(Of Double), z As ReadOnlySpan(Of Double), w As ReadOnlySpan(Of Double), t As Double, p As Double)` |
| `stability_test` | `CubicEos.StabilityTest(mixture As Mixture(Of Double), z As ReadOnlySpan(Of Double), t As Double, p As Double)` |
| `saturation_pressure` | `CubicEos.SaturationPressure(family As Family, comp As Component(Of Double), t As Double)` |
| `saturation_z` | `CubicEos.SaturationZ(family As Family, comp As Component(Of Double), t As Double)` |
| `saturation_temperature` | `CubicEos.SaturationTemperature(family As Family, comp As Component(Of Double), p As Double)` |
| `bubble_pressure` | `CubicEos.BubblePressure(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double)` |
| `dew_pressure` | `CubicEos.DewPressure(mixture As Mixture(Of Double), y As ReadOnlySpan(Of Double), t As Double)` |
| `mixtureCheck` | `CubicEos.MixtureCheck(mixture As Mixture(Of Double))` |
| `ph_flash` | `CubicEos.PhFlash(mixture As Mixture(Of Double), z As Double(), coefficients As Double(), reference As Double(), p As Double, target As Double, tMin As Double, tMax As Double)` |
| `ps_flash` | `CubicEos.PsFlash(mixture As Mixture(Of Double), z As Double(), coefficients As Double(), reference As Double(), p As Double, target As Double, tMin As Double, tMax As Double)` |
| `critical_point` | `CubicEos.CriticalPoint(mixture As Mixture(Of Double), z As Double())` |
| `critical_point_from` | `CubicEos.CriticalPointFrom(mixture As Mixture(Of Double), z As Double(), tGuess As Double, vGuess As Double)` |
| `phase_envelope` | `CubicEos.PhaseEnvelope(mixture As Mixture(Of Double), z As Double(), t As Double, points As Integer)` |
| `phase_envelope_with_options` | `CubicEos.PhaseEnvelopeWithOptions(mixture As Mixture(Of Double), z As Double(), t As Double, branch As EnvelopeBranch, step As Double, points As Integer)` |
| `full_phase_envelope` | `CubicEos.FullPhaseEnvelope(mixture As Mixture(Of Double), z As Double(), t As Double, step As Double, npoints As Integer)` |

### omega_a
**Visual Basic:** `CubicEos.OmegaA(family As Family)` returns `Double`  
**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.  
**Inputs:** `family` (no unit): any Family choice.  
**Result:** The dimensionless attraction constant.  
**It fails when:** It has no error return.  
**Method:** Selects the family constant and rounds it to the chosen precision.
### omega_b
**Visual Basic:** `CubicEos.OmegaB(family As Family)` returns `Double`  
**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.  
**Inputs:** `family` (no unit): any Family choice.  
**Result:** The dimensionless co-volume constant.  
**It fails when:** It has no error return.  
**Method:** Selects the family constant and rounds it to the chosen precision.
### m_factor
**Visual Basic:** `CubicEos.MFactor(family As Family, omega As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.  
**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].  
**Result:** The dimensionless factor m.  
**It fails when:** Omega is nonfinite or outside [-1, 3].  
**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.
### alpha
**Visual Basic:** `CubicEos.Alpha(family As Family, omega As Double, tr As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.  
**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.  
**Result:** The dimensionless attraction multiplier.  
**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.  
**Method:** Squares the temperature root factor.
### pure_a
**Visual Basic:** `CubicEos.PureA(family As Family, comp As Component(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.  
**Result:** Attraction a in Pa m⁶/mol².  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Scales the critical attraction parameter by alpha.
### pure_da_dt
**Visual Basic:** `CubicEos.PureDaDt(family As Family, comp As Component(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.  
**Result:** The derivative da/dT in Pa m⁶/(mol² K).  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Differentiates the attraction rule analytically.
### pure_b
**Visual Basic:** `CubicEos.PureB(family As Family, comp As Component(Of Double))` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.  
**Result:** Co-volume b in m³/mol.  
**It fails when:** A component field breaks a stated rule or the result is not finite.  
**Method:** Scales the critical molar volume by the family constant.
### new
**Visual Basic:** `New Mixture(Of Double)(family As Family, comps As Component(Of Double)(), Optional kij As Double() = Nothing)` makes a mixture; `New Component(Of Double)(tc, pc, omega)` makes a substance (`Single` forms use `(Of Single)`)  
**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.  
**Inputs:** `family` (no unit): any Family choice. `comps` (components): at least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `kij` (1): empty for zeros, or n * n finite entries < 1 in row order; exact symmetry and zero diagonal.  
**Result:** A Mixture that borrows the input slices.  
**It fails when:** Components are empty, a component is invalid, or kij breaks a stated rule.  
**Method:** Validates the component fields and interaction table before borrowing them.
### mixture_params
**Visual Basic:** `CubicEos.MixtureParams(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double)` returns `MixParams(Of Double)` (an overload with `Single` gives the f32 form)  
**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.  
**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.
### mixture_d2a_dt2
**Visual Basic:** `CubicEos.MixtureD2aDt2(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.  
**Result:** The second derivative of a in Pa m⁶/(mol² K²).  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.
### reduced
**Visual Basic:** `CubicEos.Reduced(parameters As MixParams(Of Double), t As Double, p As Double)` returns `ReducedValues(Of Double)` (an overload with `Single` gives the f32 form)  
**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.  
**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** Reduced with dimensionless A and B.  
**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.  
**Method:** Scales a and b with temperature, pressure and the gas constant.
### z_roots
**Visual Basic:** `CubicEos.ZRoots(family As Family, a As Double, b As Double)` returns `Roots(Of Double)` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.  
**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.  
**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.  
**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.  
**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.
### z_phase
**Visual Basic:** `CubicEos.ZPhase(family As Family, a As Double, b As Double, phase As Phase)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.  
**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.  
**Result:** One dimensionless compressibility factor Z > B.  
**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.  
**Method:** Selects from z_roots by size or residual Gibbs energy.
### pressure
**Visual Basic:** `CubicEos.Pressure(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, v As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).  
**Result:** Pressure in Pa; the returned finite value can be negative.  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Evaluates the chosen cubic pressure model without volume translation.
### translated_volume
**Visual Basic:** `CubicEos.TranslatedVolume(x As ReadOnlySpan(Of Double), c As ReadOnlySpan(Of Double), v As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.  
**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.  
**Result:** The shifted molar volume in m³/mol; it can be zero or negative.  
**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.  
**Method:** Subtracts the composition-weighted shift from v.
### ln_phi_shift
**Visual Basic:** `CubicEos.LnPhiShift(c As Double, t As Double, p As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.  
**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** An additive dimensionless correction to ln phi.  
**It fails when:** An input breaks a stated rule or the result is not finite.  
**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.
### ln_phi
**Visual Basic:** `CubicEos.LnPhi(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` returns `Double()` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.ResidualEnthalpy(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.ResidualEntropy(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.ResidualGibbs(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, z As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.RachfordRice(z As ReadOnlySpan(Of Double), k As ReadOnlySpan(Of Double))` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.  
**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.  
**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.  
**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.  
**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.
### phase_compositions
**Visual Basic:** `CubicEos.PhaseCompositions(z As ReadOnlySpan(Of Double), k As ReadOnlySpan(Of Double), v As Double)` returns `PhaseCompositionsResult(Of Double)` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.  
**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.  
**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.  
**It fails when:** An input breaks a stated rule or an output value is not finite.  
**Method:** Uses the component amount balance and multiplies liquid fractions by K.
### wilson_k
**Visual Basic:** `CubicEos.WilsonK(comp As Component(Of Double), t As Double, p As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.  
**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** A dimensionless K estimate.  
**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.  
**Method:** Uses the Wilson correlation from supplied critical properties and omega.
### wilson_ln_k
**Visual Basic:** `CubicEos.WilsonLnK(comp As Component(Of Double), t As Double, p As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.  
**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** The dimensionless natural logarithm of the K estimate.  
**It fails when:** A component or state input breaks a stated rule or the result is not finite.  
**Method:** Uses the Wilson correlation from supplied critical properties and omega.
### wilson_pressure
**Visual Basic:** `CubicEos.WilsonPressure(comp As Component(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.  
**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.  
**Result:** An estimated vapor pressure in Pa.  
**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.  
**Method:** Uses the Wilson correlation from supplied critical properties and omega.
### wilson_bubble_pressure
**Visual Basic:** `CubicEos.WilsonBubblePressure(comps As ReadOnlySpan(Of Component(Of Double)), x As ReadOnlySpan(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.  
**Result:** The estimated bubble pressure in Pa.  
**It fails when:** An input breaks a stated rule, no finite result exists.  
**Method:** Combines pure Wilson pressures with composition weights.
### wilson_bubble_temperature
**Visual Basic:** `CubicEos.WilsonBubbleTemperature(comps As ReadOnlySpan(Of Component(Of Double)), x As ReadOnlySpan(Of Double), p As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.  
**Result:** The estimated bubble temperature in K.  
**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.  
**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.
### wilson_dew_pressure
**Visual Basic:** `CubicEos.WilsonDewPressure(comps As ReadOnlySpan(Of Component(Of Double)), y As ReadOnlySpan(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.  
**Result:** The estimated dew pressure in Pa.  
**It fails when:** An input breaks a stated rule, no finite result exists.  
**Method:** Combines pure Wilson pressures with composition weights.
### wilson_dew_temperature
**Visual Basic:** `CubicEos.WilsonDewTemperature(comps As ReadOnlySpan(Of Component(Of Double)), y As ReadOnlySpan(Of Double), p As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.  
**Result:** The estimated dew temperature in K.  
**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.  
**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.
### wilson_vapor_fraction
**Visual Basic:** `CubicEos.WilsonVaporFraction(comps As ReadOnlySpan(Of Component(Of Double)), z As ReadOnlySpan(Of Double), t As Double, p As Double)` returns `WilsonVaporFractionResult(Of Double)` (an overload with `Single` gives the f32 form)  
**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.  
**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].  
**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.  
**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.
### wilson_flash
**Visual Basic:** `CubicEos.WilsonFlash(comps As ReadOnlySpan(Of Component(Of Double)), z As ReadOnlySpan(Of Double), t As Double, p As Double)` returns `WilsonFlashResult(Of Double)` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.PtFlash(mixture As Mixture(Of Double), z As ReadOnlySpan(Of Double), t As Double, p As Double)` returns `PtFlashResult(Of Double)` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.TangentPlaneDistance(mixture As Mixture(Of Double), z As ReadOnlySpan(Of Double), w As ReadOnlySpan(Of Double), t As Double, p As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.StabilityTest(mixture As Mixture(Of Double), z As ReadOnlySpan(Of Double), t As Double, p As Double)` returns `StabilityTestResult(Of Double)` (an overload with `Single` gives the f32 form)  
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
**Visual Basic:** `CubicEos.SaturationPressure(family As Family, comp As Component(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.  
**Result:** Saturation pressure in Pa.  
**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.  
**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.
### saturation_z
**Visual Basic:** `CubicEos.SaturationZ(family As Family, comp As Component(Of Double), t As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.  
**Result:** Two dimensionless Z values in liquid, vapor order.  
**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.  
**Method:** Solves saturation pressure, then selects the smallest and largest roots.
### saturation_temperature
**Visual Basic:** `CubicEos.SaturationTemperature(family As Family, comp As Component(Of Double), p As Double)` returns `Double` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.  
**Result:** Saturation temperature in K.  
**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.  
**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.
### bubble_pressure
**Visual Basic:** `CubicEos.BubblePressure(mixture As Mixture(Of Double), x As ReadOnlySpan(Of Double), t As Double)` returns `BubblePressureResult(Of Double)` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.  
**Result:** Pressure in Pa and the normalized new-phase composition in y.  
**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.  
**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.
### dew_pressure
**Visual Basic:** `CubicEos.DewPressure(mixture As Mixture(Of Double), y As ReadOnlySpan(Of Double), t As Double)` returns `DewPressureResult(Of Double)` (an overload with `Single` gives the f32 form)  
**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.  
**Result:** Pressure in Pa and the normalized new-phase composition in x.  
**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.  
**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.
### pt_flash_stable

**Visual Basic:** `CubicEos.PtFlashStable(mixture As Mixture(Of Double), z As ReadOnlySpan(Of Double), t As Double, p As Double)` returns `PtFlashStableResult(Of Double)`  

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A valid mixture; the feed amounts `z` (finite, not negative, with a sum above 0); `t` (K) and `p` (Pa), both finite and above 0.

**Result:** The vapor fraction, the roots and the iteration count, the phase code, and the liquid and vapor compositions. A feed that the stability check finds stable gives a single phase, a vapor fraction that is not a number, and the feed as both compositions.

**It fails when:** An input is not valid, a property is not available, or the stability check or the split does not converge within 500 steps. The call throws `CubicEosException`.

### alpha_derivs

**Visual Basic:** `CubicEos.AlphaDerivs(form As Integer, f1 As Double, f2 As Double, f3 As Double, tc As Double, t As Double)` returns `Derivatives(Of Double)`  

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

**Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

**It fails when:** The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite. The call throws `CubicEosException`.

### pure_a_derivs

**Visual Basic:** `CubicEos.PureADerivs(family As Family, form As Integer, f1 As Double, f2 As Double, f3 As Double, comp As Component(Of Double), t As Double)` returns `Derivatives(Of Double)`  

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

**Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite. The call throws `CubicEosException`.

### pressure_alpha

**Visual Basic:** `CubicEos.PressureAlpha(family As Family, form As Integer, f1 As Double, f2 As Double, f3 As Double, comp As Component(Of Double), t As Double, v As Double)` returns `Double`  

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

**Result:** The pressure in Pa. A finite negative model pressure can be returned.

**It fails when:** The component, the temperature, a form parameter or the volume is not valid, or a result is not finite. The call throws `CubicEosException`.

### z_alpha

**Visual Basic:** `CubicEos.ZAlpha(family As Family, form As Integer, f1 As Double, f2 As Double, f3 As Double, comp As Component(Of Double), t As Double, p As Double, phase As Phase)` returns `Double`  

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the chosen phase, without unit.

**It fails when:** An input or the root factor is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### ln_phi_alpha

**Visual Basic:** `CubicEos.LnPhiAlpha(family As Family, form As Integer, f1 As Double, f2 As Double, f3 As Double, comp As Component(Of Double), t As Double, p As Double, phase As Phase)` returns `Double`  

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

**It fails when:** An input is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### mixture_pressure_alpha

**Visual Basic:** `CubicEos.MixturePressureAlpha(mixture As Mixture(Of Double), forms As ReadOnlySpan(Of Double), x As ReadOnlySpan(Of Double), t As Double, v As Double)` returns `Double`  

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

**Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

**It fails when:** An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite. The call throws `CubicEosException`.

### mixture_z_alpha

**Visual Basic:** `CubicEos.MixtureZAlpha(mixture As Mixture(Of Double), forms As ReadOnlySpan(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, phase As Phase)` returns `Double`  

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### mixture_ln_phi_alpha

**Visual Basic:** `CubicEos.MixtureLnPhiAlpha(mixture As Mixture(Of Double), forms As ReadOnlySpan(Of Double), x As ReadOnlySpan(Of Double), t As Double, p As Double, phase As Phase)` returns `Double()`  

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### mixtureCheck
**Visual Basic:** `CubicEos.MixtureCheck(mixture As Mixture(Of Double))` returns `void` (an overload with `Single` gives the f32 form)  
**In plain words:** Checks a mixture and throws when it breaks a rule. Every other call that takes a mixture checks it too.
### ph_flash
**Visual Basic:** `CubicEos.PhFlash(mixture As Mixture(Of Double), z As Double(), coefficients As Double(), reference As Double(), p As Double, target As Double, tMin As Double, tMax As Double)` returns `EnergyFlashResult` (T, X, Y, Flash); only the `Double` form is offered  
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.
### ps_flash
**Visual Basic:** `CubicEos.PsFlash(mixture As Mixture(Of Double), z As Double(), coefficients As Double(), reference As Double(), p As Double, target As Double, tMin As Double, tMax As Double)` returns `EnergyFlashResult` (T, X, Y, Flash); only the `Double` form is offered  
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, entropy in J/(mol K), positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.


### critical_point
**Visual Basic:** `CubicEos.CriticalPoint(mixture As Mixture(Of Double), z As Double())` returns `CriticalValues` (T, P, V); only the `Double` form is offered  
**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.


**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.
### critical_point_from
**Visual Basic:** `CubicEos.CriticalPointFrom(mixture As Mixture(Of Double), z As Double(), tGuess As Double, vGuess As Double)` returns `CriticalValues`; only the `Double` form is offered  
**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.


**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.
### phase_envelope
**Visual Basic:** `CubicEos.PhaseEnvelope(mixture As Mixture(Of Double), z As Double(), t As Double, points As Integer)` returns `PhaseEnvelopeResult`; only the `Double` form is offered  
**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.


**Inputs:** A mixture, feed amounts, seed temperature in K, scratch with `(n+2)^2+8*(n+2)+7*n` entries, a point buffer, and a flat composition buffer. Feed amounts must be finite, nonnegative, with positive finite sum. Temperature must be finite and positive.

**Result:** Bubble points with temperature in K, pressure in Pa, dimensionless phase roots, and normalized vapor compositions. The summary marks the highest temperature and pressure among returned samples only. It does not locate a critical point or the global extrema of an envelope.

**It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written.

**Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

### phase_envelope_with_options
**Visual Basic:** `CubicEos.PhaseEnvelopeWithOptions(mixture As Mixture(Of Double), z As Double(), t As Double, branch As EnvelopeBranch, step As Double, points As Integer)` returns `PhaseEnvelopeResult`; only the `Double` form is offered  
**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.


**Inputs:** The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer.

**Result:** A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified.

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.
### full_phase_envelope
**Visual Basic:** `CubicEos.FullPhaseEnvelope(mixture As Mixture(Of Double), z As Double(), t As Double, step As Double, npoints As Integer)` returns `FullPhaseEnvelopeResult`; only the `Double` form is offered  
**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.


**Inputs:** A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point.

**Result:** Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.


Not in this language: deltas, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
