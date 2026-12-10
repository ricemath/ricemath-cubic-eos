# cubiceos

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/cubic-eos.svg)](https://pkg.go.dev/ricemath.com/cubic-eos)

This package calculates cubic equations of state for pure fluids and mixtures: mixture parameters, compressibility roots, fugacity, residual properties, saturation points, stability tests and flashes. It is a port of the Rust crate ricemath-cubic-eos of the same repository.

## Install

```sh
go get ricemath.com/cubic-eos@latest
```

Use the Go version of the `go` line of go.mod (Go 1.24 or newer). The package needs no cgo and no other module.

## Example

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

## Functions

| Name | What it does |
|---|---|
| `OmegaA`, `OmegaB`, `MFactor`, `Alpha` | Family constants and the alpha function |
| `PureA`, `PureDaDt`, `PureB` | Pure component a, da/dT and b |
| `MixtureParams`, `MixtureD2aDt2` | Mixture a, b, da/dT and d2a/dT2 |
| `ZRoots`, `ZPhase` | Compressibility roots and root selection |
| `LnPhi`, `LnPhiShift` | Fugacity coefficients and the volume shift term |
| `TangentPlaneDistance`, `StabilityTest` | Phase stability |
| `SaturationPressure`, `SaturationZ`, `SaturationTemperature` | Pure saturation |
| `BubblePressure`, `DewPressure` | Mixture bubble and dew pressure |
| `ResidualEnthalpy`, `ResidualEntropy`, `ResidualGibbs` | Residual properties |
| `Pressure`, `TranslatedVolume` | Pressure and shifted volume |
| `RachfordRice`, `PhaseCompositions` | Flash material balance |
| `WilsonK`, `WilsonLnK`, `WilsonPressure`, `WilsonBubblePressure`, `WilsonDewPressure`, `WilsonBubbleTemperature`, `WilsonDewTemperature`, `WilsonVaporFraction`, `WilsonFlash` | Wilson estimates |
| `PtFlash` | Pressure-temperature flash |
| `Float`, `Family`, `Phase`, `Component`, `Mixture`, `NewMixture`, `MixParams`, `Roots`, `Flash`, `FlashPhase`, `Reduced` | Types |
| `GasConstant`, `FlashWork`, `SaturationWork`, `Version` | Constants |

## Errors

A function that can fail returns an `error`. The sentinels are `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`. Use `errors.Is` to check a category. Use `errors.As` with `*InvalidInputError` to read `Name` and `Reason`. Check the error before you use the result.

## Accuracy

Go results can differ from Rust results in the last bits. They are not bit-identical. The Go tests hold every replayed result within the tolerance of its fixture row. The same bounds are used as in the Rust tests. These checks cover the test inputs, not all possible valid inputs.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/cubic-eos
- https://github.com/ricemath/ricemath-cubic-eos/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
