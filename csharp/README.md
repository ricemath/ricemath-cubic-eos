# cubiceos, for C# and .NET
**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)
## In plain words

This package lets a C#, F# or Visual Basic program calculate how gases and liquids behave. You give it the critical temperature, the critical pressure and the acentric factor of each substance. It gives back volumes, fugacities, saturation points and phase splits. The assembly calls the C library of this project, so the numbers are the same as in the other languages.

## Install

You need .NET 10 or newer. Until the package is on NuGet, build it from the source. In a copy of this repository, run these steps:

```text
cargo build --release -p ricemath-cubic-eos-capi
dotnet build csharp/src/RiceMath.CubicEos.csproj
dotnet add <your project> reference csharp/src/RiceMath.CubicEos.csproj
```

Then set the environment variable `RICEMATH_CUBIC_EOS_LIB` to the full path of the C library that `cargo build` made (in `target/release/`), for example `target/release/libricemath_cubic_eos_capi.so` on Linux.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.CubicEos
```

The package will carry the C library for these platforms (in `runtimes/<rid>/native/`): linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not built, so the package has no library for it; on win-arm64 set `RICEMATH_CUBIC_EOS_LIB` to a library that you built.

The project reference in a project file looks like this:

```xml
<ItemGroup>
  <ProjectReference Include="RiceMath.CubicEos.csproj" />
</ItemGroup>
```

The assembly needs no other package. It loads the native library `ricemath_cubic_eos_capi` (`libricemath_cubic_eos_capi.so` on Linux, `libricemath_cubic_eos_capi.dylib` on macOS, `ricemath_cubic_eos_capi.dll` on Windows) in this order:

1. The file named by the environment variable `RICEMATH_CUBIC_EOS_LIB`.
2. The library that comes with the package, next to the assembly.
3. The system search path.

When none of these works, the error message names the variable and the file name it expected.

## Example

```csharp
using System.Globalization;
using RiceMath.CubicEos;

var methane = new Component<double>(190.56, 4.599e6, 0.0115);
double z = CubicEos.ZPhase(Family.Pr, 0.2, 0.03, Phase.Vapor);
Console.WriteLine("Z = " + z.ToString("F4", CultureInfo.InvariantCulture));

try
{
    CubicEos.PureA(Family.Pr, methane, -1.0);
}
catch (CubicEosException e)
{
    Console.WriteLine("error kind: " + e.Kind);
}
```

<!-- expected output of csharp/example/Example.cs -->
```text
Z = 0.8078
error kind: InvalidInput
```

### In F#
```fsharp
open RiceMath.CubicEos

let methane = Component<double>(190.56, 4.599e6, 0.0115)
let z = CubicEos.ZPhase(Family.Pr, 0.2, 0.03, Phase.Vapor)
printfn "Z = %.4f" z
```

### In Visual Basic
```vb
Imports RiceMath.CubicEos

Module Program
    Sub Main()
        Dim z As Double = CubicEos.ZPhase(Family.Pr, 0.2, 0.03, Phase.Vapor)
        Console.WriteLine("Z = " & z.ToString("F4", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## Numbers with an uncertainty

Plain calls do not change. This section is for a caller who knows the spread of each input. Use the same method name, and give one `Measured(value, stdDev)` for each real input, in the order of the plain method. `Measured.Exact(x)` is an exact input. A component is a `Component<Measured>`.

```csharp
double plain = CubicEos.PureA(Family.Pr, methane, 150.0);
var measured = new Component<Measured>(
    new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3), new Measured(0.0115, 0.002));
UncertainResult result = CubicEos.PureA(Family.Pr, measured, new Measured(150.0, 0.5));
```

The result has `Value` (the same bits as the plain result), `StdDev`, `Gradient` and `Warnings`. A method with more than one output gives an array of results. An output that jumps across a seam has `IsAvailable` false, and reading its `Value` throws `CubicEosException` with the reason. A `StdDev` that is negative, infinite or NaN throws an exception of kind `BadStdDev`. The method with the ending `Propagate` takes spans and an optional correlation matrix.

When an input is within 2 standard deviations of its range limit, the call returns the full result and a warning that names the input:

```text
plain a: 0.272155
measured a: 0.272155 +/- 0.00049
near limit: near_limit: an input is near a limit or a corner of the formula (input t)
```

## Errors

A call that the library rejects throws `CubicEosException`. Read these properties of it:

- `Kind` is an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
- `Field` is the name of the input that broke a rule, and `Reason` says why in plain words.
- `Position` is the zero-based position of that input in the C call, or `null`.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` carry numbers when the library sets them; each is `null` when it is not set.

```csharp
try
{
    CubicEos.PureA(Family.Pr, methane, -1.0);
}
catch (CubicEosException e)
{
    Console.WriteLine(e.Kind + ": " + e.Field + " " + e.Reason);
}
```

The status code of the C library never reaches your code as a number. The process does not stop: catch the exception and go on.

## How to call

- Each function is a static method of `CubicEos`. Names are PascalCase.
- Numbers are `double`. Where the library has an f32 form, the same method name takes `float` arguments and gives `float` results. Methods whose inputs do not tell the two forms apart end in `F32` (`OmegaAF32`, `OmegaBF32`).
- A list of numbers is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`. A substance is a `Component<double>(Tc, Pc, Omega)` and a mixture is a `Mixture<double>(Family, Comps, Kij)`; `Kij` is a row-major n by n array or `null` for no interactions. The f32 forms use `float` in place of `double`.
- A result with several parts is a `readonly record struct`, for example `Roots<double>`.
- Every call uses its own memory and keeps none after it. The methods keep no state and are safe on several threads.
- The C library has no callbacks, so no method takes a delegate.
- Units: K, Pa, m^3/mol, Pa m^6/mol^2, J/mol, J/(mol K).

Not in C#: `rm_cubiceos_error_kind` and `rm_cubiceos_error_kind_name`. They turn a status code into a kind or a name, and a status code never goes back to the caller; the exception holds the kind instead.

Not in C#: `rm_cubiceos_ph_flash_f32`, `rm_cubiceos_ps_flash_f32`, `rm_cubiceos_critical_point_f32`, `rm_cubiceos_critical_point_from_f32`, `rm_cubiceos_phase_envelope_f32`, `rm_cubiceos_phase_envelope_with_options_f32`, `rm_cubiceos_full_phase_envelope_f32` and `rm_cubiceos_phase_envelope_size`. The C# methods `PhFlash`, `PsFlash`, `CriticalPoint`, `CriticalPointFrom`, `PhaseEnvelope`, `PhaseEnvelopeWithOptions` and `FullPhaseEnvelope` take `double` only, so the `_f32` form has no method. The methods size their own buffers, so `rm_cubiceos_phase_envelope_size` has no method.

Not in C#: `rm_cubiceos_alpha_derivs_ratio`, `rm_cubiceos_alpha_derivs_i64`, `rm_cubiceos_m_factor_ratio`, `rm_cubiceos_m_factor_i64`, `rm_cubiceos_alpha_ratio`, `rm_cubiceos_alpha_i64`, `rm_cubiceos_z_roots_ratio`, `rm_cubiceos_z_roots_i64`, `rm_cubiceos_ln_phi_shift_ratio`, `rm_cubiceos_ln_phi_shift_i64`: the forms of this language come with its own task.

## Functions

### omega_a
**C#:** `CubicEos.OmegaA(Family family)` returns `double`  
**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.  
**Inputs:** `family` (no unit): any Family choice.  
**Result:** The dimensionless attraction constant.  
**It fails when:** It has no error return.  
**Method:** Selects the family constant and rounds it to the chosen precision.
### omega_b
**C#:** `CubicEos.OmegaB(Family family)` returns `double`  
**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.  
**Inputs:** `family` (no unit): any Family choice.  
**Result:** The dimensionless co-volume constant.  
**It fails when:** It has no error return.  
**Method:** Selects the family constant and rounds it to the chosen precision.
### m_factor
**C#:** `CubicEos.MFactor(Family family, double omega)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.  
**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].  
**Result:** The dimensionless factor m.  
**It fails when:** Omega is nonfinite or outside [-1, 3].  
**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.
### alpha
**C#:** `CubicEos.Alpha(Family family, double omega, double tr)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.  
**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.  
**Result:** The dimensionless attraction multiplier.  
**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.  
**Method:** Squares the temperature root factor.
### pure_a
**C#:** `CubicEos.PureA(Family family, Component<double> comp, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.  
**Result:** Attraction a in Pa m⁶/mol².  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Scales the critical attraction parameter by alpha.
### pure_da_dt
**C#:** `CubicEos.PureDaDt(Family family, Component<double> comp, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.  
**Result:** The derivative da/dT in Pa m⁶/(mol² K).  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Differentiates the attraction rule analytically.
### pure_b
**C#:** `CubicEos.PureB(Family family, Component<double> comp)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.  
**Result:** Co-volume b in m³/mol.  
**It fails when:** A component field breaks a stated rule or the result is not finite.  
**Method:** Scales the critical molar volume by the family constant.
### new
**C#:** `new Mixture<double>(Family family, Component<double>[] comps, double[]? kij = null)` makes a mixture; `Component<double>(tc, pc, omega)` makes a substance (`float` forms use `<float>`)  
**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.  
**Inputs:** `family` (no unit): any Family choice. `comps` (components): at least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `kij` (1): empty for zeros, or n * n finite entries < 1 in row order; exact symmetry and zero diagonal.  
**Result:** A Mixture that borrows the input slices.  
**It fails when:** Components are empty, a component is invalid, or kij breaks a stated rule.  
**Method:** Validates the component fields and interaction table before borrowing them.
### mixture_params
**C#:** `CubicEos.MixtureParams(Mixture<double> mixture, ReadOnlySpan<double> x, double t)` returns `MixParams<double>` (an overload with `float` gives the f32 form)  
**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.  
**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.
### mixture_d2a_dt2
**C#:** `CubicEos.MixtureD2aDt2(Mixture<double> mixture, ReadOnlySpan<double> x, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.  
**Result:** The second derivative of a in Pa m⁶/(mol² K²).  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.
### reduced
**C#:** `CubicEos.Reduced(MixParams<double> parameters, double t, double p)` returns `ReducedValues<double>` (an overload with `float` gives the f32 form)  
**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.  
**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** Reduced with dimensionless A and B.  
**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.  
**Method:** Scales a and b with temperature, pressure and the gas constant.
### z_roots
**C#:** `CubicEos.ZRoots(Family family, double a, double b)` returns `Roots<double>` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.  
**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.  
**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.  
**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.  
**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.
### z_phase
**C#:** `CubicEos.ZPhase(Family family, double a, double b, Phase phase)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.  
**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.  
**Result:** One dimensionless compressibility factor Z > B.  
**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.  
**Method:** Selects from z_roots by size or residual Gibbs energy.
### pressure
**C#:** `CubicEos.Pressure(Mixture<double> mixture, ReadOnlySpan<double> x, double t, double v)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).  
**Result:** Pressure in Pa; the returned finite value can be negative.  
**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.  
**Method:** Evaluates the chosen cubic pressure model without volume translation.
### translated_volume
**C#:** `CubicEos.TranslatedVolume(ReadOnlySpan<double> x, ReadOnlySpan<double> c, double v)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.  
**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.  
**Result:** The shifted molar volume in m³/mol; it can be zero or negative.  
**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.  
**Method:** Subtracts the composition-weighted shift from v.
### ln_phi_shift
**C#:** `CubicEos.LnPhiShift(double c, double t, double p)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.  
**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** An additive dimensionless correction to ln phi.  
**It fails when:** An input breaks a stated rule or the result is not finite.  
**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.
### ln_phi
**C#:** `CubicEos.LnPhi(Mixture<double> mixture, ReadOnlySpan<double> x, double t, double p, double z)` returns `double[]` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.ResidualEnthalpy(Mixture<double> mixture, ReadOnlySpan<double> x, double t, double p, double z)` returns `double` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.ResidualEntropy(Mixture<double> mixture, ReadOnlySpan<double> x, double t, double p, double z)` returns `double` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.ResidualGibbs(Mixture<double> mixture, ReadOnlySpan<double> x, double t, double p, double z)` returns `double` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.RachfordRice(ReadOnlySpan<double> z, ReadOnlySpan<double> k)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.  
**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.  
**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.  
**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.  
**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.
### phase_compositions
**C#:** `CubicEos.PhaseCompositions(ReadOnlySpan<double> z, ReadOnlySpan<double> k, double v)` returns `PhaseCompositionsResult<double>` (an overload with `float` gives the f32 form)  
**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.  
**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.  
**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.  
**It fails when:** An input breaks a stated rule or an output value is not finite.  
**Method:** Uses the component amount balance and multiplies liquid fractions by K.
### wilson_k
**C#:** `CubicEos.WilsonK(Component<double> comp, double t, double p)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.  
**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** A dimensionless K estimate.  
**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.  
**Method:** Uses the Wilson correlation from supplied critical properties and omega.
### wilson_ln_k
**C#:** `CubicEos.WilsonLnK(Component<double> comp, double t, double p)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.  
**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.  
**Result:** The dimensionless natural logarithm of the K estimate.  
**It fails when:** A component or state input breaks a stated rule or the result is not finite.  
**Method:** Uses the Wilson correlation from supplied critical properties and omega.
### wilson_pressure
**C#:** `CubicEos.WilsonPressure(Component<double> comp, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.  
**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.  
**Result:** An estimated vapor pressure in Pa.  
**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.  
**Method:** Uses the Wilson correlation from supplied critical properties and omega.
### wilson_bubble_pressure
**C#:** `CubicEos.WilsonBubblePressure(ReadOnlySpan<Component<double>> comps, ReadOnlySpan<double> x, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.  
**Result:** The estimated bubble pressure in Pa.  
**It fails when:** An input breaks a stated rule, no finite result exists.  
**Method:** Combines pure Wilson pressures with composition weights.
### wilson_bubble_temperature
**C#:** `CubicEos.WilsonBubbleTemperature(ReadOnlySpan<Component<double>> comps, ReadOnlySpan<double> x, double p)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.  
**Result:** The estimated bubble temperature in K.  
**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.  
**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.
### wilson_dew_pressure
**C#:** `CubicEos.WilsonDewPressure(ReadOnlySpan<Component<double>> comps, ReadOnlySpan<double> y, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.  
**Result:** The estimated dew pressure in Pa.  
**It fails when:** An input breaks a stated rule, no finite result exists.  
**Method:** Combines pure Wilson pressures with composition weights.
### wilson_dew_temperature
**C#:** `CubicEos.WilsonDewTemperature(ReadOnlySpan<Component<double>> comps, ReadOnlySpan<double> y, double p)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.  
**Result:** The estimated dew temperature in K.  
**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.  
**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.
### wilson_vapor_fraction
**C#:** `CubicEos.WilsonVaporFraction(ReadOnlySpan<Component<double>> comps, ReadOnlySpan<double> z, double t, double p)` returns `WilsonVaporFractionResult<double>` (an overload with `float` gives the f32 form)  
**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.  
**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.  
**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].  
**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.  
**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.
### wilson_flash
**C#:** `CubicEos.WilsonFlash(ReadOnlySpan<Component<double>> comps, ReadOnlySpan<double> z, double t, double p)` returns `WilsonFlashResult<double>` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.PtFlash(Mixture<double> mixture, ReadOnlySpan<double> z, double t, double p)` returns `PtFlashResult<double>` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.TangentPlaneDistance(Mixture<double> mixture, ReadOnlySpan<double> z, ReadOnlySpan<double> w, double t, double p)` returns `double` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.StabilityTest(Mixture<double> mixture, ReadOnlySpan<double> z, double t, double p)` returns `StabilityTestResult<double>` (an overload with `float` gives the f32 form)  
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
**C#:** `CubicEos.SaturationPressure(Family family, Component<double> comp, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.  
**Result:** Saturation pressure in Pa.  
**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.  
**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.
### saturation_z
**C#:** `CubicEos.SaturationZ(Family family, Component<double> comp, double t)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.  
**Result:** Two dimensionless Z values in liquid, vapor order.  
**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.  
**Method:** Solves saturation pressure, then selects the smallest and largest roots.
### saturation_temperature
**C#:** `CubicEos.SaturationTemperature(Family family, Component<double> comp, double p)` returns `double` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.  
**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.  
**Result:** Saturation temperature in K.  
**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.  
**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.
### bubble_pressure
**C#:** `CubicEos.BubblePressure(Mixture<double> mixture, ReadOnlySpan<double> x, double t)` returns `BubblePressureResult<double>` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.  
**Result:** Pressure in Pa and the normalized new-phase composition in y.  
**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.  
**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.
### dew_pressure
**C#:** `CubicEos.DewPressure(Mixture<double> mixture, ReadOnlySpan<double> y, double t)` returns `DewPressureResult<double>` (an overload with `float` gives the f32 form)  
**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.  
**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.  
**Result:** Pressure in Pa and the normalized new-phase composition in x.  
**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.  
**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.
### pt_flash_stable

**C#:** `CubicEos.PtFlashStable(Mixture<double> mixture, ReadOnlySpan<double> z, double t, double p)` returns `PtFlashStableResult<double>`  

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A valid mixture; the feed amounts `z` (finite, not negative, with a sum above 0); `t` (K) and `p` (Pa), both finite and above 0.

**Result:** The vapor fraction, the roots and the iteration count, the phase code, and the liquid and vapor compositions. A feed that the stability check finds stable gives a single phase, a vapor fraction that is not a number, and the feed as both compositions.

**It fails when:** An input is not valid, a property is not available, or the stability check or the split does not converge within 500 steps. The call throws `CubicEosException`.

### alpha_derivs

**C#:** `CubicEos.AlphaDerivs(int form, double f1, double f2, double f3, double tc, double t)` returns `Derivatives<double>`  

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

**Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

**It fails when:** The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite. The call throws `CubicEosException`.

### pure_a_derivs

**C#:** `CubicEos.PureADerivs(Family family, int form, double f1, double f2, double f3, Component<double> comp, double t)` returns `Derivatives<double>`  

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

**Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite. The call throws `CubicEosException`.

### pressure_alpha

**C#:** `CubicEos.PressureAlpha(Family family, int form, double f1, double f2, double f3, Component<double> comp, double t, double v)` returns `double`  

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

**Result:** The pressure in Pa. A finite negative model pressure can be returned.

**It fails when:** The component, the temperature, a form parameter or the volume is not valid, or a result is not finite. The call throws `CubicEosException`.

### z_alpha

**C#:** `CubicEos.ZAlpha(Family family, int form, double f1, double f2, double f3, Component<double> comp, double t, double p, Phase phase)` returns `double`  

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the chosen phase, without unit.

**It fails when:** An input or the root factor is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### ln_phi_alpha

**C#:** `CubicEos.LnPhiAlpha(Family family, int form, double f1, double f2, double f3, Component<double> comp, double t, double p, Phase phase)` returns `double`  

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

**It fails when:** An input is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### mixture_pressure_alpha

**C#:** `CubicEos.MixturePressureAlpha(Mixture<double> mixture, ReadOnlySpan<double> forms, ReadOnlySpan<double> x, double t, double v)` returns `double`  

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

**Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

**It fails when:** An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite. The call throws `CubicEosException`.

### mixture_z_alpha

**C#:** `CubicEos.MixtureZAlpha(Mixture<double> mixture, ReadOnlySpan<double> forms, ReadOnlySpan<double> x, double t, double p, Phase phase)` returns `double`  

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### mixture_ln_phi_alpha

**C#:** `CubicEos.MixtureLnPhiAlpha(Mixture<double> mixture, ReadOnlySpan<double> forms, ReadOnlySpan<double> x, double t, double p, Phase phase)` returns `double[]`  

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call throws `CubicEosException`.

### mixtureCheck
**C#:** `CubicEos.MixtureCheck(Mixture<double> mixture)` returns `void` (an overload with `float` gives the f32 form)  
**In plain words:** Checks a mixture and throws when it breaks a rule. Every other call that takes a mixture checks it too.
### ph_flash
**C#:** `CubicEos.PhFlash(Mixture<double> mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax)` returns `EnergyFlashResult` (T, X, Y, Flash); only the `double` form is offered  
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.
### ps_flash
**C#:** `CubicEos.PsFlash(Mixture<double> mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax)` returns `EnergyFlashResult` (T, X, Y, Flash); only the `double` form is offered  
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
**C#:** `CubicEos.CriticalPoint(Mixture<double> mixture, double[] z)` returns `CriticalValues` (T, P, V); only the `double` form is offered  
**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.


**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.
### critical_point_from
**C#:** `CubicEos.CriticalPointFrom(Mixture<double> mixture, double[] z, double tGuess, double vGuess)` returns `CriticalValues`; only the `double` form is offered  
**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.


**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.
### phase_envelope
**C#:** `CubicEos.PhaseEnvelope(Mixture<double> mixture, double[] z, double t, int points)` returns `PhaseEnvelopeResult`; only the `double` form is offered  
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
**C#:** `CubicEos.PhaseEnvelopeWithOptions(Mixture<double> mixture, double[] z, double t, EnvelopeBranch branch, double step, int points)` returns `PhaseEnvelopeResult`; only the `double` form is offered  
**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.


**Inputs:** The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer.

**Result:** A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified.

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.
### full_phase_envelope
**C#:** `CubicEos.FullPhaseEnvelope(Mixture<double> mixture, double[] z, double t, double step, int npoints)` returns `FullPhaseEnvelopeResult`; only the `double` form is offered  
**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.


**Inputs:** A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point.

**Result:** Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

## Excess-Gibbs mixing rules and asymmetric interaction matrices

Import from `mixing_ge`. Call `value` on a KijModel; `new` makes a KijModel or a MixtureGe.

Not in this language: deltas, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

## Release notes

- 0.1.2: first release of the C# package. It covers every function of the C library that can be called from .NET, with `double` and `float` forms.

More on GitHub: https://github.com/ricemath/ricemath-cubic-eos/tree/main/csharp

## Validation and buffer helpers

Call `CubicEos.PhaseEnvelopeSize(n, points)` to get the required real buffer lengths as `(Points, Incipient)`. It calls `rm_cubiceos_phase_envelope_size`; invalid component counts, zero points, overflow and buffer capacity violations throw `CubicEosException`.

## Technical notes

- The tests are a console program that returns a non-zero exit code on a failure. They replay the results of the library for every test row, check that every function of the header has a method or a reason on this page, check rejected input, and call the library from 4 threads.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

