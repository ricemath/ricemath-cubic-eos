# cubiceos, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
For example, an engineer can estimate how much liquid forms when a gas mixture cools in a tank.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

For Go, the package is `cubiceos` in the module `ricemath.com/cubic-eos`. It uses only the Go standard library.

## Install

The Go module has no release tag today, so `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-cubic-eos.git
mkdir myapp
go -C myapp mod init example.com/myapp
go -C myapp work init . ../ricemath-cubic-eos/go
```

- Supported Go version: Go 1.24 or newer (the `go` line of `go.mod`).
- Supported platforms: all platforms that Go supports. The package is pure Go. It needs no cgo and no C compiler.
- The module has no other dependency.
- Import line: `import cubiceos "ricemath.com/cubic-eos"`.

## Quick start

This program gets a result. It prints one family constant of the van der Waals equation:

```go
package main

import (
	"fmt"

	cubiceos "ricemath.com/cubic-eos"
)

func main() {
	a := cubiceos.OmegaA[float64](cubiceos.FamilyVanDerWaals)
	fmt.Printf("omega_a %.10g\n", a)
}
```

```text
omega_a 0.421875
```

This program shows an error. It gives a value that is not a number to `MFactor`:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	cubiceos "ricemath.com/cubic-eos"
)

func main() {
	_, err := cubiceos.MFactor(cubiceos.FamilyVanDerWaals, math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, cubiceos.ErrInvalidInput))
	var detail *cubiceos.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\nreason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
argument: omega
reason: must be finite and in [-1, 3]
error: invalid input omega: must be finite and in [-1, 3]
```

## Functions

Each function has its own section. Use this table as an index.

| Function | In plain words |
|---|---|
| [`OmegaA`](#omegaa) | Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation. |
| [`OmegaB`](#omegab) | Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation. |
| [`MFactor`](#mfactor) | Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule. |
| [`Alpha`](#alpha) | Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone. |
| [`PureA`](#purea) | Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid. |
| [`PureDaDt`](#puredadt) | Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties. |
| [`PureB`](#pureb) | Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation. |
| [`NewMixture`](#newmixture-new) | Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties. |
| [`Family`](#family) | Tells you which model a mixture uses. Use it to select matching root calculations. |
| [`Components`](#components) | Gives you the original substance data in their input order. Use it to inspect the mixture inputs. |
| [`Count`](#count) | Tells you how many substances the mixture contains. Use it to size your arrays. |
| [`Kij`](#kij) | Gives the adjustment for attraction between two substances. Use it to inspect one pair in your mixture. |
| [`MixtureParams`](#mixtureparams) | Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties. |
| [`MixtureD2aDt2`](#mixtured2adt2) | Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative. |
| [`Reduced`](#reduced) | Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values. |
| [`LogTerm`](#logterm) | Gives the attraction part of a property calculation without losing small changes at low pressure. Use it when you build a residual-property calculation. |
| [`LnZMinusB`](#lnzminusb) | Gives the particle-space part of a property calculation with care near ideal-gas behavior. Use it when you build a residual-property calculation. |
| [`ZRoots`](#zroots) | Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states. |
| [`ZPhase`](#zphase) | Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation. |
| [`Pressure`](#pressure) | Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have. |
| [`TranslatedVolume`](#translatedvolume) | Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances. |
| [`LnPhiShift`](#lnphishift) | Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient. |
| [`LnPhi`](#lnphi) | Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor. |
| [`ResidualEnthalpy`](#residualenthalpy) | Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure. |
| [`ResidualEntropy`](#residualentropy) | Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure. |
| [`ResidualGibbs`](#residualgibbs) | Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure. |
| [`RachfordRice`](#rachfordrice) | Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model. |
| [`PhaseCompositions`](#phasecompositions) | Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share. |
| [`WilsonK`](#wilsonk) | Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash. |
| [`WilsonLnK`](#wilsonlnk) | Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios. |
| [`WilsonPressure`](#wilsonpressure) | Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model. |
| [`WilsonBubblePressure`](#wilsonbubblepressure) | Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation. |
| [`WilsonDewPressure`](#wilsondewpressure) | Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation. |
| [`WilsonBubbleTemperature`](#wilsonbubbletemperature) | Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation. |
| [`WilsonDewTemperature`](#wilsondewtemperature) | Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation. |
| [`WilsonVaporFraction`](#wilsonvaporfraction) | Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough. |
| [`WilsonFlash`](#wilsonflash) | Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve. |
| [`PtFlash`](#ptflash) | Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet. |
| [`TangentPlaneDistance`](#tangentplanedistance) | Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate. |
| [`StabilityTest`](#stabilitytest) | Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state. |
| [`SaturationPressure`](#saturationpressure) | Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature. |
| [`SaturationZ`](#saturationz) | Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes. |
| [`SaturationTemperature`](#saturationtemperature) | Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure. |
| [`BubblePressure`](#bubblepressure) | Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature. |
| [`DewPressure`](#dewpressure) | Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature. |

Not in this language: deltas, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel.

Go has no separate functions for these. The package keeps its number helpers private. Use the `math` package and the types `float32` and `float64`.

Units are SI: temperature in K, pressure in Pa, molar volume in mÂ³/mol, and dimensionless values have unit `none`. You must supply the properties of each substance. The package has no table of substance properties.

Many functions need a `work` slice. A `work` slice is temporary space for the function. Make it with `make([]float64, 3*mix.Count())` unless the function says another size. `Mixture` values come from `NewMixture`. Write the shared set-up of the examples once. Every example below uses it:

```go
check := func(err error) {
	if err != nil {
		panic(err)
	}
}
comp := cubiceos.Component[float64]{Tc: 190.564, Pc: 4599200, Omega: 0.01142}
comps := []cubiceos.Component[float64]{comp, {Tc: 305.322, Pc: 4872200, Omega: 0.0995}}
mix, err := cubiceos.NewMixture(cubiceos.FamilyPr, comps, nil)
check(err)
x, w, k := []float64{0.7, 0.3}, []float64{0.6, 0.4}, []float64{2.5, 0.3}
t, p := 150.0, 1.0e6
work := make([]float64, 64)
xo, yo, out, kw := make([]float64, 2), make([]float64, 2), make([]float64, 2), make([]float64, 2)
params, err := cubiceos.MixtureParams(mix, x, t, work)
check(err)
red := params.Reduced(t, p)
zl, err := cubiceos.ZPhase(cubiceos.FamilyPr, red.A, red.B, cubiceos.PhaseLiquid)
check(err)
```

### `OmegaA`

- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:** `func OmegaA[T Float](f Family) T`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |

- **Result:** The dimensionless attraction constant.

- **Errors:** This function returns no `error`. It has no error return.

- **Example:**

<!-- example: omega_a -->
```go
fmt.Printf("%.6g\n", cubiceos.OmegaA[float64](cubiceos.FamilyPr))
```

```text
0.457236
```

- **Method:** Selects the family constant and rounds it to the chosen precision.

### `OmegaB`

- **In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

- **Call:** `func OmegaB[T Float](f Family) T`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |

- **Result:** The dimensionless co-volume constant.

- **Errors:** This function returns no `error`. It has no error return.

- **Example:**

<!-- example: omega_b -->
```go
fmt.Printf("%.6g\n", cubiceos.OmegaB[float64](cubiceos.FamilyPr))
```

```text
0.0777961
```

- **Method:** Selects the family constant and rounds it to the chosen precision.

### `MFactor`

- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:** `func MFactor[T Float](f Family, w T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `w` | `T` | none | finite acentric factor in [-1, 3]. |

- **Result:** The dimensionless factor m.

- **Errors:** Omega is nonfinite or outside [-1, 3]. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: m_factor -->
```go
v, err := cubiceos.MFactor(cubiceos.FamilyPr, 0.01142)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.392217
```

- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### `Alpha`

- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:** `func Alpha[T Float](f Family, w, tr T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `w` | `T` | none | finite acentric factor in [-1, 3]. |
| `tr` | `T` | none | finite temperature ratio T/Tc > 0; its root factor must be positive. |

- **Result:** The dimensionless attraction multiplier.

- **Errors:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: alpha -->
```go
v, err := cubiceos.Alpha(cubiceos.FamilyPr, 0.01142, 0.8)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
1.08453
```

- **Method:** Squares the temperature root factor.

### `PureA`

- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:** `func PureA[T Float](f Family, c *Component[T], t T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `c` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `T` | K | finite temperature > 0. The root factor must be positive. |

- **Result:** Attraction a in Pa m⁶/mol².

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: pure_a -->
```go
v, err := cubiceos.PureA(cubiceos.FamilyPr, &comp, 150.0)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.27215
```

- **Method:** Scales the critical attraction parameter by alpha.

### `PureDaDt`

- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:** `func PureDaDt[T Float](f Family, c *Component[T], t T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `c` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `T` | K | finite temperature > 0. The root factor must be positive. |

- **Result:** The derivative da/dT in Pa m⁶/(mol² K).

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: pure_da_dt -->
```go
v, err := cubiceos.PureDaDt(cubiceos.FamilyPr, &comp, 150.0)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
-0.000604601
```

- **Method:** Differentiates the attraction rule analytically.

### `PureB`

- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:** `func PureB[T Float](f Family, c *Component[T]) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `c` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |

- **Result:** Co-volume b in m³/mol.

- **Errors:** A component field breaks a stated rule or the result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: pure_b -->
```go
v, err := cubiceos.PureB(cubiceos.FamilyPr, &comp)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
2.6801e-05
```

- **Method:** Scales the critical molar volume by the family constant.

### `NewMixture`, `new`

- **In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

- **Call:** `func NewMixture[T Float](f Family, comps []Component[T], kij []T) (*Mixture[T], error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `comps` | `[]Component[T]` | components | at least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `kij` | `[]T` | none | empty for zeros, or n * n finite entries < 1 in row order; exact symmetry and zero diagonal. |

- **Result:** A Mixture that borrows the input slices.

- **Errors:** Components are empty, a component is invalid, or kij breaks a stated rule. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: new -->
```go
m, err := cubiceos.NewMixture(cubiceos.FamilyPr, comps, []float64{0, 0.01, 0.01, 0})
check(err)
fmt.Println(m.Count(), m.Kij(0, 1))
```

```text
2 0.01
```

- **Method:** Validates the component fields and interaction table before borrowing them.

### `Family`

- **In plain words:** Tells you which model a mixture uses. Use it to select matching root calculations.

- **Call:** `func (m *Mixture[T]) Family() Family`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `*Mixture[T]` | none | a checked Mixture. |

- **Result:** The stored Family choice.

- **Errors:** This function returns no `error`. It has no error return.

- **Example:**

<!-- example: family -->
```go
fmt.Println(mix.Family())
```

```text
Pr
```

- **Method:** Reads the stored mixture data.

### `Components`

- **In plain words:** Gives you the original substance data in their input order. Use it to inspect the mixture inputs.

- **Call:** `func (m *Mixture[T]) Components() []Component[T]`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `*Mixture[T]` | none | a checked Mixture. |

- **Result:** A borrowed slice of the checked Component values.

- **Errors:** This function returns no `error`. It has no error return.

- **Example:**

<!-- example: components -->
```go
fmt.Println(len(mix.Components()))
```

```text
2
```

- **Method:** Reads the stored mixture data.

### `Count`

- **In plain words:** Tells you how many substances the mixture contains. Use it to size your arrays.

- **Call:** `func (m *Mixture[T]) Count() int`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `*Mixture[T]` | none | a checked Mixture. |

- **Result:** An integer n >= 1 (no unit).

- **Errors:** This function returns no `error`. It has no error return.

- **Example:**

<!-- example: count -->
```go
fmt.Println(mix.Count())
```

```text
2
```

- **Method:** Reads the stored mixture data.

### `Kij`

- **In plain words:** Gives the adjustment for attraction between two substances. Use it to inspect one pair in your mixture.

- **Call:** `func (m *Mixture[T]) Kij(i, j int) T`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `*Mixture[T]` | none | a checked Mixture. |
| `i` | `int` | none | zero-based indices; use each in 0..n. |
| `j` | `int` | none | zero-based indices; use each in 0..n. |

- **Result:** The dimensionless interaction value, or zero for an empty table or a missing flattened entry.

- **Errors:** This function returns no `error`. It does not validate indices; index arithmetic can overflow and panic, and an oversized column can access another row.

- **Example:**

<!-- example: kij -->
```go
fmt.Println(mix.Kij(0, 1))
```

```text
0
```

- **Method:** Looks up the flattened row-order offset, with zero for a missing entry.

### `MixtureParams`

- **In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

- **Call:** `func MixtureParams[T Float](mix *Mixture[T], x []T, t T, work []T) (MixParams[T], error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `work` | `[]T` | temporary values | at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. |

- **Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: mixture_params -->
```go
m, err := cubiceos.MixtureParams(mix, x, t, work)
check(err)
fmt.Printf("%.6g %.6g %.6g\n", m.A, m.B, m.DaDt)
```

```text
0.403405 3.0921e-05 -0.000879079
```

- **Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### `MixtureD2aDt2`

- **In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

- **Call:** `func MixtureD2aDt2[T Float](mix *Mixture[T], x []T, t T, work []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `work` | `[]T` | temporary values | at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. |

- **Result:** The second derivative of a in Pa m⁶/(mol² K²).

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: mixture_d2a_dt2 -->
```go
v, err := cubiceos.MixtureD2aDt2(mix, x, t, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
3.88808e-06
```

- **Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### `Reduced`

- **In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

- **Call:** `func (m MixParams[T]) Reduced(t, p T) Reduced[T]`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `MixParams[T]` | none | MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |

- **Result:** Reduced with dimensionless A and B.

- **Errors:** This function returns no `error`. It has no checks or error return; bad inputs or overflow can give nonfinite values.

- **Example:**

<!-- example: reduced -->
```go
r := params.Reduced(t, p)
fmt.Printf("%.6g %.6g\n", r.A, r.B)
```

```text
0.259352 0.024793
```

- **Method:** Scales a and b with temperature, pressure and the gas constant.

### `LogTerm`

- **In plain words:** Gives the attraction part of a property calculation without losing small changes at low pressure. Use it when you build a residual-property calculation.

- **Call:** `func (r Reduced[T]) LogTerm(f Family, z T) T`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `Reduced[T]` | none | Reduced with finite dimensionless B >= 0; A is unused. |
| `f` | `Family` | none | any Family choice. |
| `z` | `T` | none | finite compressibility factor > B. |

- **Result:** The dimensionless attraction logarithm L.

- **Errors:** This function returns no `error`. It has no checks or error return; invalid inputs can give NaN or infinity.

- **Example:**

<!-- example: log_term -->
```go
fmt.Printf("%.6g\n", red.LogTerm(cubiceos.FamilyPr, zl))
```

```text
0.5004
```

- **Method:** Uses ln_1p for the log ratio, with the van der Waals limit handled directly.

### `LnZMinusB`

- **In plain words:** Gives the particle-space part of a property calculation with care near ideal-gas behavior. Use it when you build a residual-property calculation.

- **Call:** `func (r Reduced[T]) LnZMinusB(z T) T`.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `Reduced[T]` | none | Reduced with finite dimensionless B >= 0; A is unused. |
| `z` | `T` | none | finite compressibility factor > B. |

- **Result:** The dimensionless natural logarithm of Z minus B.

- **Errors:** This function returns no `error`. It has no checks or error return; invalid inputs can give NaN or infinity.

- **Example:**

<!-- example: ln_z_minus_b -->
```go
fmt.Printf("%.6g\n", red.LnZMinusB(zl))
```

```text
-4.83236
```

- **Method:** Uses ln_1p near the ideal-gas limit and the ordinary logarithm elsewhere.

### `ZRoots`

- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:** `func ZRoots[T Float](family Family, a, b T) (Roots[T], error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `family` | `Family` | none | any Family choice. |
| `a` | `T` | none | finite reduced attraction A >= 0. |
| `b` | `T` | none | finite reduced co-volume B > 0. |

- **Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

- **Errors:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: z_roots -->
```go
r, err := cubiceos.ZRoots(cubiceos.FamilyPr, red.A, red.B)
check(err)
fmt.Printf("%d %.6g\n", r.Count, r.Z[:r.Count])
```

```text
3 [0.0327607 0.259081 0.683365]
```

- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `ZPhase`

- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:** `func ZPhase[T Float](family Family, a, b T, phase Phase) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `family` | `Family` | none | any Family choice. |
| `a` | `T` | none | finite reduced attraction A >= 0. |
| `b` | `T` | none | finite reduced co-volume B > 0. |
| `phase` | `Phase` | none | Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie. |

- **Result:** One dimensionless compressibility factor Z > B.

- **Errors:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: z_phase -->
```go
v, err := cubiceos.ZPhase(cubiceos.FamilyPr, red.A, red.B, cubiceos.PhaseVapor)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.683365
```

- **Method:** Selects from z_roots by size or residual Gibbs energy.

### `Pressure`

- **In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

- **Call:** `func Pressure[T Float](mix *Mixture[T], x []T, t, v T, work []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `v` | `T` | m³/mol | finite volume > 0 and > the computed co-volume b. |
| `work` | `[]T` | temporary values | at least 3 * n entries (MIX_WORK * n). |

- **Result:** Pressure in Pa; the returned finite value can be negative.

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: pressure -->
```go
v, err := cubiceos.Pressure(mix, x, t, 1.0e-4, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
-8.43657e+06
```

- **Method:** Evaluates the chosen cubic pressure model without volume translation.

### `TranslatedVolume`

- **In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

- **Call:** `func TranslatedVolume[T Float](x, c []T, v T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `[]T` | 1 or mol | finite amounts >= 0, with a finite sum > 0. |
| `c` | `[]T` | m³/mol | one finite shift per entry of x; either sign. |
| `v` | `T` | m³/mol | finite unshifted volume; either sign. |

- **Result:** The shifted molar volume in m³/mol; it can be zero or negative.

- **Errors:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: translated_volume -->
```go
v, err := cubiceos.TranslatedVolume(x, []float64{1e-6, 2e-6}, 5.0e-5)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
4.87e-05
```

- **Method:** Subtracts the composition-weighted shift from v.

### `LnPhiShift`

- **In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

- **Call:** `func LnPhiShift[T Float](c, t, p T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `T` | m³/mol | finite component shift; either sign. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |

- **Result:** An additive dimensionless correction to ln phi.

- **Errors:** An input breaks a stated rule or the result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: ln_phi_shift -->
```go
v, err := cubiceos.LnPhiShift(1e-6, t, p)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
-0.000801816
```

- **Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### `LnPhi`

- **In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

- **Call:** `func LnPhi[T Float](mix *Mixture[T], x []T, t, p, z T, work, out []T) error`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `z` | `T` | none | finite compressibility factor > 0 and > B at this state. |
| `work` | `[]T` | temporary values | at least 3 * n entries (MIX_WORK * n). |
| `out` | `[]T` | none | writable output with at least n entries. |

- **Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: ln_phi -->
```go
err := cubiceos.LnPhi(mix, x, t, p, zl, work, out)
check(err)
fmt.Printf("%.6g %.6g\n", out[0], out[1])
```

```text
-0.0678188 -4.40651
```

- **Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### `ResidualEnthalpy`

- **In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

- **Call:** `func ResidualEnthalpy[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `z` | `T` | none | finite compressibility factor > 0 and > B at this state. |
| `work` | `[]T` | temporary values | at least 3 * n entries (MIX_WORK * n). |

- **Result:** Residual enthalpy in J/mol.

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: residual_enthalpy -->
```go
v, err := cubiceos.ResidualEnthalpy(mix, x, t, p, zl, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
-9868.62
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `ResidualEntropy`

- **In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

- **Call:** `func ResidualEntropy[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `z` | `T` | none | finite compressibility factor > 0 and > B at this state. |
| `work` | `[]T` | temporary values | at least 3 * n entries (MIX_WORK * n). |

- **Result:** Residual entropy in J/(mol K).

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: residual_entropy -->
```go
v, err := cubiceos.ResidualEntropy(mix, x, t, p, zl, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
-54.4048
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `ResidualGibbs`

- **In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

- **Call:** `func ResidualGibbs[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `z` | `T` | none | finite compressibility factor > 0 and > B at this state. |
| `work` | `[]T` | temporary values | at least 3 * n entries (MIX_WORK * n). |

- **Result:** Residual Gibbs energy in J/mol.

- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: residual_gibbs -->
```go
v, err := cubiceos.ResidualGibbs(mix, x, t, p, zl, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
-1707.91
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `RachfordRice`

- **In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

- **Call:** `func RachfordRice[T Float](z, k []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `z` | `[]T` | 1 or mol | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | `[]T` | none | exactly one finite K value > 0 per feed entry. |

- **Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

- **Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: rachford_rice -->
```go
v, err := cubiceos.RachfordRice(x, k)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.8
```

- **Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### `PhaseCompositions`

- **In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

- **Call:** `func PhaseCompositions[T Float](z, k []T, v T, x, y []T) error`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `z` | `[]T` | 1 or mol | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | `[]T` | none | exactly one finite K value > 0 per feed entry. |
| `v` | `T` | none | finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. |
| `x` | `[]T` | none | writable liquid and vapor outputs, each with at least one slot per feed entry. |
| `y` | `[]T` | none | writable liquid and vapor outputs, each with at least one slot per feed entry. |

- **Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

- **Errors:** An input breaks a stated rule or an output value is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: phase_compositions -->
```go
err := cubiceos.PhaseCompositions(x, k, 0.3, xo, yo)
check(err)
fmt.Printf("%.6g %.6g %.6g %.6g\n", xo[0], xo[1], yo[0], yo[1])
```

```text
0.482759 0.379747 1.2069 0.113924
```

- **Method:** Uses the component amount balance and multiplies liquid fractions by K.

### `WilsonK`

- **In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

- **Call:** `func WilsonK[T Float](comp *Component[T], t, p T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comp` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |

- **Result:** A dimensionless K estimate.

- **Errors:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_k -->
```go
v, err := cubiceos.WilsonK(&comp, t, p)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
1.0579
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `WilsonLnK`

- **In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

- **Call:** `func WilsonLnK[T Float](comp *Component[T], t, p T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comp` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |

- **Result:** The dimensionless natural logarithm of the K estimate.

- **Errors:** A component or state input breaks a stated rule or the result is not finite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_ln_k -->
```go
v, err := cubiceos.WilsonLnK(&comp, t, p)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.0562866
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `WilsonPressure`

- **In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

- **Call:** `func WilsonPressure[T Float](comp *Component[T], t T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comp` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `T` | K | finite temperature > 0. |

- **Result:** An estimated vapor pressure in Pa.

- **Errors:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_pressure -->
```go
v, err := cubiceos.WilsonPressure(&comp, t)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
1.0579e+06
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `WilsonBubblePressure`

- **In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `func WilsonBubblePressure[T Float](comps []Component[T], x []T, t T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comps` | `[]Component[T]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |

- **Result:** The estimated bubble pressure in Pa.

- **Errors:** An input breaks a stated rule, no finite result exists. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_bubble_pressure -->
```go
v, err := cubiceos.WilsonBubblePressure(comps, x, t)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
743753
```

- **Method:** Combines pure Wilson pressures with composition weights.

### `WilsonDewPressure`

- **In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `func WilsonDewPressure[T Float](comps []Component[T], y []T, t T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comps` | `[]Component[T]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `y` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |

- **Result:** The estimated dew pressure in Pa.

- **Errors:** An input breaks a stated rule, no finite result exists. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_dew_pressure -->
```go
v, err := cubiceos.WilsonDewPressure(comps, x, t)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
34975.3
```

- **Method:** Combines pure Wilson pressures with composition weights.

### `WilsonBubbleTemperature`

- **In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `func WilsonBubbleTemperature[T Float](comps []Component[T], x []T, p T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comps` | `[]Component[T]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | `T` | Pa | finite pressure > 0. |

- **Result:** The estimated bubble temperature in K.

- **Errors:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_bubble_temperature -->
```go
v, err := cubiceos.WilsonBubbleTemperature(comps, x, p)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
156.695
```

- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `WilsonDewTemperature`

- **In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `func WilsonDewTemperature[T Float](comps []Component[T], y []T, p T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comps` | `[]Component[T]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `y` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | `T` | Pa | finite pressure > 0. |

- **Result:** The estimated dew temperature in K.

- **Errors:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoValue` (`*NoValueError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_dew_temperature -->
```go
v, err := cubiceos.WilsonDewTemperature(comps, x, p)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
209.783
```

- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `WilsonVaporFraction`

- **In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

- **Call:** `func WilsonVaporFraction[T Float](comps []Component[T], z []T, t, p T, k []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comps` | `[]Component[T]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `z` | `[]T` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `k` | `[]T` | none | writable K output with at least n entries. |

- **Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

- **Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_vapor_fraction -->
```go
v, err := cubiceos.WilsonVaporFraction(comps, x, t, p, kw)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
-4.47367
```

- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### `WilsonFlash`

- **In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

- **Call:** `func WilsonFlash[T Float](comps []Component[T], z []T, t, p T, k, x, y []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `comps` | `[]Component[T]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `z` | `[]T` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `k` | `[]T` | none | writable K output with at least n entries. |
| `x` | `[]T` | none | writable liquid and vapor outputs, each with at least n entries. |
| `y` | `[]T` | none | writable liquid and vapor outputs, each with at least n entries. |

- **Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

- **Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: wilson_flash -->
```go
v, err := cubiceos.WilsonFlash(comps, x, t, p, kw, xo, yo)
check(err)
fmt.Printf("%.6g %.6g\n", v, xo[0])
```

```text
-4.47367 0.944707
```

- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### `PtFlash`

- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

- **Call:** `func PtFlash[T Float](mix *Mixture[T], z []T, t, p T, work, x, y []T) (Flash[T], error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `z` | `[]T` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `work` | `[]T` | temporary values | at least 6 * n entries (FLASH_WORK * n). |
| `x` | `[]T` | none | writable liquid and vapor outputs, each with at least n entries. |
| `y` | `[]T` | none | writable liquid and vapor outputs, each with at least n entries. |

- **Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

- **Errors:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoConvergence` (`*NoConvergenceError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: pt_flash -->
```go
f, err := cubiceos.PtFlash(mix, x, t, p, work, xo, yo)
check(err)
fmt.Printf("%d %.6g %.6g %.6g %d\n", f.Phase, f.V, f.ZLiquid, f.ZVapor, f.Iterations)
```

```text
0 0 0.0327607 0.0327607 12
```

- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### `TangentPlaneDistance`

- **In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

- **Call:** `func TangentPlaneDistance[T Float](mix *Mixture[T], z, w []T, t, p T, work []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `z` | `[]T` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `w` | `[]T` | 1 or mol | trial composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `work` | `[]T` | temporary values | at least 5 * n entries. |

- **Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

- **Errors:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: tangent_plane_distance -->
```go
v, err := cubiceos.TangentPlaneDistance(mix, x, w, t, p, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.0177787
```

- **Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### `StabilityTest`

- **In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

- **Call:** `func StabilityTest[T Float](mix *Mixture[T], z []T, t, p T, work, out []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `z` | `[]T` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `p` | `T` | Pa | finite pressure > 0. |
| `work` | `[]T` | temporary values | at least 6 * n entries. |
| `out` | `[]T` | none | writable trial-composition output with at least n entries. |

- **Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

- **Errors:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: stability_test -->
```go
v, err := cubiceos.StabilityTest(mix, x, t, p, work, out)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0
```

- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### `SaturationPressure`

- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:** `func SaturationPressure[T Float](f Family, c *Component[T], t T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `c` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `T` | K | finite temperature > 0 and < tc. |

- **Result:** Saturation pressure in Pa.

- **Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: saturation_pressure -->
```go
v, err := cubiceos.SaturationPressure(cubiceos.FamilyPr, &comp, t)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
1.04693e+06
```

- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### `SaturationZ`

- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:** `func SaturationZ[T Float](f Family, c *Component[T], t T) ([2]T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `c` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `T` | K | finite temperature > 0 and < tc. |

- **Result:** Two dimensionless Z values in liquid, vapor order.

- **Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: saturation_z -->
```go
v, err := cubiceos.SaturationZ(cubiceos.FamilyPr, &comp, t)
check(err)
fmt.Printf("%.6g %.6g\n", v[0], v[1])
```

```text
0.0346526 0.815299
```

- **Method:** Solves saturation pressure, then selects the smallest and largest roots.

### `SaturationTemperature`

- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:** `func SaturationTemperature[T Float](f Family, c *Component[T], p T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Family` | none | any Family choice. |
| `c` | `*Component[T]` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `p` | `T` | Pa | finite pressure > 0 and < pc. |

- **Result:** Saturation temperature in K.

- **Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: saturation_temperature -->
```go
v, err := cubiceos.SaturationTemperature(cubiceos.FamilyPr, &comp, p)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
148.995
```

- **Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### `BubblePressure`

- **In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** `func BubblePressure[T Float](mix *Mixture[T], x []T, t T, work, y []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `x` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `work` | `[]T` | temporary values | at least SATURATION_WORK * n entries, which is 6 * n. |
| `y` | `[]T` | none | writable new-phase composition with at least n entries. |

- **Result:** Pressure in Pa and the normalized new-phase composition in y.

- **Errors:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoConvergence` (`*NoConvergenceError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: bubble_pressure -->
```go
v, err := cubiceos.BubblePressure(mix, x, 170.0, work, yo)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
1.58256e+06
```

- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `DewPressure`

- **In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** `func DewPressure[T Float](mix *Mixture[T], y []T, t T, work, x []T) (T, error)`. `T` is `float64` or `float32`; the `float32` version uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `mix` | `*Mixture[T]` | none | a checked Mixture, made with new. |
| `y` | `[]T` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `T` | K | finite temperature > 0. |
| `work` | `[]T` | temporary values | at least SATURATION_WORK * n entries, which is 6 * n. |
| `x` | `[]T` | none | writable new-phase composition with at least n entries. |

- **Result:** Pressure in Pa and the normalized new-phase composition in x.

- **Errors:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. Go error kinds: `ErrInvalidInput` (`*InvalidInputError`), `ErrNoConvergence` (`*NoConvergenceError`). Test them with `errors.Is` or `errors.As`; see [Errors](#errors). Correct the input that the error names.

- **Example:**

<!-- example: dew_pressure -->
```go
v, err := cubiceos.DewPressure(mix, x, 170.0, work, xo)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
143209
```

- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

## Errors

A function that can fail returns an `error`. Check the error before you use the result.

- `ErrInvalidInput`: an input breaks a stated rule. The error value is `*InvalidInputError` with the fields `Name` (the argument) and `Reason` (the broken rule).
- `ErrNoValue`: the inputs are valid, but no value exists. The error value is `*NoValueError` with the field `Reason`.
- `ErrNoConvergence`: an iteration did not converge. The error value is `*NoConvergenceError` with the field `Reason`.

Test a kind with `errors.Is(err, cubiceos.ErrInvalidInput)`. Read the fields with `errors.As(err, &detail)`, where `detail` has the type `*cubiceos.InvalidInputError` (or one of the two other types). The second program in [Quick start](#quick-start) shows both calls.

## Number types

- Generic functions take `float32` or `float64`. They also take your own types whose underlying type is one of these. The constraint is `Float` (`~float32 | ~float64`).
- Name the type when no argument gives it, for example `OmegaA` with the type argument `float64`.
- `float32` gives single precision: about 7 digits. `float64` gives double precision: about 15 digits.
- Families are the constants `FamilyVanDerWaals`, `FamilySrk`, `FamilyPr` and `FamilyPr78`. Phases are `PhaseLiquid`, `PhaseVapor` and `PhaseStable`.
- `Component[T]` has the fields `Tc` (K), `Pc` (Pa) and `Omega` (no unit).
- `MixParams[T]` has `A`, `B` and `DaDt`. `Reduced[T]` has `A` and `B`. `Roots[T]` has `Count` and `Z`. `Flash[T]` has `Phase`, `V`, `ZLiquid`, `ZVapor` and `Iterations`.

## Accuracy

Go results can differ from Rust results in the last bits. They are not bit-identical. The Go tests replay the results of the Rust tests. They hold every replayed result within the tolerance of its test row. The same bounds are used as in the Rust tests. These checks cover the test inputs, not all possible valid inputs.

## Explicit alpha and mixing functions

Use these calls after the quick-start setup. All calls return an error except
`Value`, `Count`, `Family`, and `Reduced`. Check each error before using a result.
The plain calls below use these additional values:

```go
	form := cubiceos.AlphaForm[float64]{Kind: cubiceos.AlphaRk1949}
	forms := []cubiceos.AlphaForm[float64]{form, form}
	cond := cubiceos.Conditions[float64]{T: 300, P: 1e5, Phase: cubiceos.PhaseVapor}
	kij, err := cubiceos.NewKijModel[float64](2, nil, nil, nil)
	check(err)
	gm, err := cubiceos.NewMixtureGe(cubiceos.FamilyPr, comps, kij)
	check(err)
```

Options: set `form.Kind` to `AlphaTwu` (P1=L, P2=M, P3=N), or
`AlphaMathiasCopeman` (P1=c1, P2=c2, P3=c3). All parameters are finite and
dimensionless. Use `FamilySrk` with `AlphaRk1949` for Redlich-Kwong 1949.
For mixtures, supply one form per component. `AlphaWork` is 2 and `GeWork` is 4.
Keep borrowed components and interaction matrices alive and unchanged.

### AlphaDerivs

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form`: `AlphaForm::Rk1949`, `Twu { l, m, n }`, or `MathiasCopeman { c1, c2, c3 }`, with finite dimensionless parameters; finite positive `tc` and `t` in K.

**Result:** `AlphaDerivatives` with dimensionless `value`, `d1` in 1/K and `d2` in 1/K².

**It fails when:** Temperature or a parameter is invalid, the Mathias-Copeman root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Evaluates the chosen alpha definition and its analytic first and second temperature derivatives.

<!-- example: alpha_derivs -->
```go
d, err := cubiceos.AlphaDerivs(form, comp.Tc, comp.Tc)
check(err)
fmt.Printf("%.6g\n", d.Value)
```

```text
1
```

### PureADerivs

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family`, `form`, a component with finite positive `tc` in K and `pc` in Pa and finite `omega` in [-1, 3], and finite positive `t` in K.

**Result:** `AlphaDerivatives` with attraction in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K), and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** Component data, temperature or form parameters are invalid, the root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Scales `alpha_derivs` by the critical attraction constant of the selected family.

<!-- example: pure_a_derivs -->
```go
d, err := cubiceos.PureADerivs(cubiceos.FamilyPr, form, &comp, 300.0)
check(err)
fmt.Printf("%.6g\n", d.Value)
```

```text
0.198915
```

### PressureAlpha

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K, and finite positive molar volume `v` in m³/mol greater than the co-volume b.

**Result:** Pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** Component data, temperature, form parameters or volume are invalid, or arithmetic is nonfinite.

**Method:** Uses the attraction from `pure_a_derivs` in the cubic pressure equation.

<!-- example: pressure_alpha -->
```go
v, err := cubiceos.PressureAlpha(cubiceos.FamilyPr, form, &comp, 300.0, 1e-3)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
2.37411e+06
```

### ZAlpha

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K and `p` in Pa, and `phase` (`Liquid`, `Vapor`, or `Stable`).

**Result:** The dimensionless compressibility factor Z for the selected phase.

**It fails when:** Inputs or the root factor are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Builds reduced attraction and co-volume, then selects a cubic root with `z_phase`.

<!-- example: z_alpha -->
```go
v, err := cubiceos.ZAlpha(cubiceos.FamilyPr, form, &comp, 300.0, 1e5, cubiceos.PhaseVapor)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.997881
```

### LnPhiAlpha

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same family, form, component, temperature in K, pressure in Pa and phase as `z_alpha`.

**Result:** A pair `AlphaFugacity { LnPhi, Z }` of dimensionless values.

**It fails when:** The inputs are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Selects the phase root and evaluates the residual Helmholtz derivative for that root.

<!-- example: ln_phi_alpha -->
```go
v, err := cubiceos.LnPhiAlpha(cubiceos.FamilyPr, form, &comp, 300.0, 1e5, cubiceos.PhaseVapor)
check(err)
fmt.Printf("%.6g %.6g\n", v.LnPhi, v.Z)
```

```text
-0.00212087 0.997881
```

### MixturePressureAlpha

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, finite positive `t` in K, finite positive `v` in m³/mol greater than mixture b, and at least `ALPHA_WORK * n` scratch entries.

**Result:** Mixture pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** An amount, temperature, form parameter, volume or buffer length is invalid, or arithmetic is nonfinite.

**Method:** Normalizes amounts and mixes attraction by geometric means with the supplied kij and co-volume by mole fractions before evaluating pressure.

<!-- example: mixture_pressure_alpha -->
```go
v, err := cubiceos.MixturePressureAlpha(mix, forms, x, 300.0, 1e-3, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
2.29237e+06
```

### MixtureZAlpha

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, `Conditions` with finite positive temperature in K and pressure in Pa and a phase choice, and at least `ALPHA_WORK * n` scratch entries.

**Result:** The dimensionless mixture compressibility factor Z for the chosen phase.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Mixes attraction and co-volume, builds reduced parameters, and selects the phase root.

<!-- example: mixture_z_alpha -->
```go
v, err := cubiceos.MixtureZAlpha(mix, forms, x, cond, work)
check(err)
fmt.Printf("%.6g\n", v)
```

```text
0.99644
```

### MixtureLnPhiAlpha

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, forms, amounts, conditions and scratch of `mixture_z_alpha`, plus `out` with at least n entries.

**Result:** Returns dimensionless Z and writes dimensionless ln phi for each component into `out`.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available. Output and scratch can be partly written on failure.

**Method:** Uses geometric-mean mixture attraction and the residual Helmholtz composition derivative at the selected phase root.

<!-- example: mixture_ln_phi_alpha -->
```go
z, err := cubiceos.MixtureLnPhiAlpha(mix, forms, x, cond, work, out)
check(err)
fmt.Printf("%.6g %.6g %.6g\n", z, out[0], out[1])
```

```text
0.99644 -0.00195729 -0.00730237
```

### NewKijModel

**Inputs:** Positive n and A (dimensionless), B (1/K), C (K), each empty or n*n finite row-major values, zero diagonal.

**Result:** A borrowed KijModel.

**It fails when:** A size, entry, or diagonal is invalid.

<!-- example: kij_model -->
```go
k, err := cubiceos.NewKijModel(2, []float64{0, .03, .01, 0}, nil, nil)
check(err)
fmt.Printf("%.6g\n", k.Value(0, 1, 300))
```

```text
0.03
```

### NewMixtureGe

**Inputs:** Family, components (Tc K, Pc Pa, Omega in [-1,3]), and a KijModel with the same positive count.

**Result:** A borrowed MixtureGe; Count and Family have no errors.

**It fails when:** Components are invalid or the model count differs.

<!-- example: mixture_ge -->
```go
m, err := cubiceos.NewMixtureGe(cubiceos.FamilyPr, comps, kij)
check(err)
fmt.Printf("%d %v\n", m.Count(), m.Family())
```

```text
2 Pr
```

### Value

**In plain words:** Gives the interaction parameter k_ij of one pair at one temperature. The matrix may be asymmetric.

**Inputs:** `i`, `j` (index): component numbers. `t` (K): temperature > 0.

**Result:** k_ij = A_ij + B_ij t + C_ij / t, dimensionless. An index outside the matrix gives 0.

**It fails when:** It has no error return; a nonpositive t gives a nonfinite value that the rules reject.

**Method:** Evaluates the stated form with the caller's A, B and C.

<!-- example: value -->
```go
fmt.Printf("%.6g\n", kij.Value(0, 1, 300))
```

```text
0
```

### VdwAsymParams

**In plain words:** Finds the mixture a and b with the van der Waals one-fluid rule and an asymmetric, temperature-dependent k_ij. Call it first, then ln_phi_ge.

**Inputs:** `mix` (no unit): a MixtureGe. `x` (1 or mol): n finite entries >= 0 with a sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 4 * n entries (GE_WORK * n).

**Result:** GeParams with a in Pa m⁶/mol² and b in m³/mol; work holds the partial terms for ln_phi_ge.

**It fails when:** An input breaks a stated rule, k_ij(t) is not finite or is >= 1, or the result is not finite.

**Method:** a = sum x_i x_j (1 - k_ij) sqrt(a_i a_j); b = sum x_i b_i.

<!-- example: vdw_asym_params -->
```go
v, err := cubiceos.VdwAsymParams(gm, x, 300.0, work)
check(err)
fmt.Printf("%.6g %.6g\n", v.A, v.B)
```

```text
0.301562 3.0921e-05
```

### HuronVidalParams

**In plain words:** Finds a and b with the Huron-Vidal rule from the molar excess Gibbs energy and ln gamma that you give. The interaction matrix is not used.

**Inputs:** `mix`, `x`, `t`, `work` as for vdw_asym_params. `ge` (J/mol): finite molar excess Gibbs energy. `ln_gamma` (1): n finite values at the same t and x.

**Result:** GeParams (a in Pa m⁶/mol², b in m³/mol); work holds the partial terms.

**It fails when:** An input breaks a stated rule, or a is not finite and > 0 (no value).

**Method:** b = sum x_i b_i and a / b = sum x_i a_i / b_i - gE / L; the derivation is in the module doc.

<!-- example: huron_vidal_params -->
```go
v, err := cubiceos.HuronVidalParams(gm, x, 300.0, 0.0, []float64{0, 0}, work)
check(err)
fmt.Printf("%.6g %.6g\n", v.A, v.B)
```

```text
0.302983 3.0921e-05
```

### WongSandlerParams

**In plain words:** Finds a and b with the Wong-Sandler rule from the molar excess Gibbs energy and ln gamma that you give, with the interaction matrix k_ij(T).

**Inputs:** As for huron_vidal_params.

**Result:** GeParams (a in Pa m⁶/mol², b in m³/mol); work holds the partial terms.

**It fails when:** An input breaks a stated rule, k_ij(t) is not finite or is >= 1, D is not finite or equals 1, or a or b is not finite and > 0.

**Method:** b = Q / (1 - D) and a = D b R T; the derivation is in the module doc.

<!-- example: wong_sandler_params -->
```go
v, err := cubiceos.WongSandlerParams(gm, x, 300.0, 0.0, []float64{0, 0}, work)
check(err)
fmt.Printf("%.6g %.6g\n", v.A, v.B)
```

```text
0.33205 3.38875e-05
```

### LnPhiGe

**In plain words:** Finds the natural log of the fugacity coefficient of each component for any rule of this module.

**Inputs:** `mix`, `params` (the result of the rule), `t` (K), `p` (Pa), `z` (1): a root of the cubic with z > B, `work` (the slice that the rule filled), `out` (1): n entries.

**Result:** ln phi for each component in out.

**It fails when:** An input breaks a stated rule, z is not above B, a or b is not > 0, or a result is not finite.

**Method:** Uses the partial terms of a and b from the rule in the cubic fugacity expression.

<!-- example: ln_phi_ge -->
```go
v, err := cubiceos.VdwAsymParams(gm, x, 300.0, work)
check(err)
r := v.Reduced(300, 1e5)
z, err := cubiceos.ZPhase(gm.Family(), r.A, r.B, cubiceos.PhaseVapor)
check(err)
check(cubiceos.LnPhiGe(gm, v, 300.0, 1e5, z, work, out))
fmt.Printf("%.6g %.6g\n", out[0], out[1])
```

```text
-0.00201362 -0.00732486
```


## Release notes

Newest first. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.md) and the [Go changelog](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/CHANGELOG.md).

- **Go 0.1.2:** the first Go version. The module has no release tag yet, so build it from a checkout. It holds the family constants, pure and mixture parameters, compressibility roots, fugacity coefficients, residual properties, saturation points, stability tests, the Rachford-Rice solver, Wilson estimates and the pressure-temperature flash. Errors use the sentinels `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`.
- **Calculations, from Rust 0.1.1 (2026-12-08):** the same calculations as the Rust crate of version 0.1.1.
- **Calculations, from Rust 0.1.0 (2026-12-07):** van der Waals, Soave-Redlich-Kwong, Peng-Robinson and PR78 equations; you supply your own substance properties.

## Help

Open an issue at https://github.com/ricemath/ricemath-cubic-eos/issues.

## Technical notes

- Go reference pages: https://pkg.go.dev/ricemath.com/cubic-eos
- Long guide: [docs/go.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/go.md).
- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- A cgo variant in `go/cgo` calls the C library; see [docs/go.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/go.md).
- The tests in `go/` replay the results of the Rust tests. `readme_functions_test.go` runs every example of this page and compares its output with the page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

