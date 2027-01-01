# cubiceos, for Java
**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)
## In plain words

This package lets a Java program calculate how gases and liquids behave. You give it the critical temperature, the critical pressure and the acentric factor of each substance. It gives back volumes, fugacities, saturation points and phase splits. The package calls the C library of this project, so the numbers are the same as in the other languages.

## Install

You need Java 22 or newer. Until the package is on Maven Central, build it from the source. In a copy of this repository, run these steps:

```text
cargo build --release -p ricemath-cubic-eos-capi
javac --release 22 -d out java/src/main/java/com/ricemath/cubiceos/*.java
jar --create --file ricemath-cubic-eos.jar -C out .
java --enable-native-access=ALL-UNNAMED -Dricemath.cubic-eos.lib=target/release/libricemath_cubic_eos_capi.so -cp ricemath-cubic-eos.jar:. Example
```

The system property `ricemath.cubic-eos.lib` names the C library that `cargo build` made. On macOS the file is `libricemath_cubic_eos_capi.dylib`. On Windows it is `ricemath_cubic_eos_capi.dll`, and the classpath uses `;`.

When the package is on Maven Central, this command installs it. Add the dependency with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-cubic-eos</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or with Gradle:

```gradle
implementation("com.ricemath:ricemath-cubic-eos:0.1.2")
```

The jar includes the C library for Linux (x86_64 and aarch64, glibc), macOS (x86_64 and aarch64),
and Windows (x86_64). It extracts the library into a private temporary folder, loads it, then
closes and removes it when the Java process exits normally. Windows aarch64 is not bundled.
An unsupported platform error names the platform and the override property.

Run your program with `--enable-native-access=ALL-UNNAMED`:

```text
java --enable-native-access=ALL-UNNAMED -cp ricemath-cubic-eos-0.1.2.jar:. Example
```

On Windows, use `;` instead of `:` in the classpath. No separate C installation is needed.
To use a different C library, set the system property `ricemath.cubic-eos.lib` to its full path,
or set `RICEMATH_CUBIC_EOS_LIB`. The property takes precedence over the environment variable;
both take precedence over the jar.
The Maven workflow builds and replays one jar on all five native platforms. A manual run only
builds and tests. Publishing requires a matching `v*` tag and the `maven-central` environment,
with `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `MAVEN_GPG_KEY` (armored private key),
and `MAVEN_GPG_PASSPHRASE` secrets. An existing Central version is left unchanged.

## Example

This program flashes a mixture of methane and ethane at 250 K and 2 MPa, reads one pure-substance value, and then shows a rejected input. It is the file `java/example/Example.java`.

```java
import com.ricemath.cubiceos.Cubiceos;
import com.ricemath.cubiceos.CubicEosException;
import com.ricemath.cubiceos.Family;

public final class Example {
    private Example() {}

    public static void main(String[] args) {
        Cubiceos.Component methane = new Cubiceos.Component(190.56, 4.599e6, 0.011);
        Cubiceos.Component ethane = new Cubiceos.Component(305.32, 4.872e6, 0.099);
        Cubiceos.Mixture mixture = new Cubiceos.Mixture(Family.PR, new Cubiceos.Component[] {methane, ethane}, null);
        double[] feed = {0.5, 0.5};
        Cubiceos.Flash flash = Cubiceos.ptFlash(mixture, feed, 250.0, 2.0e6);
        System.out.printf("phase %s, vapor fraction %.4f%n", flash.phase(), flash.v());
        System.out.printf("liquid x = %.4f %.4f%n", flash.x()[0], flash.x()[1]);
        System.out.printf("vapor  y = %.4f %.4f%n", flash.y()[0], flash.y()[1]);
        System.out.printf("pure a of methane at 250 K: %.5f Pa m^6/mol^2%n", Cubiceos.pureA(Family.PR, methane, 250.0));
        try {
            Cubiceos.pureB(Family.PR, new Cubiceos.Component(-1.0, 4.599e6, 0.011));
        } catch (CubicEosException e) {
            System.out.println("kind " + e.kind() + ", argument " + e.argumentPosition() + ", field " + e.field());
            System.out.println("reason: " + e.reason());
        }
    }
}
```

<!-- expected output of java/example/Example.java -->
```text
phase VAPOR, vapor fraction 1.0000
liquid x = 0.5000 0.5000
vapor  y = 0.5000 0.5000
pure a of methane at 250 K: 0.22197 Pa m^6/mol^2
kind INVALID_INPUT, argument 1, field tc
reason: must be finite and greater than 0
```

## Errors

A call that the library rejects throws `CubicEosException`, an unchecked exception. Read these parts of it:

- `kind()` is an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `field()` is the name of the input that broke a rule, and `reason()` says why in plain words.
- `argumentPosition()` is the zero-based position of that input in the C call, or -1.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` carry numbers when the library sets them. Check `hasExpected()`, `hasFound()`, `hasIndex()`, `hasExpectedValue()` and `hasFoundValue()` first.

The status code of the C library never reaches your code as a number. The process does not stop: catch the exception and go on.

## How to call

- Each function is a static method of `Cubiceos`. Names are lowerCamelCase.
- Numbers are `double`. Where the library has an f32 form, the same method name takes `float` arguments and gives `float` results. Methods whose inputs do not tell the two forms apart end in `F32` (`omegaAF32`, `omegaBF32`).
- A list of numbers is a `double[]` or a `float[]`. A substance is a `Cubiceos.Component(tc, pc, omega)` and a mixture is a `Cubiceos.Mixture(family, comps, kij)`; `kij` is a row-major n by n array or `null` for no interactions. The f32 forms are `ComponentF32` and `MixtureF32`.
- A result with several parts is a `record`, for example `Cubiceos.Flash`.
- Every call uses its own memory and keeps none after it. The methods keep no state and are safe on several threads.
- The C library has no callbacks, so no method takes a functional interface.
- Units: K, Pa, m^3/mol, Pa m^6/mol^2, J/mol, J/(mol K).

Not in Java: `rm_cubiceos_error_kind` and `rm_cubiceos_error_kind_name`. They turn a status code into a kind or a name, and a status code never goes back to the caller; the exception holds the kind instead.

Not in Java: `rm_cubiceos_ph_flash_f32`, `rm_cubiceos_ps_flash_f32`, `rm_cubiceos_critical_point_f32`, `rm_cubiceos_critical_point_from_f32`, `rm_cubiceos_phase_envelope_f32`, `rm_cubiceos_phase_envelope_with_options_f32`, `rm_cubiceos_full_phase_envelope_f32` and `rm_cubiceos_phase_envelope_size`. The Java methods `phFlash`, `psFlash`, `criticalPoint`, `criticalPointFrom`, `phaseEnvelope`, `phaseEnvelopeWithOptions` and `fullPhaseEnvelope` take `double` only, so the `_f32` form has no method. The methods size their own buffers, so `rm_cubiceos_phase_envelope_size` has no method.

Not in Java: `rm_cubiceos_alpha_derivs_ratio`, `rm_cubiceos_alpha_derivs_i64`, `rm_cubiceos_m_factor_ratio`, `rm_cubiceos_m_factor_i64`, `rm_cubiceos_alpha_ratio`, `rm_cubiceos_alpha_i64`, `rm_cubiceos_z_roots_ratio`, `rm_cubiceos_z_roots_i64`, `rm_cubiceos_ln_phi_shift_ratio`, `rm_cubiceos_ln_phi_shift_i64`: the forms of this language come with its own task.

## Uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

Plain calls do not change. Every call that you wrote before keeps its signature, its `double` and `float` types, its result bits and its error messages, and it does no extra work. You add nothing to use it.

A second form of a scoped method takes `Measured` inputs, each a value with a standard deviation, and returns an `UncertainResult` with `value()`, `stdDev()`, `gradient()` and `warnings()`. The method name is the same. Here are the two calls side by side. It is the file `java/example/UncertaintyExample.java`.

```java
import com.ricemath.cubiceos.Cubiceos;
import com.ricemath.cubiceos.Family;
import com.ricemath.cubiceos.Measured;
import com.ricemath.cubiceos.UncertainResult;

public final class UncertaintyExample {
    private UncertaintyExample() {}

    public static void main(String[] args) {
        Cubiceos.Component methane = new Cubiceos.Component(190.56, 4.599e6, 0.011);
        double plain = Cubiceos.pureA(Family.PR, methane, 250.0);
        UncertainResult measured = Cubiceos.pureA(Family.PR, new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3),
                new Measured(0.011, 0.002), new Measured(250.0, 0.1));
        System.out.printf("plain a: %.5f%n", plain);
        System.out.printf("measured a: %.5f +- %.5f%n", measured.value(), measured.stdDev());
        System.out.printf("same value: %b, inputs in gradient: %d%n", plain == measured.value(), measured.gradient().length);
    }
}
```

<!-- expected output of java/example/UncertaintyExample.java -->
```text
plain a: 0.22197
measured a: 0.22197 +- 0.00035
same value: true, inputs in gradient: 4
```

Each scoped method also has a `...Propagate` form that takes arrays of values and standard deviations and an optional correlation matrix. A result that has no value throws `CubicEosException` with kind `NO_VALUE` when you read `value()`. A result near a corner or an input limit carries a `near_limit` warning.

## Functions

The method of each function is shown above its text. Result records and component types are nested in `Cubiceos`.
### omega_a

**Java:** `Cubiceos.omegaA(Family family)` returns `double` (`omegaAF32` for float)

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### omega_b

**Java:** `Cubiceos.omegaB(Family family)` returns `double` (`omegaBF32` for float)

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### m_factor

**Java:** `Cubiceos.mFactor(Family family, double omega)` returns `double`

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3].

**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### alpha

**Java:** `Cubiceos.alpha(Family family, double omega, double tr)` returns `double`

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.

**Method:** Squares the temperature root factor.

### pure_a

**Java:** `Cubiceos.pureA(Family family, Component comp, double t)` returns `double`

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Scales the critical attraction parameter by alpha.

### pure_da_dt

**Java:** `Cubiceos.pureDaDt(Family family, Component comp, double t)` returns `double`

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the attraction rule analytically.

### pure_b

**Java:** `Cubiceos.pureB(Family family, Component comp)` returns `double`

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite.

**Method:** Scales the critical molar volume by the family constant.

### new

**Java:** `new Cubiceos.Mixture(Family family, Cubiceos.Component[] comps, double[] kij)`

**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

**Inputs:** `family` (no unit): any Family choice. `comps` (components): at least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `kij` (1): empty for zeros, or n * n finite entries < 1 in row order; exact symmetry and zero diagonal.

**Result:** A Mixture that borrows the input slices.

**It fails when:** Components are empty, a component is invalid, or kij breaks a stated rule.

**Method:** Validates the component fields and interaction table before borrowing them.

### mixture_params

**Java:** `Cubiceos.mixtureParams(Mixture mixture, double[] x, double t)` returns `MixParams`

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### mixture_d2a_dt2

**Java:** `Cubiceos.mixtureD2aDt2(Mixture mixture, double[] x, double t)` returns `double`

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### reduced

**Java:** `Cubiceos.reduced(MixParams params, double t, double p)` returns `Reduced`

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.

**Method:** Scales a and b with temperature, pressure and the gas constant.

### z_roots

**Java:** `Cubiceos.zRoots(Family family, double a, double b)` returns `Roots`

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### z_phase

**Java:** `Cubiceos.zPhase(Family family, double a, double b, Phase phase)` returns `double`

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Selects from z_roots by size or residual Gibbs energy.

### pressure

**Java:** `Cubiceos.pressure(Mixture mixture, double[] x, double t, double v)` returns `double`

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Evaluates the chosen cubic pressure model without volume translation.

### translated_volume

**Java:** `Cubiceos.translatedVolume(double[] x, double[] c, double v)` returns `double`

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.

**Method:** Subtracts the composition-weighted shift from v.

### ln_phi_shift

**Java:** `Cubiceos.lnPhiShift(double c, double t, double p)` returns `double`

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite.

**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### ln_phi

**Java:** `Cubiceos.lnPhi(Mixture mixture, double[] x, double t, double p, double z)` returns `double[]`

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

**Java:** `Cubiceos.residualEnthalpy(Mixture mixture, double[] x, double t, double p, double z)` returns `double`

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

**Java:** `Cubiceos.residualEntropy(Mixture mixture, double[] x, double t, double p, double z)` returns `double`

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

**Java:** `Cubiceos.residualGibbs(Mixture mixture, double[] x, double t, double p, double z)` returns `double`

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

**Java:** `Cubiceos.rachfordRice(double[] z, double[] k)` returns `double`

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.

**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### phase_compositions

**Java:** `Cubiceos.phaseCompositions(double[] z, double[] k, double v)` returns `PhaseCompositions`

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite.

**Method:** Uses the component amount balance and multiplies liquid fractions by K.

### wilson_k

**Java:** `Cubiceos.wilsonK(Component comp, double t, double p)` returns `double`

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_ln_k

**Java:** `Cubiceos.wilsonLnK(Component comp, double t, double p)` returns `double`

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_pressure

**Java:** `Cubiceos.wilsonPressure(Component comp, double t)` returns `double`

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_bubble_pressure

**Java:** `Cubiceos.wilsonBubblePressure(Component[] comps, double[] x, double t)` returns `double`

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_bubble_temperature

**Java:** `Cubiceos.wilsonBubbleTemperature(Component[] comps, double[] x, double p)` returns `double`

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_dew_pressure

**Java:** `Cubiceos.wilsonDewPressure(Component[] comps, double[] y, double t)` returns `double`

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_dew_temperature

**Java:** `Cubiceos.wilsonDewTemperature(Component[] comps, double[] y, double p)` returns `double`

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_vapor_fraction

**Java:** `Cubiceos.wilsonVaporFraction(Component[] comps, double[] z, double t, double p)` returns `VaporFraction`

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### wilson_flash

**Java:** `Cubiceos.wilsonFlash(Component[] comps, double[] z, double t, double p)` returns `WilsonFlash`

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

**Java:** `Cubiceos.ptFlash(Mixture mixture, double[] z, double t, double p)` returns `Flash`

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

**Java:** `Cubiceos.tangentPlaneDistance(Mixture mixture, double[] z, double[] w, double t, double p)` returns `double`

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

**Java:** `Cubiceos.stabilityTest(Mixture mixture, double[] z, double t, double p)` returns `Stability`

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

**Java:** `Cubiceos.saturationPressure(Family family, Component comp, double t)` returns `double`

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### saturation_z

**Java:** `Cubiceos.saturationZ(Family family, Component comp, double t)` returns `double[]`

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves saturation pressure, then selects the smallest and largest roots.

### saturation_temperature

**Java:** `Cubiceos.saturationTemperature(Family family, Component comp, double p)` returns `double`

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### bubble_pressure

**Java:** `Cubiceos.bubblePressure(Mixture mixture, double[] x, double t)` returns `BubblePressure`

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### dew_pressure

**Java:** `Cubiceos.dewPressure(Mixture mixture, double[] y, double t)` returns `DewPressure`

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### mixtureCheck

**Java:** `Cubiceos.mixtureCheck(Mixture mixture)` returns nothing

**In plain words:** Checks a mixture and throws when it breaks a rule. Every other call that takes a mixture checks it too.
### ph_flash
**Java:** `Cubiceos.phFlash(Mixture mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax)` returns `EnergyFlash` (t and a `Flash` with x and y); only the `double` form is offered  
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.
### ps_flash
**Java:** `Cubiceos.psFlash(Mixture mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax)` returns `EnergyFlash`; only the `double` form is offered  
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
**Java:** `Cubiceos.criticalPoint(Mixture mixture, double[] z)` returns `CriticalPoint` (t, p, v); only the `double` form is offered  
**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.


**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.
### critical_point_from
**Java:** `Cubiceos.criticalPointFrom(Mixture mixture, double[] z, double tGuess, double vGuess)` returns `CriticalPoint`; only the `double` form is offered  
**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.


**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.
### phase_envelope
**Java:** `Cubiceos.phaseEnvelope(Mixture mixture, double[] z, double t, int points)` returns `PhaseEnvelope`; only the `double` form is offered  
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
**Java:** `Cubiceos.phaseEnvelopeWithOptions(Mixture mixture, double[] z, double t, EnvelopeBranch branch, double step, int points)` returns `PhaseEnvelope`; only the `double` form is offered  
**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.


**Inputs:** The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer.

**Result:** A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified.

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.
### full_phase_envelope
**Java:** `Cubiceos.fullPhaseEnvelope(Mixture mixture, double[] z, double t, double step, int npoints)` returns `FullPhaseEnvelope`; only the `double` form is offered  
**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.


**Inputs:** A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point.

**Result:** Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

## Excess-Gibbs mixing rules and asymmetric interaction matrices

Import from `mixing_ge`. Call `value` on a KijModel; `new` makes a KijModel or a MixtureGe.

Not in this language: deltas, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

## Release notes

- 0.1.2: first release of the Java package. It covers every function of the C library that can be called from Java, with `double` and `float` forms.

### pt_flash_stable

`Cubiceos.ptFlashStable(mixture, z, t, p)` returns `Flash`.
The overload with `MixtureF32`, `float[]` and `float` inputs returns `FlashF32`.

```java
var c = new Cubiceos.Component(190.6, 4.6e6, 0.011);
var m = new Cubiceos.Mixture(Family.PR, new Cubiceos.Component[]{c}, null);
var f = Cubiceos.ptFlashStable(m, new double[]{1.0}, 300.0, 1e5);
System.out.println(f.phase()); // SINGLE
```

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A mixture with at most 64 components, nonnegative feed amounts with positive sum,
finite positive temperature `t` in K and pressure `p` in Pa. The C composition buffers
need at least n entries each. The C detail pointer may be null. Scratch is internal.

**Result:** Dimensionless vapor fraction and roots, phase code, iteration count, and
normalized liquid and vapor compositions. A nonnegative stability screen returns
Single (C code 3), NaN vapor fraction and the feed in both compositions.

**It fails when:** Inputs are invalid, a property is unavailable, or stability or
split iteration fails. C returns a status and optional detail; Java throws
`CubicEosException`. C outputs remain unchanged on failure. Buffer tails are untouched.

**Method:** Two stability trials precede accelerated substitution and safeguarded
Newton steps. The trials do not prove global stability. The split has a 500-step cap.


### alpha_derivs

**Java:** `Cubiceos.alphaDerivs(int form, double f1, double f2, double f3, double tc, double t)` returns `double[]`

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

**Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

**It fails when:** The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite. Java throws `CubicEosException`.

### pure_a_derivs

**Java:** `Cubiceos.pureADerivs(Family family, int form, double f1, double f2, double f3, Component comp, double t)` returns `double[]`

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

**Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite. Java throws `CubicEosException`.

### pressure_alpha

**Java:** `Cubiceos.pressureAlpha(Family family, int form, double f1, double f2, double f3, Component comp, double t, double v)` returns `double`

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

**Result:** The pressure in Pa. A finite negative model pressure can be returned.

**It fails when:** The component, the temperature, a form parameter or the volume is not valid, or a result is not finite. Java throws `CubicEosException`.

### z_alpha

**Java:** `Cubiceos.zAlpha(Family family, int form, double f1, double f2, double f3, Component comp, double t, double p, Phase phase)` returns `double`

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the chosen phase, without unit.

**It fails when:** An input or the root factor is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

### ln_phi_alpha

**Java:** `Cubiceos.lnPhiAlpha(Family family, int form, double f1, double f2, double f3, Component comp, double t, double p, Phase phase)` returns `double[]`

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

**It fails when:** An input is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

### mixture_pressure_alpha

**Java:** `Cubiceos.mixturePressureAlpha(Mixture mixture, double[] forms, double[] x, double t, double v)` returns `double`

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

**Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

**It fails when:** An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite. Java throws `CubicEosException`.

### mixture_z_alpha

**Java:** `Cubiceos.mixtureZAlpha(Mixture mixture, double[] forms, double[] x, double t, double p, Phase phase)` returns `double`

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

### mixture_ln_phi_alpha

**Java:** `Cubiceos.mixtureLnPhiAlpha(Mixture mixture, double[] forms, double[] x, double t, double p, Phase phase)` returns `double[]`

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. Java throws `CubicEosException`.

## Technical notes

- Source: https://github.com/ricemath/ricemath-cubic-eos/tree/main/java
- The package uses the Foreign Function and Memory API (`java.lang.foreign`, final since Java 22). It has no JNI and no other package.
- The tests are plain Java programs with a `main`. They replay the results of the library for every test row, check that every function of the header has a method or a reason on this page, check rejected input, and call the library from 4 threads.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

