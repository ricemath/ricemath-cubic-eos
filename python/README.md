# pyrmathcubiceos

`pyrmathcubiceos` calculates properties of gases and liquids with cubic equations of state.
It is for engineers and scientists who work in Python.
It has the van der Waals, Soave-Redlich-Kwong (SRK), Peng-Robinson and Peng-Robinson 1978 methods.
It calculates pressure, compressibility, fugacity and vapor-liquid equilibrium in SI units.

## Install

```sh
pip install pyrmathcubiceos
```

- You need Python 3.10 or later.
- There are wheels for Linux x86_64 and aarch64 (manylinux and musllinux).
- There are wheels for macOS x86_64 and arm64, and for Windows AMD64.
- A wheel has no runtime dependency.
- A wheel holds the C library of the Rust core, and the package calls it through `ctypes`.

Read the [install guide](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python-notes.md).

## Example

This example calculates a flash of two components at 250 K and 3 MPa.
The component constants are example inputs.
The package has no component data, so you supply all constants.

```python
import pyrmathcubiceos as eos

# Critical temperature (K), critical pressure (Pa), acentric factor.
methane = eos.Component(190.564, 4.5992e6, 0.01142)
butane = eos.Component(425.125, 3.796e6, 0.201)
mix = eos.Mixture(eos.Family.PR, (methane, butane))

work = [0.0] * 24  # 12 items for each component
x, y = [0.0, 0.0], [0.0, 0.0]  # the call fills these lists
flash = eos.pt_flash(mix, [0.4, 0.6], 250, 3e6, work, x, y)

print(f"vapor fraction {flash.v:.4f}")
print(f"methane in liquid {x[0]:.4f}")
print(f"methane in vapor {y[0]:.4f}")
```

The example prints:

```text
vapor fraction 0.2160
methane in liquid 0.2412
methane in vapor 0.9765
```

## What you can calculate

Each function also has a 32-bit version with the suffix `_f32`, for example `pt_flash_f32`.

- Equation constants: `omega_a` (attraction), `omega_b` (covolume), `m_factor` (alpha factor),
  `alpha` (attraction multiplier).
- Pure component: `pure_a` (attraction), `pure_da_dt` (its temperature derivative),
  `pure_b` (covolume).
- Mixture: `mixture_params` (a, b and da/dT), `mixture_d2a_dt2` (second temperature derivative).
- Compressibility and volume: `z_roots` (all roots), `z_phase` (the root of one phase),
  `pressure` (from molar volume), `translated_volume` (volume shift).
- Fugacity: `ln_phi` (log fugacity coefficients), `ln_phi_shift` (volume shift correction).
- Residual properties: `residual_enthalpy`, `residual_entropy`, `residual_gibbs` (Gibbs energy).
- Wilson estimates: `wilson_k` (K value), `wilson_ln_k` (its log), `wilson_pressure`
  (vapor pressure), `wilson_vapor_fraction`, `wilson_flash`.
- Wilson mixture points: `wilson_bubble_pressure`, `wilson_dew_pressure`,
  `wilson_bubble_temperature`, `wilson_dew_temperature`.
- Phase split: `rachford_rice` (vapor fraction), `phase_compositions` (liquid and vapor),
  `pt_flash` (flash at pressure and temperature).
- Stability: `tangent_plane_distance`, `stability_test`.
- Saturation, pure component: `saturation_pressure`, `saturation_z` (both roots),
  `saturation_temperature`.
- Saturation, mixture: `bubble_pressure`, `dew_pressure`.

The input and result types are `Component`, `Mixture`, `Family`, `Phase`, `MixParams`, `Roots`
and `Flash`. The [Python document](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python.md)
describes the API.

## Errors and number types

A failed call raises a subclass of `CubicEosError`:

| Exception | Kind | Also a subclass of |
|---|---|---|
| `InvalidInputError` | 1 | `ValueError` |
| `NoValueError` | 2 | `ArithmeticError` |
| `NoConvergenceError` | 3 | `ArithmeticError` |
| `NullPointerError` | 4 | `ValueError` |
| `PanicError` | 5 | `RuntimeError` |
| `UnknownError` | 6 | `RuntimeError` |

The error has the fields `status`, `kind`, `kind_name`, `name` (the argument), `reason` and
`position`. It also has `expected`, `found`, `index`, `expected_value` and `found_value`.
A field that has no value is `None`.
A failed call does not change your output lists.
If the C library is missing, the import raises `LibraryNotFoundError`.

You can give numbers as Python `int` or `float`.
The functions without a suffix calculate in 64-bit floating point.
The `_f32` functions calculate in 32-bit floating point.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/validation-report.json)
measures 23 functions of the Rust core in each float type, with 3,153 test rows for each type.
These rows include 291 error rows.
A second reference route covers 2,815 64-bit rows and 2,686 32-bit rows.
The main reference values use 60-digit arithmetic, and an 80-digit route checks them.
The results are measurements on test data, not a guarantee for all inputs.
The test data exclude near-double roots and Gibbs energy ties.

## Rust core

The package calls the Rust crate
[`ricemath-cubic-eos`](https://crates.io/crates/ricemath-cubic-eos).
A Python function gives the same bits as the Rust function.

## Licence

`MIT OR Apache-2.0`
