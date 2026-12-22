# Pure Go library

`go/` ports the Rust public API in package `cubiceos`, using only the Go standard
library. It has no C dependency. Component constants,
compositions, interactions and volume shifts are caller inputs; no property database
is included. The function comments give parameter lists and validation order.

## Status

| Part | Status |
|---|---|
| 1 | Done |
| 2 | Done |
| 3 | Done |
| 4 | Done |
| 5 | Done |
| 6 | Done |
| 7 | Done |
| 8 | Done |
| 9 (cgo package) | Done |

## Use

The module path is `ricemath.com/cubic-eos`; the package
name is `cubiceos`. Use Go 1.24 or newer. The module has no third-party dependency,
no `require` directive and no `go.sum`.

Install it from the module proxy:

```sh
go get ricemath.com/cubic-eos@latest
```

See [go/README.md](../go/README.md) for a short guide.

Import it as:

```go
import "ricemath.com/cubic-eos"
```

Generic functions accept `float32` and `float64`, including defined types with those
underlying types, through `Float` (`~float32 | ~float64`). Specify the type explicitly
when no argument can supply it, for example `cubiceos.OmegaA[float64](cubiceos.FamilyPr)`.

## API

The following table maps each Rust free function to its Go name. Functions that can
fail return an `error` alongside the result, or just `error` when writing output slices.

| Rust function | Go function | Result units |
|---|---|---|
| `omega_a` | `OmegaA` | Dimensionless |
| `omega_b` | `OmegaB` | Dimensionless |
| `m_factor` | `MFactor` | Dimensionless |
| `alpha` | `Alpha` | Dimensionless |
| `pure_a` | `PureA` | Pa m^6/mol^2 |
| `pure_da_dt` | `PureDaDt` | Pa m^6/(mol^2 K) |
| `pure_b` | `PureB` | m^3/mol |
| `mixture_params` | `MixtureParams` | a, b, da/dT as above |
| `mixture_d2a_dt2` | `MixtureD2aDt2` | Pa m^6/(mol^2 K^2) |
| `z_roots` | `ZRoots` | Dimensionless roots |
| `z_phase` | `ZPhase` | Dimensionless root |
| `ln_phi` | `LnPhi` | Dimensionless array |
| `tangent_plane_distance` | `TangentPlaneDistance` | Dimensionless |
| `stability_test` | `StabilityTest` | Dimensionless distance and trial composition |
| `saturation_pressure` | `SaturationPressure` | Pa |
| `saturation_z` | `SaturationZ` | Two dimensionless roots |
| `saturation_temperature` | `SaturationTemperature` | K |
| `bubble_pressure` | `BubblePressure` | Pa and vapor composition |
| `dew_pressure` | `DewPressure` | Pa and liquid composition |
| `residual_enthalpy` | `ResidualEnthalpy` | J/mol |
| `residual_entropy` | `ResidualEntropy` | J/(mol K) |
| `residual_gibbs` | `ResidualGibbs` | J/mol |
| `pressure` | `Pressure` | Pa |
| `translated_volume` | `TranslatedVolume` | m^3/mol |
| `ln_phi_shift` | `LnPhiShift` | Dimensionless |
| `rachford_rice` | `RachfordRice` | Dimensionless vapor fraction |
| `phase_compositions` | `PhaseCompositions` | Dimensionless liquid and vapor arrays |
| `wilson_k` | `WilsonK` | Dimensionless |
| `wilson_ln_k` | `WilsonLnK` | Dimensionless |
| `wilson_pressure` | `WilsonPressure` | Pa |
| `wilson_bubble_pressure` | `WilsonBubblePressure` | Pa |
| `wilson_dew_pressure` | `WilsonDewPressure` | Pa |
| `wilson_bubble_temperature` | `WilsonBubbleTemperature` | K |
| `wilson_dew_temperature` | `WilsonDewTemperature` | K |
| `wilson_vapor_fraction` | `WilsonVaporFraction` | Dimensionless fraction and K array |
| `wilson_flash` | `WilsonFlash` | Dimensionless fraction, K, liquid and vapor arrays |
| `pt_flash` | `PtFlash` | Flash result and dimensionless liquid and vapor arrays |

| Rust type, method or constant | Go name | Meaning |
|---|---|---|
| `Float` | `Float` | Supported floating-point type set |
| `Family` | `Family` | EOS selection |
| `Family::VanDerWaals`, `Srk`, `Pr`, `Pr78` | `FamilyVanDerWaals`, `FamilySrk`, `FamilyPr`, `FamilyPr78` | Four supported families |
| `Phase` | `Phase` | Root selection |
| `Phase::Liquid`, `Vapor`, `Stable` | `PhaseLiquid`, `PhaseVapor`, `PhaseStable` | Smallest, largest or least Gibbs root |
| `Component<T>` | `Component[T]` | `Tc` (K), `Pc` (Pa), `Omega` (dimensionless) |
| `Reduced<T>` | `Reduced[T]` | Dimensionless `A`, `B` |
| `Reduced::log_term`, `ln_z_minus_b` | `Reduced.LogTerm`, `Reduced.LnZMinusB` | Unchecked dimensionless logarithms |
| `Mixture<T>` | `Mixture[T]` | Borrowed components and interactions |
| `Mixture::new` | `NewMixture` | Validating constructor |
| `Mixture::family`, `components`, `count`, `kij` | `Mixture.Family`, `Mixture.Components`, `Mixture.Count`, `Mixture.Kij` | Accessors |
| `MixParams<T>` | `MixParams[T]` | `A` (a), `B` (b), `DaDt` (da/dT) in SI |
| `MixParams::reduced` | `MixParams.Reduced` | Dimensionless A and B at t, p |
| `Roots<T>` | `Roots[T]` | `Count`, ascending `Z[3]` greater than B; unused entries zero |
| `Flash<T>` | `Flash[T]` | `Phase`, `V`, `ZLiquid`, `ZVapor`, `Iterations` |
| `FlashPhase` | `FlashPhase` | Flash classification |
| `FlashPhase::Liquid`, `Vapor`, `TwoPhase`, `Single` | `FlashPhaseLiquid`, `FlashPhaseVapor`, `FlashPhaseTwoPhase`, `FlashPhaseSingle` | Single means trivial fixed point, V is NaN |
| `Error` | `error` | Standard Go error interface; concrete variants below |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | Argument `Name` and `Reason` |
| `Error::NoValue` | `NoValueError`, `ErrNoValue` | `Reason` |
| `Error::NoConvergence` | `NoConvergenceError`, `ErrNoConvergence` | `Reason` |
| `GAS_CONSTANT` | `GasConstant` | R in J/(mol K) |
| `MIX_WORK` | No exported constant; use `3*n` | Mixture scratch entries |
| `FLASH_WORK` | `FlashWork` | Six scratch entries per component |
| `SATURATION_WORK` | `SaturationWork` | Six scratch entries per component |
| Crate version | `Version` | Version of the ported crate |

`Family.String`, `Phase.String` and `FlashPhase.String` give classification names.
Pass valid family and phase constants. Constructors and fallible functions check
inputs; the `Reduced` helpers and `MixParams.Reduced` are unchecked.

Units are SI: t and Tc in K, p and Pc in Pa, v and b in m^3/mol, a in Pa m^6/mol^2,
da/dT in Pa m^6/(mol^2 K), enthalpy and Gibbs energy in J/mol, entropy in J/(mol K).
A, B, Z, omega, kij, K and mole fractions are dimensionless. Mole fractions are
normalized by their sum. Inputs must be finite; temperatures and pressures positive;
omega lies in [-1, 3]; the alpha root factor must stay positive.

`NewMixture` borrows its slices: keep components and interactions unchanged while
using it. Empty kij means zero interactions; otherwise supply a symmetric row-major
n by n array with zero diagonal and entries less than 1. Fractions are nonnegative
and have positive sum. Work and output slices belong to the caller; provide separate
storage, with sizes from function comments. Mixture parameters, residual properties,
fugacity and pressure use `3*n` work entries; `TangentPlaneDistance` uses `5*n`; `StabilityTest` uses
`6*n`; `BubblePressure` and `DewPressure` use `SaturationWork*n`; `PtFlash` uses
`FlashWork*n`. Output composition slices need n entries.

`PtFlash` uses Wilson initialization and successive substitution with a 500-step
limit. It performs no stability test. The single-phase and trivial-solution
classifications therefore have the limits described in [PLAN.md](../PLAN.md).

## Errors

The three sentinels are `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`.
Use `errors.Is(err, cubiceos.ErrInvalidInput)` to check a category, including a wrapped
error. Use `errors.As(err, &detail)` with `var detail *cubiceos.InvalidInputError`
to read `Name` and `Reason`; the other concrete pointer types expose `Reason`.

Their `Error()` texts match the Rust `Display` templates:

| Concrete Go error | Text |
|---|---|
| `*InvalidInputError` | `invalid input {name}: {reason}` |
| `*NoValueError` | `no value: {reason}` |
| `*NoConvergenceError` | `no convergence: {reason}` |

Invalid input names the first invalid argument in validation order. No value means
a nonfinite result or an unavailable physical root. No convergence means an
iteration exhausted its step limit. Inspect a result only after checking its error.
The marked example below demonstrates both category and detail inspection.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`; Go also computes the
`float32` transcendental operations in `float64` before converting back.
Go results can differ from Rust results in the last bits and are not bit-identical.

The Go tests hold every replayed result within its fixture row's tolerance, using
the same bounds as the Rust tests: `|y-o| <= k*eps*scale`, with exact zero when the
oracle is zero. These checks cover the test inputs, not all possible valid inputs.
Products that feed a sum are written `T(x*y) + z` to force rounding of the product
and prevent an architecture from fusing those operations into an FMA. Deliberate
fused operations, such as Rachford-Rice denominators, use `math.FMA`; its float32
wrapper can double round.

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, with mixtures
from `cases.tsv`. They check route O bounds, available route X values, monotonic
route P groups, and error categories and argument names. Additional replays use
`tests/data/mixing_d2a.tsv`, `mixing_d2a_f32.tsv`, `wilson_saturation.tsv` and
`wilson_saturation_f32.tsv`, `wilson_flash.tsv` and `wilson_flash_f32.tsv`. Pure saturation, stability, equilibrium, material
balances, input order, slice tails and error wrapping have separate Go checks.

Run the examples and document checks from the repository root:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

The repository gate is `tools/gate.sh`. Its Go steps run these commands from `go/`
(the formatters check the whole `go/` directory from the repository root):

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

`golangci-lint` reads `go/.golangci.yml`. Format checks must print no paths.
The gate uses local tooling with `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`.
Missing optional tools print SKIPPED. Without a C compiler it runs Go tests and
benchmarks with `CGO_ENABLED=0` and skips the race detector. Cross builds include
big-endian linux/s390x; they check compilation, not execution on those targets.

## Example

[go/example_test.go](../go/example_test.go) contains five runnable examples:
`ExampleOmegaA`, `ExampleMixtureParams`, `ExampleResidualEnthalpy`, `ExampleWilsonK`
and `Example_errors`. They use the first good fixture row for each named function,
and the first error row (`m_factor`, `InvalidInput:omega`). Values print to ten
significant digits. `go test` checks each `Output` comment.

The following marked bodies use the import above and `fmt` from the standard
library. The error example also imports `errors` and `math`. `TestDocsGoHoldsTheExample`
checks both bodies and their combined output against this document.

```go
a := cubiceos.OmegaA[float64](cubiceos.FamilyVanDerWaals)
fmt.Printf("omega_a %.10g\n", a)
```

```go
_, err := cubiceos.MFactor(cubiceos.FamilyVanDerWaals, math.NaN())
fmt.Printf("invalid input: %t\n", errors.Is(err, cubiceos.ErrInvalidInput))
var detail *cubiceos.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument: %s\nreason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
omega_a 0.421875
invalid input: true
argument: omega
reason: must be finite and in [-1, 3]
error: invalid input omega: must be finite and in [-1, 3]
```

## cgo package

The optional package imports as
`ricemath.com/cubic-eos/cgo` (package name `cubiceoscgo`).
It calls the Rust implementation through the C library and gives the Rust results.
Build the static library from the repository root before building Go with cgo:

```sh
cargo build --release -p ricemath-cubic-eos-capi
cd go
go test -race ./cgo/
go test -run '^$' -bench . -benchtime 100ms ./cgo/
```

A C compiler and `CGO_ENABLED=1` are required. The link flags use the repository's
`target/release/libricemath_cubic_eos_capi.a`, `dl`, `pthread` and `m`; this setup
is intended for the host Linux build. With `CGO_ENABLED=0`, only the package
comment builds, so the pure Go package remains available on every cross target.

Functions without a suffix take `float64`; `F32` functions take `float32`.
Arguments and results reuse the pure Go types. All 27 numerical C operations are
covered, including `NewMixture` for C mixture validation and the free function
`Reduced` for the unchecked `MixParams.Reduced` method. Pure Go functions without
C exports are listed in the cgo package comment. Each call owns its C error detail;
core errors map to the same Go concrete error types and preserve the core input
name and reason. C faults report their status name and code. `OmegaA` and `OmegaB`
panic on an invalid family, since their Go signatures return only a value.

C mixtures have a 64-component limit. Supply separate input, output and work
storage. Work lengths retain Go validation, but C uses stack scratch except for
`MixtureParams`; other work contents are unspecified. The wrapper reconstructs
interactions from the Go mixture's accessors for each call.

One run on an 11th Gen Intel Core i7-11850H, using the first good fixture row for
each function and preparing arguments outside the timed loop, gave:

| Benchmark | ns/op |
|---|---:|
| `BenchmarkOmegaAGo` | 4.053 |
| `BenchmarkOmegaACgo` | 195.6 |
| `BenchmarkPtFlashGo` | 78462 |
| `BenchmarkPtFlashCgo` | 18689 |

These measurements use `-benchtime 100ms`; timings vary by system and workload.
The gate runs each benchmark once as an execution check. Choose the pure Go
package by default for simple builds and cross compilation. Choose cgo when exact
Rust results are needed, or after measuring a computational workload that can
outweigh the C call and conversion overhead.

Agreement tests replay both fixture precisions against the oracle and compare
Go/C differences within twice each fixture bound. This run found identical bits
in 2715 of 2862 float64 value rows and 2682 of 2862 float32 value rows.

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

