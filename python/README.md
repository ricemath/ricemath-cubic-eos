# pyrmathcubiceos

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
For example, an engineer can estimate how much liquid forms when a gas mixture cools in a tank.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

`pyrmathcubiceos` is the Python package of this library.
It has the van der Waals, Soave-Redlich-Kwong (SRK), Peng-Robinson (PR) and Peng-Robinson 1978 (PR78) methods.
These methods are cubic equations of state: each one links the pressure, the temperature and the volume of a fluid.
You do not need to know Rust. You call plain Python functions with `float` numbers and lists.
All values are in SI units: kelvin (K), pascal (Pa), cubic metre per mole (m³/mol) and joule (J).

## Install

```sh
pip install pyrmathcubiceos
```

- You need Python 3.10 or later.
- Wheels (ready-made packages) exist for Linux x86_64 and aarch64, macOS x86_64 and arm64, and Windows AMD64.
- The package has no other Python package to install.
- Use this line to import the package:

```py
import pyrmathcubiceos as eos
```

| Platform | Package | State |
| --- | --- | --- |
| Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows AMD64 | Wheel | On PyPI |
| Any platform with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | Wheel | Built by the workflow; not on PyPI yet |

Read the [install guide](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python-notes.md).
The [Python guide](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python.md) has the notes for builds from source and for the C library search.

## Quick start

This program does a flash of a two-component mixture at 250 K and 3 MPa.
A flash finds how much of the mixture is vapor and what each phase holds.
The package has no table of substance data, so you give the constants of each substance.
The constants in the example are sample inputs.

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

The program prints:

```text
vapor fraction 0.2160
methane in liquid 0.2412
methane in vapor 0.9765
```

A failed call raises an exception.
This program gives a temperature below zero, and it catches the error:

```python
import pyrmathcubiceos as eos

methane = eos.Component(190.564, 4.5992e6, 0.01142)

try:
    eos.pure_a(eos.Family.PR, methane, -1)  # a temperature below zero is not valid
except eos.InvalidInputError as error:
    print("invalid input:", error.name, "-", error.reason)
```

The program prints:

```text
invalid input: t - must be finite and greater than 0
```

## Functions

Each function has an `_f32` form, for example `pt_flash_f32`. It has the same arguments and calculates in 32-bit floating point.
Each function section names its inputs, its result, its errors, an example and its method.

How to build the inputs:

- `eos.Component(tc, pc, omega)`: a substance. `tc` is the critical temperature in K. `pc` is the critical pressure in Pa. `omega` is the acentric factor (no unit).
- `eos.Family`: the equation. The values are `VAN_DER_WAALS` (0), `SRK` (1), `PR` (2) and `PR78` (3).
- `eos.Phase`: the root to choose. The values are `LIQUID` (0), `VAPOR` (1) and `STABLE` (2).
- `eos.Mixture(family, comps, kij)`: a family, a tuple of `Component` objects and an optional table of pair interaction values `kij`. The table has one row after another. An empty table means all zeros.
- Lists such as `work`, `out`, `x` and `y` hold floats. The call fills the lists that it writes to. A failed call does not change them.

Index of the functions:

- [`omega_a`](#omega_a)
- [`omega_b`](#omega_b)
- [`m_factor`](#m_factor)
- [`alpha`](#alpha)
- [`pure_a`](#pure_a)
- [`pure_da_dt`](#pure_da_dt)
- [`pure_b`](#pure_b)
- [`mixture_params`](#mixture_params)
- [`mixture_d2a_dt2`](#mixture_d2a_dt2)
- [`z_roots`](#z_roots)
- [`z_phase`](#z_phase)
- [`pressure`](#pressure)
- [`translated_volume`](#translated_volume)
- [`ln_phi_shift`](#ln_phi_shift)
- [`ln_phi`](#ln_phi)
- [`residual_enthalpy`](#residual_enthalpy)
- [`residual_entropy`](#residual_entropy)
- [`residual_gibbs`](#residual_gibbs)
- [`rachford_rice`](#rachford_rice)
- [`phase_compositions`](#phase_compositions)
- [`wilson_k`](#wilson_k)
- [`wilson_ln_k`](#wilson_ln_k)
- [`wilson_pressure`](#wilson_pressure)
- [`wilson_bubble_pressure`](#wilson_bubble_pressure)
- [`wilson_bubble_temperature`](#wilson_bubble_temperature)
- [`wilson_dew_pressure`](#wilson_dew_pressure)
- [`wilson_dew_temperature`](#wilson_dew_temperature)
- [`wilson_vapor_fraction`](#wilson_vapor_fraction)
- [`wilson_flash`](#wilson_flash)
- [`pt_flash`](#pt_flash)
- [`tangent_plane_distance`](#tangent_plane_distance)
- [`stability_test`](#stability_test)
- [`saturation_pressure`](#saturation_pressure)
- [`saturation_z`](#saturation_z)
- [`saturation_temperature`](#saturation_temperature)
- [`bubble_pressure`](#bubble_pressure)
- [`dew_pressure`](#dew_pressure)
- [`alpha_derivs`](#alpha_derivs)
- [`pure_a_derivs`](#pure_a_derivs)
- [`pressure_alpha`](#pressure_alpha)
- [`z_alpha`](#z_alpha)
- [`ln_phi_alpha`](#ln_phi_alpha)
- [`mixture_pressure_alpha`](#mixture_pressure_alpha)
- [`mixture_z_alpha`](#mixture_z_alpha)
- [`mixture_ln_phi_alpha`](#mixture_ln_phi_alpha)
- [`ge_params`](#ge_params)
- [`ge_ln_phi`](#ge_ln_phi)
- [`kij_value`](#kij_value)
- [`pt_flash_stable`](#pt_flash_stable)
- [`ph_flash`](#ph_flash)
- [`ps_flash`](#ps_flash)
- [`critical_point`](#critical_point)
- [`critical_point_from`](#critical_point_from)
- [`phase_envelope`](#phase_envelope)
- [`phase_envelope_with_options`](#phase_envelope_with_options)
- [`full_phase_envelope`](#full_phase_envelope)

Not in this language: deltas, new, family, components, count, kij, reduced, log_term, ln_z_minus_b, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel.
These items are helpers of the Rust core. The Python classes `Component` and `Mixture` replace them.

### `omega_a`

- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:**

  ```pyi
  def omega_a(family: int) -> float: ...
  ```

  The form `omega_a_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
- **Result:** `float`. The dimensionless attraction constant.
- **Errors:**

  - None. This function raises no library error for valid arguments.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.omega_a(eos.Family.PR):.6g}")
  ```

  The example prints:

  ```text
  0.457236
  ```
- **Method:** Selects the family constant and rounds it to the chosen precision.

### `omega_b`

- **In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

- **Call:**

  ```pyi
  def omega_b(family: int) -> float: ...
  ```

  The form `omega_b_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
- **Result:** `float`. The dimensionless co-volume constant.
- **Errors:**

  - None. This function raises no library error for valid arguments.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.omega_b(eos.Family.PR):.6g}")
  ```

  The example prints:

  ```text
  0.0777961
  ```
- **Method:** Selects the family constant and rounds it to the chosen precision.

### `m_factor`

- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:**

  ```pyi
  def m_factor(family: int, omega: float) -> float: ...
  ```

  The form `m_factor_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `omega` | `float` | none | acentric factor | finite acentric factor in [-1, 3] |
- **Result:** `float`. The dimensionless factor m.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): omega is nonfinite or outside [-1, 3]. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.m_factor(eos.Family.PR, 0.01142):.6g}")
  ```

  The example prints:

  ```text
  0.392217
  ```
- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### `alpha`

- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:**

  ```pyi
  def alpha(family: int, omega: float, tr: float) -> float: ...
  ```

  The form `alpha_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `omega` | `float` | none | acentric factor | finite acentric factor in [-1, 3] |
  | `tr` | `float` | none | temperature divided by the critical temperature | finite temperature ratio T/Tc > 0; its root factor must be positive |
- **Result:** `float`. The dimensionless attraction multiplier.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. Correct the input that breaks a limit in the Inputs table.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.alpha(eos.Family.PR, 0.01142, 0.8):.6g}")
  ```

  The example prints:

  ```text
  1.08453
  ```
- **Method:** Squares the temperature root factor.

### `pure_a`

- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:**

  ```pyi
  def pure_a(family: int, comp: Component, t: float) -> float: ...
  ```

  The form `pure_a_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `t` | `float` | K | temperature | finite temperature > 0. The root factor must be positive |
- **Result:** `float`. Attraction a in Pa m⁶/mol².
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.pure_a(eos.Family.PR, methane, 250):.6g}")
  ```

  The example prints:

  ```text
  0.221928
  ```
- **Method:** Scales the critical attraction parameter by alpha.

### `pure_da_dt`

- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:**

  ```pyi
  def pure_da_dt(family: int, comp: Component, t: float) -> float: ...
  ```

  The form `pure_da_dt_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `t` | `float` | K | temperature | finite temperature > 0. The root factor must be positive |
- **Result:** `float`. The derivative da/dT in Pa m⁶/(mol² K).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.pure_da_dt(eos.Family.PR, methane, 250):.6g}")
  ```

  The example prints:

  ```text
  -0.000422909
  ```
- **Method:** Differentiates the attraction rule analytically.

### `pure_b`

- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:**

  ```pyi
  def pure_b(family: int, comp: Component) -> float: ...
  ```

  The form `pure_b_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
- **Result:** `float`. Co-volume b in m³/mol.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): a component field breaks a stated rule or the result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.pure_b(eos.Family.PR, methane):.6g}")
  ```

  The example prints:

  ```text
  2.6801e-05
  ```
- **Method:** Scales the critical molar volume by the family constant.

### `mixture_params`

- **In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

- **Call:**

  ```pyi
  def mixture_params(mix: Mixture, x: list[float], t: float, work: list[float]) -> MixParams: ...
  ```

  The form `mixture_params_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
- **Result:** `MixParams`. MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K). The class `MixParams` has the fields `a` (Pa m⁶/mol²), `b` (m³/mol) and `da_dt` (Pa m⁶/(mol² K)).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  params = eos.mixture_params(mix, x, 250, work)
  print(params)
  ```

  The example prints:

  ```text
  MixParams(a=1.0818242397405422, b=5.4184772748876255e-05, da_dt=-0.001955627773485927)
  ```
- **Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### `mixture_d2a_dt2`

- **In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

- **Call:**

  ```pyi
  def mixture_d2a_dt2(mix: Mixture, x: list[float], t: float, work: list[float]) -> float: ...
  ```

  The form `mixture_d2a_dt2_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
- **Result:** `float`. The second derivative of a in Pa m⁶/(mol² K²).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  print(f"{eos.mixture_d2a_dt2(mix, x, 250, work):.6g}")
  ```

  The example prints:

  ```text
  5.67886e-06
  ```
- **Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### `z_roots`

- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:**

  ```pyi
  def z_roots(family: int, a: float, b: float) -> Roots: ...
  ```

  The form `z_roots_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `a` | `float` | none | reduced attraction A, or a result list | finite reduced attraction A >= 0 |
  | `b` | `float` | none | reduced co-volume B | finite reduced co-volume B > 0 |
- **Result:** `Roots`. Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots. The class `Roots` has the fields `count` (int, how many roots: 1 to 3) and `z` (tuple of floats, ascending).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): a or B breaks a stated rule, no root is greater than B, or a required result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  roots = eos.z_roots(eos.Family.PR, 0.5, 0.05)
  print(roots)
  ```

  The example prints:

  ```text
  Roots(count=1, z=(0.06714821794900586,))
  ```
- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `z_phase`

- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:**

  ```pyi
  def z_phase(family: int, a: float, b: float, phase: int) -> float: ...
  ```

  The form `z_phase_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `a` | `float` | none | reduced attraction A, or a result list | finite reduced attraction A >= 0 |
  | `b` | `float` | none | reduced co-volume B | finite reduced co-volume B > 0 |
  | `phase` | `int` | none | which root to pick | Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie |
- **Result:** `float`. One dimensionless compressibility factor Z > B.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): a or B breaks a stated rule, no root is greater than B, or a required result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.z_phase(eos.Family.PR, 0.5, 0.05, eos.Phase.VAPOR):.6g}")
  ```

  The example prints:

  ```text
  0.0671482
  ```
- **Method:** Selects from z_roots by size or residual Gibbs energy.

### `pressure`

- **In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

- **Call:**

  ```pyi
  def pressure(mix: Mixture, x: list[float], t: float, v: float, work: list[float]) -> float: ...
  ```

  The form `pressure_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `v` | `float` | m³/mol | volume or vapor fraction | finite volume > 0 and > the computed co-volume b |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
- **Result:** `float`. Pressure in Pa; the returned finite value can be negative.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  print(f"{eos.pressure(mix, x, 250, 1e-3, work):.6g}")
  ```

  The example prints:

  ```text
  1.21905e+06
  ```
- **Method:** Evaluates the chosen cubic pressure model without volume translation.

### `translated_volume`

- **In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

- **Call:**

  ```pyi
  def translated_volume(x: list[float], c: list[float], v: float) -> float: ...
  ```

  The form `translated_volume_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `list[float]` | mol or fraction | amounts of each component | finite amounts >= 0, with a finite sum > 0 |
  | `c` | `list[float]` | m³/mol | volume shift | one finite shift per entry of x; either sign |
  | `v` | `float` | m³/mol | volume or vapor fraction | finite unshifted volume; either sign |
- **Result:** `float`. The shifted molar volume in m³/mol; it can be zero or negative.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): the composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.translated_volume([0.4, 0.6], [1e-6, 2e-6], 1e-3):.6g}")
  ```

  The example prints:

  ```text
  0.0009984
  ```
- **Method:** Subtracts the composition-weighted shift from v.

### `ln_phi_shift`

- **In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

- **Call:**

  ```pyi
  def ln_phi_shift(c: float, t: float, p: float) -> float: ...
  ```

  The form `ln_phi_shift_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `float` | m³/mol | volume shift | finite component shift; either sign |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
- **Result:** `float`. An additive dimensionless correction to ln phi.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule or the result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.ln_phi_shift(1e-6, 250, 3e6):.6g}")
  ```

  The example prints:

  ```text
  -0.00144327
  ```
- **Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### `ln_phi`

- **In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

- **Call:**

  ```pyi
  def ln_phi(
      mix: Mixture, x: list[float], t: float, p: float, z: float, work: list[float], out: list[float]
  ) -> None: ...
  ```

  The form `ln_phi_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `z` | `float` | none | feed amounts, or the compressibility factor | finite compressibility factor > 0 and > B at this state |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
  | `out` | `list[float]` | none | list that the call fills | a list that the call fills, output with at least n entries |
- **Result:** `None`. Writes n dimensionless natural logarithms of fugacity coefficients.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  out = [0.0, 0.0]
  eos.ln_phi(mix, x, 250, 3e6, 0.9, work, out)
  print([f"{v:.6g}" for v in out])
  ```

  The example prints:

  ```text
  ['-0.427783', '-1.70717']
  ```
- **Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### `residual_enthalpy`

- **In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

- **Call:**

  ```pyi
  def residual_enthalpy(
      mix: Mixture, x: list[float], t: float, p: float, z: float, work: list[float]
  ) -> float: ...
  ```

  The form `residual_enthalpy_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `z` | `float` | none | feed amounts, or the compressibility factor | finite compressibility factor > 0 and > B at this state |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
- **Result:** `float`. Residual enthalpy in J/mol.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  print(f"{eos.residual_enthalpy(mix, x, 250, 3e6, 0.9, work):.6g}")
  ```

  The example prints:

  ```text
  -2535.31
  ```
- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_entropy`

- **In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

- **Call:**

  ```pyi
  def residual_entropy(
      mix: Mixture, x: list[float], t: float, p: float, z: float, work: list[float]
  ) -> float: ...
  ```

  The form `residual_entropy_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `z` | `float` | none | feed amounts, or the compressibility factor | finite compressibility factor > 0 and > B at this state |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
- **Result:** `float`. Residual entropy in J/(mol K).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  print(f"{eos.residual_entropy(mix, x, 250, 3e6, 0.9, work):.6g}")
  ```

  The example prints:

  ```text
  -4.52959
  ```
- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_gibbs`

- **In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

- **Call:**

  ```pyi
  def residual_gibbs(
      mix: Mixture, x: list[float], t: float, p: float, z: float, work: list[float]
  ) -> float: ...
  ```

  The form `residual_gibbs_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `z` | `float` | none | feed amounts, or the compressibility factor | finite compressibility factor > 0 and > B at this state |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
- **Result:** `float`. Residual Gibbs energy in J/mol.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  print(f"{eos.residual_gibbs(mix, x, 250, 3e6, 0.9, work):.6g}")
  ```

  The example prints:

  ```text
  -1402.92
  ```
- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `rachford_rice`

- **In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

- **Call:**

  ```pyi
  def rachford_rice(z: list[float], k: list[float]) -> float: ...
  ```

  The form `rachford_rice_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `list[float]` | mol or fraction | feed amounts, or the compressibility factor | feed composition with one or more finite entries >= 0 and a finite sum > 0 |
  | `k` | `list[float]` | none | K values (vapor-to-liquid ratios) | exactly one finite K value > 0 per feed entry |
- **Result:** `float`. A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  print(f"{eos.rachford_rice([0.4, 0.6], [5.0, 0.1]):.6g}")
  ```

  The example prints:

  ```text
  0.294444
  ```
- **Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### `phase_compositions`

- **In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

- **Call:**

  ```pyi
  def phase_compositions(
      z: list[float], k: list[float], v: float, x: list[float], y: list[float]
  ) -> None: ...
  ```

  The form `phase_compositions_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `list[float]` | mol or fraction | feed amounts, or the compressibility factor | feed composition with one or more finite entries >= 0 and a finite sum > 0 |
  | `k` | `list[float]` | none | K values (vapor-to-liquid ratios) | exactly one finite K value > 0 per feed entry |
  | `v` | `float` | none | volume or vapor fraction | finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0 |
  | `x` | `list[float]` | none | amounts of each component | a list that the call fills, liquid and vapor outputs, each with at least one slot per feed entry |
  | `y` | `list[float]` | none | vapor amounts | a list that the call fills, liquid and vapor outputs, each with at least one slot per feed entry |
- **Result:** `None`. Writes liquid x and vapor y; with a balance root, each phase sums to one.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule or an output value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  x, y = [0.0, 0.0], [0.0, 0.0]
  eos.phase_compositions([0.4, 0.6], [5.0, 0.1], 0.3, x, y)
  print([f"{v:.6g}" for v in x])
  print([f"{v:.6g}" for v in y])
  ```

  The example prints:

  ```text
  ['0.181818', '0.821918']
  ['0.909091', '0.0821918']
  ```
- **Method:** Uses the component amount balance and multiplies liquid fractions by K.

### `wilson_k`

- **In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

- **Call:**

  ```pyi
  def wilson_k(comp: Component, t: float, p: float) -> float: ...
  ```

  The form `wilson_k_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
- **Result:** `float`. A dimensionless K estimate.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): a component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.wilson_k(methane, 250, 3e6):.6g}")
  ```

  The example prints:

  ```text
  5.58038
  ```
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_ln_k`

- **In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

- **Call:**

  ```pyi
  def wilson_ln_k(comp: Component, t: float, p: float) -> float: ...
  ```

  The form `wilson_ln_k_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
- **Result:** `float`. The dimensionless natural logarithm of the K estimate.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): a component or state input breaks a stated rule or the result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.wilson_ln_k(methane, 250, 3e6):.6g}")
  ```

  The example prints:

  ```text
  1.71926
  ```
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_pressure`

- **In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

- **Call:**

  ```pyi
  def wilson_pressure(comp: Component, t: float) -> float: ...
  ```

  The form `wilson_pressure_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `t` | `float` | K | temperature | finite temperature > 0 |
- **Result:** `float`. An estimated vapor pressure in Pa.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): a component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.wilson_pressure(methane, 150):.6g}")
  ```

  The example prints:

  ```text
  1.0579e+06
  ```
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_bubble_pressure`

- **In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

  ```pyi
  def wilson_bubble_pressure(comps: tuple[Component, ...], x: list[float], t: float) -> float: ...
  ```

  The form `wilson_bubble_pressure_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comps` | `tuple[Component, ...]` | none | the substances | a nonempty tuple; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3] |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
- **Result:** `float`. The estimated bubble pressure in Pa.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, no finite result exists. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.wilson_bubble_pressure((methane, butane), [0.4, 0.6], 250):.6g}")
  ```

  The example prints:

  ```text
  6.72125e+06
  ```
- **Method:** Combines pure Wilson pressures with composition weights.

### `wilson_bubble_temperature`

- **In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

  ```pyi
  def wilson_bubble_temperature(comps: tuple[Component, ...], x: list[float], p: float) -> float: ...
  ```

  The form `wilson_bubble_temperature_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comps` | `tuple[Component, ...]` | none | the substances | a nonempty tuple; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3] |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
- **Result:** `float`. The estimated bubble temperature in K.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.wilson_bubble_temperature((methane, butane), [0.4, 0.6], 3e6):.6g}")
  ```

  The example prints:

  ```text
  209.366
  ```
- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_dew_pressure`

- **In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

  ```pyi
  def wilson_dew_pressure(comps: tuple[Component, ...], y: list[float], t: float) -> float: ...
  ```

  The form `wilson_dew_pressure_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comps` | `tuple[Component, ...]` | none | the substances | a nonempty tuple; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3] |
  | `y` | `list[float]` | mol or fraction | vapor amounts | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
- **Result:** `float`. The estimated dew pressure in Pa.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, no finite result exists. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.wilson_dew_pressure((methane, butane), [0.4, 0.6], 250):.6g}")
  ```

  The example prints:

  ```text
  68756.9
  ```
- **Method:** Combines pure Wilson pressures with composition weights.

### `wilson_dew_temperature`

- **In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

  ```pyi
  def wilson_dew_temperature(comps: tuple[Component, ...], y: list[float], p: float) -> float: ...
  ```

  The form `wilson_dew_temperature_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comps` | `tuple[Component, ...]` | none | the substances | a nonempty tuple; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3] |
  | `y` | `list[float]` | mol or fraction | vapor amounts | composition with n finite entries >= 0 and a finite sum > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
- **Result:** `float`. The estimated dew temperature in K.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.wilson_dew_temperature((methane, butane), [0.4, 0.6], 3e6):.6g}")
  ```

  The example prints:

  ```text
  381.979
  ```
- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_vapor_fraction`

- **In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

- **Call:**

  ```pyi
  def wilson_vapor_fraction(
      comps: tuple[Component, ...], z: list[float], t: float, p: float, k: list[float]
  ) -> float: ...
  ```

  The form `wilson_vapor_fraction_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comps` | `tuple[Component, ...]` | none | the substances | a nonempty tuple; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3] |
  | `z` | `list[float]` | mol or fraction | feed amounts, or the compressibility factor | feed composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `k` | `list[float]` | none | K values (vapor-to-liquid ratios) | a list that the call fills, K output with at least n entries |
- **Result:** `float`. A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  k = [0.0, 0.0]
  v = eos.wilson_vapor_fraction((methane, butane), [0.4, 0.6], 250, 3e6, k)
  print(f"{v:.6g}")
  ```

  The example prints:

  ```text
  0.274593
  ```
- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### `wilson_flash`

- **In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

- **Call:**

  ```pyi
  def wilson_flash(
      comps: tuple[Component, ...],
      z: list[float],
      t: float,
      p: float,
      k: list[float],
      x: list[float],
      y: list[float],
  ) -> float: ...
  ```

  The form `wilson_flash_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `comps` | `tuple[Component, ...]` | none | the substances | a nonempty tuple; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3] |
  | `z` | `list[float]` | mol or fraction | feed amounts, or the compressibility factor | feed composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `k` | `list[float]` | none | K values (vapor-to-liquid ratios) | a list that the call fills, K output with at least n entries |
  | `x` | `list[float]` | none | amounts of each component | a list that the call fills, liquid and vapor outputs, each with at least n entries |
  | `y` | `list[float]` | none | vapor amounts | a list that the call fills, liquid and vapor outputs, each with at least n entries |
- **Result:** `float`. A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  k, x, y = [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]
  v = eos.wilson_flash((methane, butane), [0.4, 0.6], 250, 3e6, k, x, y)
  print(f"{v:.6g}")
  print([f"{c:.6g}" for c in x])
  ```

  The example prints:

  ```text
  0.274593
  ['0.177168', '0.822832']
  ```
- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### `pt_flash`

- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

- **Call:**

  ```pyi
  def pt_flash(
      mix: Mixture,
      z: list[float],
      t: float,
      p: float,
      work: list[float],
      x: list[float],
      y: list[float],
  ) -> Flash: ...
  ```

  The form `pt_flash_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts, or the compressibility factor | feed composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
  | `x` | `list[float]` | none | amounts of each component | a list that the call fills, liquid and vapor outputs, each with at least n entries |
  | `y` | `list[float]` | none | vapor amounts | a list that the call fills, liquid and vapor outputs, each with at least n entries |
- **Result:** `Flash`. Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction. The class `Flash` has the fields `v` (vapor fraction), `z_liquid` and `z_vapor` (compressibility factors), `phase` (int code), `iterations` (int).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  x, y = [0.0, 0.0], [0.0, 0.0]
  flash = eos.pt_flash(mix, [0.4, 0.6], 250, 3e6, work, x, y)
  print(flash)
  ```

  The example prints:

  ```text
  Flash(v=0.21601594946701871, z_liquid=0.11362123704068768, z_vapor=0.8703438593783941, phase=2, iterations=14)
  ```
- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### `tangent_plane_distance`

- **In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

- **Call:**

  ```pyi
  def tangent_plane_distance(
      mix: Mixture, z: list[float], w: list[float], t: float, p: float, work: list[float]
  ) -> float: ...
  ```

  The form `tangent_plane_distance_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts, or the compressibility factor | feed composition with n finite entries >= 0 and a finite sum > 0 |
  | `w` | `list[float]` | mol or fraction | trial composition | trial composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
- **Result:** `float`. A dimensionless tangent-plane distance. Zero trial fractions contribute zero.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  print(f"{eos.tangent_plane_distance(mix, [0.4, 0.6], [0.5, 0.5], 250, 3e6, work):.6g}")
  ```

  The example prints:

  ```text
  0.014001
  ```
- **Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### `stability_test`

- **In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

- **Call:**

  ```pyi
  def stability_test(
      mix: Mixture, z: list[float], t: float, p: float, work: list[float], out: list[float]
  ) -> float: ...
  ```

  The form `stability_test_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts, or the compressibility factor | feed composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
  | `out` | `list[float]` | none | list that the call fills | a list that the call fills, trial-composition output with at least n entries |
- **Result:** `float`. The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  out = [0.0, 0.0]
  value = eos.stability_test(mix, [0.4, 0.6], 250, 3e6, work, out)
  print(f"{value:.6g}")
  ```

  The example prints:

  ```text
  -0.497084
  ```
- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### `saturation_pressure`

- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:**

  ```pyi
  def saturation_pressure(family: int, comp: Component, t: float) -> float: ...
  ```

  The form `saturation_pressure_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `t` | `float` | K | temperature | finite temperature > 0 and < tc |
- **Result:** `float`. Saturation pressure in Pa.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.saturation_pressure(eos.Family.PR, methane, 150):.6g}")
  ```

  The example prints:

  ```text
  1.04693e+06
  ```
- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### `saturation_z`

- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:**

  ```pyi
  def saturation_z(family: int, comp: Component, t: float) -> tuple[float, float]: ...
  ```

  The form `saturation_z_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `t` | `float` | K | temperature | finite temperature > 0 and < tc |
- **Result:** `tuple[float, float]`. Two dimensionless Z values in liquid, vapor order.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  liquid, vapor = eos.saturation_z(eos.Family.PR, methane, 150)
  print(f"{liquid:.6g} {vapor:.6g}")
  ```

  The example prints:

  ```text
  0.0346526 0.815299
  ```
- **Method:** Solves saturation pressure, then selects the smallest and largest roots.

### `saturation_temperature`

- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:**

  ```pyi
  def saturation_temperature(family: int, comp: Component, p: float) -> float: ...
  ```

  The form `saturation_temperature_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite |
  | `p` | `float` | Pa | pressure | finite pressure > 0 and < pc |
- **Result:** `float`. Saturation temperature in K.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(f"{eos.saturation_temperature(eos.Family.PR, methane, 1e6):.6g}")
  ```

  The example prints:

  ```text
  148.995
  ```
- **Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### `bubble_pressure`

- **In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:**

  ```pyi
  def bubble_pressure(
      mix: Mixture, x: list[float], t: float, work: list[float], y: list[float]
  ) -> float: ...
  ```

  The form `bubble_pressure_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `x` | `list[float]` | mol or fraction | amounts of each component | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
  | `y` | `list[float]` | none | vapor amounts | a list that the call fills, new-phase composition with at least n entries |
- **Result:** `float`. Pressure in Pa and the normalized new-phase composition in y.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  y = [0.0, 0.0]
  print(f"{eos.bubble_pressure(mix, x, 250, work, y):.6g}")
  print([f"{c:.6g}" for c in y])
  ```

  The example prints:

  ```text
  5.24806e+06
  ['0.977768', '0.0222321']
  ```
- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `dew_pressure`

- **In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:**

  ```pyi
  def dew_pressure(
      mix: Mixture, y: list[float], t: float, work: list[float], x: list[float]
  ) -> float: ...
  ```

  The form `dew_pressure_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `y` | `list[float]` | mol or fraction | vapor amounts | composition with n finite entries >= 0 and a finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `work` | `list[float]` | none | scratch list that the call uses | list of floats; 12 items for each component is always enough |
  | `x` | `list[float]` | none | amounts of each component | a list that the call fills, new-phase composition with at least n entries |
- **Result:** `float`. Pressure in Pa and the normalized new-phase composition in x.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  x = [0.4, 0.6]
  work = [0.0] * 24

  x2 = [0.0, 0.0]
  print(f"{eos.dew_pressure(mix, [0.9, 0.1], 250, work, x2):.6g}")
  print([f"{c:.6g}" for c in x2])
  ```

  The example prints:

  ```text
  424890
  ['0.0338167', '0.966183']
  ```
- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `alpha_derivs`

- **In plain words:** Gives the temperature function alpha and its first two derivatives. Use it to check an alpha form.

- **Call:**

  ```pyi
  def alpha_derivs(
      form: int, f1: float, f2: float, f3: float, tc: float, t: float
  ) -> tuple[float, float, float]: ...
  ```

  The form `alpha_derivs_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `form` | `int` | none | alpha form code | 0 Soave, 1 Twu, 2 Mathias-Copeman |
  | `f1` | `float` | none | first parameter of the form | finite; 0 for form 0 |
  | `f2` | `float` | none | second parameter of the form | finite; 0 for form 0 |
  | `f3` | `float` | none | third parameter of the form | finite; 0 for form 0 |
  | `tc` | `float` | K | critical temperature | finite temperature > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
- **Result:** `tuple[float, float, float]`. Alpha, d(alpha)/dT in 1/K and d²(alpha)/dT² in 1/K².
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(eos.alpha_derivs(0, 0.0, 0.0, 0.0, 190.564, 250.0))
  ```

  The example prints:

  ```text
  (0.8730727346561683, -0.0017461454693123368, 1.0476872815874022e-05)
  ```
- **Method:** Selects the form and evaluates it with its derivatives at T/Tc.

### `pure_a_derivs`

- **In plain words:** Gives a pure substance attraction and its two temperature derivatives for a chosen alpha form.

- **Call:**

  ```pyi
  def pure_a_derivs(
      family: int, form: int, f1: float, f2: float, f3: float, comp: Component, t: float
  ) -> tuple[float, float, float]: ...
  ```

  The form `pure_a_derivs_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `form` | `int` | none | alpha form code | 0 Soave, 1 Twu, 2 Mathias-Copeman |
  | `f1` | `float` | none | first parameter of the form | finite; 0 for form 0 |
  | `f2` | `float` | none | second parameter of the form | finite; 0 for form 0 |
  | `f3` | `float` | none | third parameter of the form | finite; 0 for form 0 |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3] |
  | `t` | `float` | K | temperature | finite temperature > 0 |
- **Result:** `tuple[float, float, float]`. a in Pa m⁶/mol², da/dT and d²a/dT².
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(eos.pure_a_derivs(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0))
  ```

  The example prints:

  ```text
  (0.217900481562485, -0.00043580096312497004, 2.6148057787498206e-06)
  ```
- **Method:** Multiplies the critical attraction by alpha and by its derivatives.

### `pressure_alpha`

- **In plain words:** Finds the pressure of a pure fluid at a temperature and a molar volume with a chosen alpha form.

- **Call:**

  ```pyi
  def pressure_alpha(
      family: int, form: int, f1: float, f2: float, f3: float, comp: Component, t: float, v: float
  ) -> float: ...
  ```

  The form `pressure_alpha_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `form` | `int` | none | alpha form code | 0 Soave, 1 Twu, 2 Mathias-Copeman |
  | `f1` | `float` | none | first parameter of the form | finite; 0 for form 0 |
  | `f2` | `float` | none | second parameter of the form | finite; 0 for form 0 |
  | `f3` | `float` | none | third parameter of the form | finite; 0 for form 0 |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3] |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `v` | `float` | m³/mol | molar volume | finite volume larger than the co-volume b |
- **Result:** `float`. Pressure in Pa.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(eos.pressure_alpha(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0, 1e-3))
  ```

  The example prints:

  ```text
  1928902.8287423742
  ```
- **Method:** Evaluates the cubic equation with the attraction of the chosen alpha form.

### `z_alpha`

- **In plain words:** Finds the compressibility factor of a pure fluid with a chosen alpha form.

- **Call:**

  ```pyi
  def z_alpha(
      family: int,
      form: int,
      f1: float,
      f2: float,
      f3: float,
      comp: Component,
      t: float,
      p: float,
      phase: int,
  ) -> float: ...
  ```

  The form `z_alpha_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `form` | `int` | none | alpha form code | 0 Soave, 1 Twu, 2 Mathias-Copeman |
  | `f1` | `float` | none | first parameter of the form | finite; 0 for form 0 |
  | `f2` | `float` | none | second parameter of the form | finite; 0 for form 0 |
  | `f3` | `float` | none | third parameter of the form | finite; 0 for form 0 |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3] |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `phase` | `int` | none | root to choose | any Phase value |
- **Result:** `float`. The dimensionless compressibility factor Z.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(eos.z_alpha(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0, 1e6, eos.Phase.VAPOR))
  ```

  The example prints:

  ```text
  0.9625403702631757
  ```
- **Method:** Solves the cubic for Z and selects the root of the phase.

### `ln_phi_alpha`

- **In plain words:** Finds the log fugacity coefficient of a pure fluid with a chosen alpha form.

- **Call:**

  ```pyi
  def ln_phi_alpha(
      family: int,
      form: int,
      f1: float,
      f2: float,
      f3: float,
      comp: Component,
      t: float,
      p: float,
      phase: int,
  ) -> tuple[float, float]: ...
  ```

  The form `ln_phi_alpha_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int` | none | equation family | any Family value |
  | `form` | `int` | none | alpha form code | 0 Soave, 1 Twu, 2 Mathias-Copeman |
  | `f1` | `float` | none | first parameter of the form | finite; 0 for form 0 |
  | `f2` | `float` | none | second parameter of the form | finite; 0 for form 0 |
  | `f3` | `float` | none | third parameter of the form | finite; 0 for form 0 |
  | `comp` | `Component` | none | the substance | tc > 0 K, pc > 0 Pa, omega in [-1, 3] |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `phase` | `int` | none | root to choose | any Phase value |
- **Result:** `tuple[float, float]`. The log fugacity coefficient and Z, both without a unit.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(eos.ln_phi_alpha(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0, 1e6, eos.Phase.VAPOR))
  ```

  The example prints:

  ```text
  (-0.03750294771875437, 0.9625403702631757)
  ```
- **Method:** Solves the cubic for Z and applies the residual-property formula.

### `mixture_pressure_alpha`

- **In plain words:** Finds the pressure of a mixture with an alpha form for each component.

- **Call:**

  ```pyi
  def mixture_pressure_alpha(
      mix: Mixture, forms: list[float], x: list[float], t: float, v: float
  ) -> float: ...
  ```

  The form `mixture_pressure_alpha_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `forms` | `list[float]` | none | four numbers for each component | form code, f1, f2, f3 |
  | `x` | `list[float]` | none | mole fractions | n finite entries >= 0 with a sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `v` | `float` | m³/mol | molar volume | finite volume larger than the co-volume b |
- **Result:** `float`. Pressure in Pa.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  forms = [0.0, 0.0, 0.0, 0.0] * 2

  print(eos.mixture_pressure_alpha(mix, forms, [0.4, 0.6], 250.0, 1e-3))
  ```

  The example prints:

  ```text
  1243103.0344475657
  ```
- **Method:** Mixes the attraction of each component and evaluates the cubic equation.

### `mixture_z_alpha`

- **In plain words:** Finds the compressibility factor of a mixture with an alpha form for each component.

- **Call:**

  ```pyi
  def mixture_z_alpha(
      mix: Mixture, forms: list[float], x: list[float], t: float, p: float, phase: int
  ) -> float: ...
  ```

  The form `mixture_z_alpha_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `forms` | `list[float]` | none | four numbers for each component | form code, f1, f2, f3 |
  | `x` | `list[float]` | none | mole fractions | n finite entries >= 0 with a sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `phase` | `int` | none | root to choose | any Phase value |
- **Result:** `float`. The dimensionless compressibility factor Z.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  forms = [0.0, 0.0, 0.0, 0.0] * 2

  print(eos.mixture_z_alpha(mix, forms, [0.4, 0.6], 250.0, 1e6, eos.Phase.VAPOR))
  ```

  The example prints:

  ```text
  0.7213526765912698
  ```
- **Method:** Mixes the attraction, solves the cubic and selects the root of the phase.

### `mixture_ln_phi_alpha`

- **In plain words:** Finds the log fugacity coefficient of each component of a mixture with an alpha form for each component.

- **Call:**

  ```pyi
  def mixture_ln_phi_alpha(
      mix: Mixture, forms: list[float], x: list[float], t: float, p: float, phase: int
  ) -> tuple[float, ...]: ...
  ```

  The form `mixture_ln_phi_alpha_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `forms` | `list[float]` | none | four numbers for each component | form code, f1, f2, f3 |
  | `x` | `list[float]` | none | mole fractions | n finite entries >= 0 with a sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `phase` | `int` | none | root to choose | any Phase value |
- **Result:** `tuple[float, ...]`. One log fugacity coefficient for each component, then Z at the end. None has a unit.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  forms = [0.0, 0.0, 0.0, 0.0] * 2

  print(eos.mixture_ln_phi_alpha(mix, forms, [0.4, 0.6], 250.0, 1e6, eos.Phase.VAPOR))
  ```

  The example prints:

  ```text
  (0.09014851142245403, -0.46384262957841227, 0.7213526765912698)
  ```
- **Method:** Mixes the attraction, solves the cubic and applies the mixture fugacity formula.

### `ge_params`

- **In plain words:** Finds the mixture attraction and co-volume from an excess Gibbs energy and a mixing rule.

- **Call:**

  ```pyi
  def ge_params(
      method: int,
      family: int,
      comps: list[Component],
      ka: list[float],
      kb: list[float],
      kc: list[float],
      x: list[float],
      t: float,
      ge: float,
      ln_gamma: list[float],
  ) -> tuple[float, float]: ...
  ```

  The form `ge_params_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | `int` | none | mixing rule code | 0 van der Waals, 1 Huron-Vidal, 2 Wong-Sandler |
  | `family` | `int` | none | equation family | any Family value |
  | `comps` | `list[Component]` | none | the substances | n components |
  | `ka` | `list[float]` | none | constant part of kij | n*n finite entries |
  | `kb` | `list[float]` | none | part of kij that grows with T | n*n finite entries |
  | `kc` | `list[float]` | none | part of kij that falls with T | n*n finite entries |
  | `x` | `list[float]` | none | mole fractions | n finite entries >= 0 with a sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `ge` | `float` | J/mol | molar excess Gibbs energy | finite |
  | `ln_gamma` | `list[float]` | none | log activity coefficients | n finite entries |
- **Result:** `tuple[float, float]`. a in Pa m⁶/mol² and b in m³/mol.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  comps = [methane, butane]
  zeros = [0.0] * 4
  x = [0.4, 0.6]
  t = 250.0
  ge = 8.314462618 * t * 0.3 * x[0] * x[1]
  ln_gamma = [0.3 * x[1] ** 2, 0.3 * x[0] ** 2]

  print(eos.ge_params(1, eos.Family.PR, comps, zeros, zeros, zeros, x, t, ge, ln_gamma))
  ```

  The example prints:

  ```text
  (1.0707084837325425, 5.4184772748876255e-05)
  ```
- **Method:** Applies the chosen mixing rule: van der Waals, Huron-Vidal or Wong-Sandler.

### `ge_ln_phi`

- **In plain words:** Finds the log fugacity coefficient of each component with an excess-Gibbs mixing rule.

- **Call:**

  ```pyi
  def ge_ln_phi(
      method: int,
      family: int,
      comps: list[Component],
      ka: list[float],
      kb: list[float],
      kc: list[float],
      x: list[float],
      t: float,
      p: float,
      phase: int,
      ge: float,
      ln_gamma: list[float],
  ) -> tuple[float, ...]: ...
  ```

  The form `ge_ln_phi_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `method` | `int` | none | mixing rule code | 0 van der Waals, 1 Huron-Vidal, 2 Wong-Sandler |
  | `family` | `int` | none | equation family | any Family value |
  | `comps` | `list[Component]` | none | the substances | n components |
  | `ka` | `list[float]` | none | constant part of kij | n*n finite entries |
  | `kb` | `list[float]` | none | part of kij that grows with T | n*n finite entries |
  | `kc` | `list[float]` | none | part of kij that falls with T | n*n finite entries |
  | `x` | `list[float]` | none | mole fractions | n finite entries >= 0 with a sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `phase` | `int` | none | root to choose | any Phase value |
  | `ge` | `float` | J/mol | molar excess Gibbs energy | finite |
  | `ln_gamma` | `list[float]` | none | log activity coefficients | n finite entries |
- **Result:** `tuple[float, ...]`. One log fugacity coefficient for each component, without a unit.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  comps = [methane, butane]
  zeros = [0.0] * 4
  x = [0.4, 0.6]
  t = 250.0
  ge = 8.314462618 * t * 0.3 * x[0] * x[1]
  ln_gamma = [0.3 * x[1] ** 2, 0.3 * x[0] ** 2]

  print(eos.ge_ln_phi(1, eos.Family.PR, comps, zeros, zeros, zeros, x, t, 1e6, 1, ge, ln_gamma))
  ```

  The example prints:

  ```text
  (0.09823533539507445, -0.47726246009406853)
  ```
- **Method:** Applies the chosen mixing rule and the fugacity formula of the cubic equation.

### `kij_value`

- **In plain words:** Gives the pair interaction value at a temperature from the constants a, b and c.

- **Call:**

  ```pyi
  def kij_value(
      n: int, ka: list[float], kb: list[float], kc: list[float], i: int, j: int, t: float
  ) -> float: ...
  ```

  The form `kij_value_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | none | component count | n >= 1 |
  | `ka` | `list[float]` | none | constant part of kij | n*n finite entries |
  | `kb` | `list[float]` | none | part of kij that grows with T | n*n finite entries |
  | `kc` | `list[float]` | none | part of kij that falls with T | n*n finite entries |
  | `i` | `int` | none | row index | 0 <= i < n |
  | `j` | `int` | none | column index | 0 <= j < n |
  | `t` | `float` | K | temperature | finite temperature > 0 |
- **Result:** `float`. The value a + b T + c / T of the pair; 0 on the diagonal.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)

  print(
      eos.kij_value(
          2, [0.0, 0.03, 0.03, 0.0], [0.0, 1e-4, 1e-4, 0.0], [0.0, 2.0, 2.0, 0.0], 0, 1, 300.0
      )
  )
  ```

  The example prints:

  ```text
  0.06666666666666667
  ```
- **Method:** Reads the three tables at the pair and sums the three terms.

### `pt_flash_stable`

- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature, after a stability test.

- **Call:**

  ```pyi
  def pt_flash_stable(
      mix: Mixture,
      z: list[float],
      t: float,
      p: float,
      work: list[float],
      x: list[float],
      y: list[float],
  ) -> Flash: ...
  ```

  The form `pt_flash_stable_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | none | feed amounts | n finite entries >= 0, finite sum > 0 |
  | `t` | `float` | K | temperature | finite temperature > 0 |
  | `p` | `float` | Pa | pressure | finite pressure > 0 |
  | `work` | `list[float]` | none | scratch list | n*n + 12*n + 1 floats |
  | `x` | `list[float]` | none | mole fractions | n finite entries >= 0 with a sum > 0 |
  | `y` | `list[float]` | none | vapor amounts | list that the call fills, n + 1 entries |
- **Result:** `Flash`. The class `Flash` has the fields `v`, `z_liquid`, `z_vapor`, `phase` and `iterations`; the call writes x and y. A single phase gives a NaN vapor fraction.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): no finite result exists for these inputs. Change the state or the substance values.
  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in its step limit. Change the state, for example move away from the critical point.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  forms = [0.0, 0.0, 0.0, 0.0] * 2
  x, y = [0.0] * 3, [0.0] * 3

  print(eos.pt_flash_stable(mix, [0.4, 0.6], 250.0, 3e6, [0.0] * 40, x, y))
  ```

  The example prints:

  ```text
  Flash(v=0.21601594946700906, z_liquid=0.1136212370406872, z_vapor=0.8703438593783941, phase=2, iterations=7)
  ```
- **Method:** Tests stability with Wilson trials, then minimizes the Gibbs energy of the split.

### `ph_flash`

- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

- **Call:**

  ```pyi
  def ph_flash(
      mix: Mixture,
      z: list[float],
      coefficients: list[float],
      reference: list[float],
      p: float,
      target: float,
      t_min: float,
      t_max: float,
  ) -> EnergyFlash: ...
  ```

  The form `ph_flash_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts | finite entries >= 0 and a finite sum > 0; the critical point needs positive amounts |
  | `coefficients` | `list[float]` | J/(mol K^(k+1)) | ideal-gas heat capacity Cp(T) = sum c[k] T^k, one row per component | finite; a positive multiple of n entries |
  | `reference` | `list[float]` | K, Pa, J/mol, J/(mol K) | t_ref, p_ref, h_ref and s_ref of each component | 4 n entries; t_ref and p_ref greater than 0 |
  | `p` | `float` | Pa | pressure | finite and greater than 0 |
  | `target` | `float` | J/mol or J/(mol K) | molar enthalpy to reach | finite; between the values at t_min and t_max |
  | `t_min` | `float` | K | lower end of the temperature search | finite and greater than 0 |
  | `t_max` | `float` | K | upper end of the temperature search | finite and greater than t_min |
- **Result:** `EnergyFlash` with `t` (K), `flash` (a `Flash`), `x` and `y` (liquid and vapor mole fractions as tuples).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule or a buffer length does not match. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): the target is not between the values at `t_min` and `t_max`. Widen the interval.
  - `NoConvergenceError` (also an `ArithmeticError`): the search did not converge. Change the state.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  coefficients = [30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001]
  reference = [300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0]
  r = eos.ph_flash(mix, [0.4, 0.6], coefficients, reference, 2e6, -4000.0, 250.0, 400.0)
  print(f"{r.t:.6f} {r.flash.v:.6f}")
  ```

  The example prints:

  ```text
  343.622392 0.745586
  ```
- **Method:** Brackets the temperature in the interval and solves the total residual-plus-ideal enthalpy with a flash at each trial temperature.

### `ps_flash`

- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

- **Call:**

  ```pyi
  def ps_flash(
      mix: Mixture,
      z: list[float],
      coefficients: list[float],
      reference: list[float],
      p: float,
      target: float,
      t_min: float,
      t_max: float,
  ) -> EnergyFlash: ...
  ```

  The form `ps_flash_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts | finite entries >= 0 and a finite sum > 0; the critical point needs positive amounts |
  | `coefficients` | `list[float]` | J/(mol K^(k+1)) | ideal-gas heat capacity Cp(T) = sum c[k] T^k, one row per component | finite; a positive multiple of n entries |
  | `reference` | `list[float]` | K, Pa, J/mol, J/(mol K) | t_ref, p_ref, h_ref and s_ref of each component | 4 n entries; t_ref and p_ref greater than 0 |
  | `p` | `float` | Pa | pressure | finite and greater than 0 |
  | `target` | `float` | J/mol or J/(mol K) | molar entropy to reach | finite; between the values at t_min and t_max |
  | `t_min` | `float` | K | lower end of the temperature search | finite and greater than 0 |
  | `t_max` | `float` | K | upper end of the temperature search | finite and greater than t_min |
- **Result:** `EnergyFlash` with `t` (K), `flash` (a `Flash`), `x` and `y` (liquid and vapor mole fractions as tuples).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule or a buffer length does not match. Correct the input that breaks a limit in the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): the target is not between the values at `t_min` and `t_max`. Widen the interval.
  - `NoConvergenceError` (also an `ArithmeticError`): the search did not converge. Change the state.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  coefficients = [30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001]
  reference = [300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0]
  r = eos.ps_flash(mix, [0.4, 0.6], coefficients, reference, 2e6, -20.0, 250.0, 400.0)
  print(f"{r.t:.6f} {r.flash.v:.6f}")
  ```

  The example prints:

  ```text
  351.450339 0.910456
  ```
- **Method:** The method of `ph_flash`, with the molar entropy as the target.

### `critical_point`

- **In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

- **Call:**

  ```pyi
  def critical_point(mix: Mixture, z: list[float]) -> CriticalPoint: ...
  ```

  The form `critical_point_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts | finite entries >= 0 and a finite sum > 0; the critical point needs positive amounts |
- **Result:** `CriticalPoint` with `t` (K), `p` (Pa) and `v` (m^3/mol).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule or a buffer length does not match. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the iteration failed, or a branch did not reach the critical point in the given number of points. Change the state or the number of points.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  c = eos.critical_point(mix, [0.4, 0.6])
  print(f"{c.t:.4f} {c.p:.6g} {c.v:.6g}")
  ```

  The example prints:

  ```text
  389.6036 8.16354e+06 0.000184753
  ```
- **Method:** Solves, with a damped Newton method, that the smallest eigenvalue of the composition Hessian and the cubic condition are both zero.

### `critical_point_from`

- **In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

- **Call:**

  ```pyi
  def critical_point_from(
      mix: Mixture, z: list[float], t_guess: float, v_guess: float
  ) -> CriticalPoint: ...
  ```

  The form `critical_point_from_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts | finite entries >= 0 and a finite sum > 0; the critical point needs positive amounts |
  | `t_guess` | `float` | K | start temperature | finite and greater than 0 |
  | `v_guess` | `float` | m^3/mol | start volume | finite and greater than 0 |
- **Result:** `CriticalPoint` with `t` (K), `p` (Pa) and `v` (m^3/mol).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule or a buffer length does not match. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the iteration failed, or a branch did not reach the critical point in the given number of points. Change the state or the number of points.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  c = eos.critical_point_from(mix, [0.4, 0.6], 400.0, 2.5e-4)
  print(f"{c.t:.3f} {c.p:.6g}")
  ```

  The example prints:

  ```text
  389.604 8.16354e+06
  ```
- **Method:** The method of `critical_point`, with the start values of the caller.

### `phase_envelope`

- **In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

- **Call:**

  ```pyi
  def phase_envelope(mix: Mixture, z: list[float], t: float, points: int) -> PhaseEnvelope: ...
  ```

  The form `phase_envelope_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts | finite entries >= 0 and a finite sum > 0; the critical point needs positive amounts |
  | `t` | `float` | K | start temperature of the curve | finite and greater than 0 |
  | `points` | `int` | count | number of points to trace | at least 1; n times points at most 8192 |
- **Result:** `PhaseEnvelope` with `points` (a tuple of `EnvelopePoint` with `t`, `p`, `z_liquid`, `z_vapor`), `incipient` (n fractions per point, flat), `max_temperature_index` and `max_pressure_index`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the start cannot converge, or the continuation fails. Change the start temperature.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  e = eos.phase_envelope(mix, [0.4, 0.6], 180.0, 8)
  print(len(e.points), f"{e.points[0].t:g} {e.points[0].p:.6g}")
  ```

  The example prints:

  ```text
  8 180 1.41755e+06
  ```
- **Method:** Newton continuation of equal-fugacity states with a step of 1/32 in the fastest-changing log coordinate.

### `phase_envelope_with_options`

- **In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

- **Call:**

  ```pyi
  def phase_envelope_with_options(
      mix: Mixture, z: list[float], t: float, branch: int, step: float, points: int
  ) -> PhaseEnvelope: ...
  ```

  The form `phase_envelope_with_options_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts | finite entries >= 0 and a finite sum > 0; the critical point needs positive amounts |
  | `t` | `float` | K | start temperature of the curve | finite and greater than 0 |
  | `branch` | `int` | code | 0 for the bubble branch, 1 for the dew branch | 0 or 1 |
  | `step` | `float` | none | largest step in the log coordinates; negative starts with falling temperature | finite, not zero, absolute value at most 1 |
  | `points` | `int` | count | number of points to trace | at least 1; n times points at most 8192 |
- **Result:** `PhaseEnvelope` with `points` (a tuple of `EnvelopePoint` with `t`, `p`, `z_liquid`, `z_vapor`), `incipient` (n fractions per point, flat), `max_temperature_index` and `max_pressure_index`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the start cannot converge, or the continuation fails. Change the start temperature.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  e = eos.phase_envelope_with_options(mix, [0.4, 0.6], 180.0, 1, 1 / 32, 8)
  print(len(e.points), f"{e.points[0].t:g} {e.points[0].p:.6g}")
  ```

  The example prints:

  ```text
  8 180 607.898
  ```
- **Method:** Newton continuation as in `phase_envelope`.

### `full_phase_envelope`

- **In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

- **Call:**

  ```pyi
  def full_phase_envelope(
      mix: Mixture, z: list[float], t: float, step: float, npoints: int
  ) -> FullPhaseEnvelope: ...
  ```

  The form `full_phase_envelope_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mix` | `Mixture` | none | the mixture | a Mixture |
  | `z` | `list[float]` | mol or fraction | feed amounts | finite entries >= 0 and a finite sum > 0; the critical point needs positive amounts |
  | `t` | `float` | K | start temperature of the curve | finite and greater than 0 |
  | `step` | `float` | none | largest step in the log coordinates | finite, greater than 0, at most 1 |
  | `npoints` | `int` | count | largest number of points of each branch | at least 1; 2 npoints + 1 at most 1024 |
- **Result:** `FullPhaseEnvelope` with `points` (bubble branch, critical point, dew branch), `incipient`, `critical_index`, `critical` (a `CriticalPoint`), `max_temperature` and `max_pressure` (`EnvelopePoint`).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`): an input breaks a stated rule or a buffer length does not match. Correct the input that breaks a limit in the Inputs table.
  - `NoConvergenceError` (also an `ArithmeticError`): the iteration failed, or a branch did not reach the critical point in the given number of points. Change the state or the number of points.
- **Example:**

  ```python
  import pyrmathcubiceos as eos

  methane = eos.Component(190.564, 4.5992e6, 0.01142)
  butane = eos.Component(425.125, 3.796e6, 0.201)
  mix = eos.Mixture(eos.Family.PR, (methane, butane))
  e = eos.full_phase_envelope(mix, [0.4, 0.6], 250.0, 1 / 32, 400)
  print(len(e.points), f"{e.critical.t:.6g} {e.critical.p:.6g}")
  ```

  The example prints:

  ```text
  287 389.604 8.16354e+06
  ```
- **Method:** Continuation of both branches up to the critical point, which `critical_point` solves; the maxima are refined between the samples.

## Errors

A failed call raises a subclass of `CubicEosError`.
Each class is also a built-in exception class:

| Exception | Kind | Also a subclass of | Meaning |
|---|---|---|---|
| `InvalidInputError` | 1 | `ValueError` | An argument is not valid. |
| `NoValueError` | 2 | `ArithmeticError` | No finite result exists. |
| `NoConvergenceError` | 3 | `ArithmeticError` | A solver did not finish in its step limit. |
| `NullPointerError` | 4 | `ValueError` | The library got a missing value. |
| `PanicError` | 5 | `RuntimeError` | The library stopped on an internal fault. |
| `UnknownError` | 6 | `RuntimeError` | The library gave a code that this package does not know. |

An error has these attributes:

- `status`: the status number of the call.
- `kind` and `kind_name`: the kind number and its name.
- `name`: the name of the argument that caused the error.
- `reason`: a sentence that tells the cause.
- `position`: the position of the argument, or `None`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: more detail when the library gives it. Else `None`.

```python
import pyrmathcubiceos as eos

methane = eos.Component(190.564, 4.5992e6, 0.01142)

try:
    eos.pure_a(eos.Family.PR, methane, -1)
except eos.CubicEosError as error:
    print(error.status, error.kind, error.kind_name)
    print(error.name, error.position)
    print(error.reason)
    print(error.expected, error.found, error.index)
    print(error.expected_value, error.found_value)
    print(isinstance(error, ValueError))
```

The program prints:

```text
769 1 invalid_input
t 2
must be finite and greater than 0
None None None
None None
True
```

If the C library is missing, the import raises `LibraryNotFoundError`.
Python raises `TypeError` or `ValueError` as usual for a wrong argument type or a list that is too short.

## Number types

Use the same function name for Python floats, integers, fractions and NumPy `float32` values.
All Python floats use the existing 64-bit calculation and give the same result bits as before.
When every real input is a NumPy `float32`, the call uses the native 32-bit calculation.
The package does not import NumPy. Existing explicit `_f32` names remain available.

A scalar call with integers or `fractions.Fraction` values uses the ratio form where available.
An exact result is a `Fraction`; a rounded result is a Python float or the existing result record.
When a Python float is mixed with an integer or fraction, the call uses 64-bit floating point.
Each integer must be exactly representable in that format; `2**53 + 1` raises an error.
An exact scalar calculation can keep that integer if its inputs and result fit the signed
64-bit numerator and denominator of the binding. A zero denominator is refused.
Booleans are refused as real inputs. Out-of-range 32-bit inputs raise a numeric error.

```python
from fractions import Fraction
import pyrmathcubiceos as eos

print(eos.alpha(eos.Family.PR, 0.0, 1.0))
print(eos.alpha(eos.Family.PR, 0, 1))
print(eos.ln_phi_shift(Fraction(0), 300, 100000))
```

```text
1.0
1.0
0
```

With NumPy already imported, `eos.alpha(eos.Family.PR, numpy.float32(0), numpy.float32(1))`
returns `1.0` through the 32-bit calculation.

Arrays and structures retain the storage types of the present binding. Their 32-bit calls
remain available; their ratio and integer forms need ratio storage that this binding does not
provide. The [form coverage table](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/python-number-form-coverage.md)
names each unavailable form and its reason, including helpers with no Python entry point.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/validation-report.json) compares 23 functions of the core with reference values.
It does this in each float type, with 3,153 test rows for each type.
These rows include 291 error rows.
A second reference route covers 2,815 64-bit rows and 2,686 32-bit rows.
The main reference values use 60-digit arithmetic, and an 80-digit route checks them.
The report measures each error in units of eps × |reference value|. Here eps is the smallest step of the float type.
The largest error is for `pressure`: 152,700 units in 64-bit and 61,890 units in 32-bit.
The bounds for `pressure` are 1,049,000 and 262,100 units.
The results are measurements on test data, not a guarantee for all inputs.
The test data exclude near-double roots and Gibbs energy ties.

## Measured inputs

The calls above use plain numbers. They do not change: a plain call gives the same type and the same result bits as before, and the package imports no uncertainty package. See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Some inputs are measured. A measured input is an object with a number `nominal` and a number `std_dev` (the standard deviation). You give it in the same place as the plain number, under the same function name and in the same argument order. The result is built with the operators of your object, so it carries the effect of each measured input.

These functions take measured inputs, in the `_f32` form too: `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`, `wilson_k`, `wilson_ln_k`, `wilson_pressure`, `ln_phi_shift`, `z_roots`, `z_phase`, `alpha_derivs`, `pure_a_derivs`, `pressure_alpha`, `z_alpha`, `ln_phi_alpha`, `saturation_pressure`, `saturation_z` and `saturation_temperature`.

This program calls `pure_a` twice. The plain call gets 250. The measured call gets one value and one standard deviation for the temperature. The `Reading` class is a small stand-in for your own measurement type.

```python
"""Call `pure_a` with a plain temperature and with a measured one, and compare the results."""

import pyrmathcubiceos as eos


class Reading:
    """A measured number: a value and its slope to each measured input."""

    def __init__(
        self, value: float, slopes: dict[str, float], std_dev: float | None = None
    ) -> None:
        """Store the value and the slopes; give `nominal` and `std_dev` to a measured input."""
        self.value, self.slopes = value, slopes
        if std_dev is not None:
            self.nominal, self.std_dev = value, std_dev

    def _mix(self, other: object, sign: float) -> "Reading":
        """Add or subtract a reading or a plain number."""
        other = other if isinstance(other, Reading) else Reading(float(other), {})
        keys = {*self.slopes, *other.slopes}
        slopes = {k: self.slopes.get(k, 0.0) + sign * other.slopes.get(k, 0.0) for k in keys}
        return Reading(self.value + sign * other.value, slopes)

    def __add__(self, other: object) -> "Reading":
        """Add a reading or a plain number."""
        return self._mix(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Reading":
        """Subtract a reading or a plain number."""
        return self._mix(other, -1.0)

    def __rmul__(self, g: float) -> "Reading":
        """Scale the value and the slopes."""
        return Reading(g * self.value, {k: g * v for k, v in self.slopes.items()})


methane = eos.Component(190.564, 4.5992e6, 0.01142)
plain = eos.pure_a(eos.Family.PR, methane, 250)
t = Reading(250.0, {"t": 1.0}, std_dev=0.5)  # 250 K, standard deviation 0.5 K
measured = eos.pure_a(eos.Family.PR, methane, t)

print(f"plain    {plain:.6g}")
print(f"measured {measured.value:.6g}")
print(f"same bits {measured.value == plain}")
print(f"std_dev {abs(measured.slopes['t']) * t.std_dev:.6g}")
```

The program prints:

```text
plain    0.221928
measured 0.221928
same bits True
std_dev 0.000211454
```

The nominal result of the measured call has the same bits as the plain result. If one measured input is used in two calls, the results share its error, and the difference of the two results has the standard deviation of the combined slope, not that of two independent values. If you give the covariance of two inputs with `a.covariance(b)`, the call uses it; without it the inputs are independent. A point where the plain call fails raises the same error class, with the name of the input or output. A result near a corner or an input limit comes with a `NearLimitWarning`. An output that has no value is `None`, and `unavailable` names the reason.

## Release notes

The newest release is first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.d/_frame.md).

- **Unreleased:** Each function has its own section on this page, with inputs, units, results, errors, an example and the method. Read the [function reference](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/functions.md) for the plain words of all functions.
- **0.1.1 (2026-12-13):** First release on PyPI, as `pyrmathcubiceos`. It has 64-bit and 32-bit calculations. A failed call raises an error with the details of the cause.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cubic-eos/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
