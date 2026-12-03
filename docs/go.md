# Pure Go library

`go/` ports the Rust public API in package `cubiceos`, using only the Go standard
library. It has no C dependency and is not published. Component constants,
compositions, interactions and volume shifts are caller inputs; no property database
is included. The function comments give parameter lists and validation order.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point types and errors | Done |
| 2 | EOS families and pure parameters | Done |
| 3 | Mixing and Rachford-Rice | Done |
| 4 | Roots and phase selection | Done |
| 5 | Fugacity and saturation | Done |
| 6 | Residual properties, volume and Wilson estimates | Done |
| 7 | PT flash and full function coverage | Done |
| 8 | Document and checked examples | Done |
| 9 | cgo package | Planned |

## Use

The module path is `github.com/ricemath/ricemath-cubic-eos-rust/go`; the package
name is `cubiceos`. Use Go 1.24 or newer. The module has no third-party dependency,
no `require` directive and no `go.sum`.

Until publication, use a clone and add these lines to your application's `go.mod`,
adjusting the local path to the clone:

```go
require github.com/ricemath/ricemath-cubic-eos-rust/go v0.0.0

replace github.com/ricemath/ricemath-cubic-eos-rust/go => ../ricemath-cubic-eos-rust/go
```

Import it as:

```go
import "github.com/ricemath/ricemath-cubic-eos-rust/go"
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
roots used for fugacity and pressure use `3*n` work entries; `TangentPlaneDistance` uses `5*n`; `StabilityTest` uses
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

The following marked bodies use the import above; the error example also imports
`errors`, `fmt` and `math` from the standard library. `TestDocsGoHoldsTheExample`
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
