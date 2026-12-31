# ricemath-cubic-eos, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
For example, an engineer can estimate how much liquid forms when a gas mixture cools in a tank.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

This page is for the C library of `ricemath-cubic-eos`. The library has stateless functions, with no allocation and no global state. Each function returns an error code and writes its result to a pointer that you give. Every number is the number that the Rust functions give, with the same bits. The header also works in C++.

## Install

The C library is in this repository only. It is in no package registry. Build it from a checkout, from the repository root. You need Rust 1.85 or later and a C compiler. The library runs on every platform that Rust and your C compiler support. The commands below are for Linux.

```sh
cargo build --release -p ricemath-cubic-eos-capi
```

This makes the static library `target/release/libricemath_cubic_eos_capi.a` and the shared library `target/release/libricemath_cubic_eos_capi.so`. Include the header with `#include "ricemath_cubiceos.h"`. It is the file [capi/include/ricemath_cubiceos.h](https://github.com/ricemath/ricemath-cubic-eos/blob/main/capi/include/ricemath_cubiceos.h). The header has `extern "C"` guards, so a C++ program can include it too.

Compile and link your `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm
./a.out
```

Or use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cubic_eos_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

The shared library names itself by its file name, not by the build folder, so a program finds it through the library path or an rpath set at link time. Copy the library to a standard folder, or set `-Wl,-rpath` to its folder, and the program starts after the build folder is gone.

For firmware, see the notes at the end of this page.

## Quick start

All values are in SI units: K, Pa, m³/mol and J/mol. The component values below are example inputs. The library holds no table of substance properties.

### Get a result

```c
#include "ricemath_cubiceos.h"
#include <stdio.h>

int main(void)
{
    const rm_cubiceos_component methane = {190.564, 4.5992e6, 0.01142};
    double a = 0.0;
    int32_t code = rm_cubiceos_pure_a(RM_CUBICEOS_FAMILY_PR, &methane, 250, &a, NULL);
    if (code != 0) { return 1; }
    printf("%.15g\n", a);
    return 0;
}
```

```text
0.221928064710088
```

### Show an error

A failed call returns a nonzero code. Give a `rm_cubiceos_error_detail` to read the name of the input and the reason.

```c
#include "ricemath_cubiceos.h"
#include <stdio.h>

int main(void)
{
    const rm_cubiceos_component methane = {190.564, 4.5992e6, 0.01142};
    rm_cubiceos_error_detail detail;
    double a = 0.0;
    int32_t code = rm_cubiceos_pure_a(RM_CUBICEOS_FAMILY_PR, &methane, -1, &a, &detail);
    if (code != 0) {
        printf("%d %s %s | %s\n", (int)code, rm_cubiceos_error_kind_name(code), detail.field, detail.reason);
    }
    return 0;
}
```

```text
769 invalid_input t | must be finite and greater than 0
```

### A larger program

[capi/examples/example.c](https://github.com/ricemath/ricemath-cubic-eos/blob/main/capi/examples/example.c) calls f64 and f32 functions and prints these lines.

<!-- expected output of capi/examples/example.c -->
```text
pure_a 0.221928064710088
wilson_k 5.5803778528541
mixture_params 1.08182423974054 5.41847727488763e-05 -0.00195562777348593
pt_flash 2 0.216015949467019 14 0.241156093641489 0.976490251838746
pt_flash_f32 0.216029
pure_a(t=-1) 769 1 invalid_input 2 t
```

## Functions

Each name has the prefix `rm_cubiceos_` and an `_f32` form with `float` values. The shared setup of the examples is this code. Each example runs inside `main`, after it.

<!-- shared setup of the examples -->
```c
const rm_cubiceos_component c[2] = {{190.564, 4.5992e6, 0.01142}, {425.125, 3.796e6, 0.201}};
const rm_cubiceos_mixture m = {c, 2, NULL, 0, RM_CUBICEOS_FAMILY_PR};
const double z[2] = {0.4, 0.6};
const double kv[2] = {5.0, 0.1};
double zs = 0.0;
{
    double work[6];
    rm_cubiceos_mix_params mp;
    rm_cubiceos_reduced_values rv;
    if (rm_cubiceos_mixture_params(&m, z, 2, 250, work, 6, &mp, NULL) != 0) { return 1; }
    if (rm_cubiceos_reduced(&mp, 250, 3e6, &rv, NULL) != 0) { return 1; }
    if (rm_cubiceos_z_phase(RM_CUBICEOS_FAMILY_PR, rv.a, rv.b, RM_CUBICEOS_PHASE_STABLE, &zs, NULL) != 0) { return 1; }
}
```

| Function | In plain words |
| --- | --- |
| [`rm_cubiceos_omega_a`](#omega_a) | Gives the fixed scale for attraction in your chosen model. |
| [`rm_cubiceos_omega_b`](#omega_b) | Gives the fixed scale for co-volume in your chosen model. |
| [`rm_cubiceos_m_factor`](#m_factor) | Tells you how strongly the model changes attraction with temperature for this substance. |
| [`rm_cubiceos_alpha`](#alpha) | Tells you how much to change attraction at a chosen temperature. |
| [`rm_cubiceos_alpha_derivs`](#alpha_derivs) | Gives the attraction multiplier of an alpha form and its first two temperature derivatives. Use it to check an alpha form alone. |
| [`rm_cubiceos_pure_a_derivs`](#pure_a_derivs) | Gives the attraction term of one component with an alpha form, with its first two temperature derivatives. |
| [`rm_cubiceos_pressure_alpha`](#pressure_alpha) | Gives the pressure of one component at a temperature and molar volume with an alpha form. |
| [`rm_cubiceos_z_alpha`](#z_alpha) | Gives the compressibility factor of one component with an alpha form. |
| [`rm_cubiceos_ln_phi_alpha`](#ln_phi_alpha) | Gives the log fugacity coefficient and the compressibility factor of one component with an alpha form. |
| [`rm_cubiceos_mixture_pressure_alpha`](#mixture_pressure_alpha) | Gives the pressure of a mixture when each component has its own alpha form. |
| [`rm_cubiceos_mixture_z_alpha`](#mixture_z_alpha) | Gives the compressibility factor of a mixture when each component has its own alpha form. |
| [`rm_cubiceos_mixture_ln_phi_alpha`](#mixture_ln_phi_alpha) | Gives the log fugacity coefficients of a mixture when each component has its own alpha form. |
| [`rm_cubiceos_ge_params`](#ge_params) | Gives the mixture parameters a and b from an excess-Gibbs mixing rule. Method 0 needs no excess energy. |
| [`rm_cubiceos_ge_ln_phi`](#ge_ln_phi) | Gives the log fugacity coefficients of a mixture with an excess-Gibbs mixing rule. |
| [`rm_cubiceos_kij_value`](#kij_value) | Gives the binary interaction parameter of one pair at a temperature, from kij = A + B t + C / t. |
| [`rm_cubiceos_pure_a`](#pure_a) | Finds how strongly one substance attracts itself at a temperature. |
| [`rm_cubiceos_pure_da_dt`](#pure_da_dt) | Finds how fast attraction changes as you heat one substance. |
| [`rm_cubiceos_pure_b`](#pure_b) | Finds the model space taken by particles of one substance. |
| [`rm_cubiceos_mixture_params`](#mixture_params) | Combines the substances into one set of model values at your chosen temperature. |
| [`rm_cubiceos_mixture_d2a_dt2`](#mixture_d2a_dt2) | Finds how the temperature rate of attraction itself changes. |
| [`rm_cubiceos_reduced`](#reduced) | Converts mixture values into the scale used by the root solvers. |
| [`rm_cubiceos_z_roots`](#z_roots) | Finds the possible volume states in the chosen model. |
| [`rm_cubiceos_z_phase`](#z_phase) | Finds the volume state for liquid, vapor or the lowest-energy root. |
| [`rm_cubiceos_pressure`](#pressure) | Finds the pressure of a mixture when you know its temperature and the space per mole. |
| [`rm_cubiceos_translated_volume`](#translated_volume) | Adjusts the model volume with shifts that you supply. |
| [`rm_cubiceos_ln_phi_shift`](#ln_phi_shift) | Finds the change to a component fugacity coefficient caused by a volume shift. |
| [`rm_cubiceos_ln_phi`](#ln_phi) | Finds how each substance departs from ideal-gas behavior in one phase. |
| [`rm_cubiceos_residual_enthalpy`](#residual_enthalpy) | Finds the energy correction to an ideal-gas heat calculation. |
| [`rm_cubiceos_residual_entropy`](#residual_entropy) | Finds the entropy correction to an ideal-gas calculation. |
| [`rm_cubiceos_residual_gibbs`](#residual_gibbs) | Finds the energy correction used to compare phase states. |
| [`rm_cubiceos_rachford_rice`](#rachford_rice) | Finds the share of a feed that becomes vapor for K values you already know. |
| [`rm_cubiceos_phase_compositions`](#phase_compositions) | Finds what is in the liquid and vapor when their relative amounts are known. |
| [`rm_cubiceos_wilson_k`](#wilson_k) | Estimates how much a substance favors vapor over liquid. |
| [`rm_cubiceos_wilson_ln_k`](#wilson_ln_k) | Estimates the vapor-to-liquid ratio on a logarithmic scale. |
| [`rm_cubiceos_wilson_pressure`](#wilson_pressure) | Estimates the pressure where a pure substance can change between liquid and vapor. |
| [`rm_cubiceos_wilson_bubble_pressure`](#wilson_bubble_pressure) | Estimates the pressure where the first vapor forms from a liquid. |
| [`rm_cubiceos_wilson_bubble_temperature`](#wilson_bubble_temperature) | Estimates the temperature where the first vapor forms from a liquid. |
| [`rm_cubiceos_wilson_dew_pressure`](#wilson_dew_pressure) | Estimates the pressure where the first liquid forms from a vapor. |
| [`rm_cubiceos_wilson_dew_temperature`](#wilson_dew_temperature) | Estimates the temperature where the first liquid forms from a vapor. |
| [`rm_cubiceos_wilson_vapor_fraction`](#wilson_vapor_fraction) | Estimates the vapor share from temperature, pressure and substance data. |
| [`rm_cubiceos_wilson_flash`](#wilson_flash) | Estimates the vapor share and the contents of both phases. |
| [`rm_cubiceos_pt_flash`](#pt_flash) | Finds how a feed divides into liquid and vapor at a set pressure and temperature. |
| [`rm_cubiceos_ph_flash`](#ph_flash) | Finds the temperature and split of a feed at a set pressure and enthalpy. |
| [`rm_cubiceos_ps_flash`](#ps_flash) | Finds the temperature and split of a feed at a set pressure and entropy. |
| [`rm_cubiceos_critical_point`](#critical_point) | Finds the critical temperature, pressure and volume of a mixture. |
| [`rm_cubiceos_critical_point_from`](#critical_point_from) | Finds the critical point of a mixture from a start guess. |
| [`rm_cubiceos_phase_envelope`](#phase_envelope) | Follows the bubble curve of a feed from a start temperature. |
| [`rm_cubiceos_phase_envelope_with_options`](#phase_envelope_with_options) | Follows the bubble or dew curve with a chosen branch and step. |
| [`rm_cubiceos_full_phase_envelope`](#full_phase_envelope) | Follows both branches to the critical point and back. |
| [`rm_cubiceos_phase_envelope_size`](#phase_envelope_size) | Gives the buffer lengths that an envelope call needs. |
| [`rm_cubiceos_tangent_plane_distance`](#tangent_plane_distance) | Tests whether a proposed composition has an energy advantage over the feed. |
| [`rm_cubiceos_stability_test`](#stability_test) | Checks two trial splits for evidence that the feed can separate. |
| [`rm_cubiceos_saturation_pressure`](#saturation_pressure) | Finds the pressure where a pure substance has liquid and vapor together. |
| [`rm_cubiceos_saturation_z`](#saturation_z) | Finds the liquid and vapor volume factors where a pure substance boils. |
| [`rm_cubiceos_saturation_temperature`](#saturation_temperature) | Finds the boiling temperature of a pure substance at a pressure. |
| [`rm_cubiceos_bubble_pressure`](#bubble_pressure) | Finds the pressure where the first vapor forms from a liquid mixture. |
| [`rm_cubiceos_dew_pressure`](#dew_pressure) | Finds the pressure where the first liquid forms from a vapor mixture. |
| [`rm_cubiceos_mixture_check`](#mixture_check) | Checks a mixture without calculating anything. |
| [`rm_cubiceos_error_kind`](#error_kind) | Gets the error kind from a return code. |
| [`rm_cubiceos_error_kind_name`](#error_kind_name) | Gets the name of the error kind of a return code. |
| [`rm_cubiceos_version`](#version) | Gets the version of the library. |

Not in this language: deltas, new, family, components, count, kij, log_term, ln_z_minus_b, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel.

### `omega_a`

- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:**

```c
int32_t rm_cubiceos_omega_a(int32_t family, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_omega_a_f32(int32_t family, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The dimensionless attraction constant.

- **Errors:**

- Cause: It has no error return.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_omega_a(RM_CUBICEOS_FAMILY_PR, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.457235528921382
```

- **Method:** Selects the family constant and rounds it to the chosen precision.

### `omega_b`

- **In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

- **Call:**

```c
int32_t rm_cubiceos_omega_b(int32_t family, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_omega_b_f32(int32_t family, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The dimensionless co-volume constant.

- **Errors:**

- Cause: It has no error return.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_omega_b(RM_CUBICEOS_FAMILY_PR, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.0777960739038885
```

- **Method:** Selects the family constant and rounds it to the chosen precision.

### `m_factor`

- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:**

```c
int32_t rm_cubiceos_m_factor(int32_t family, double omega, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_m_factor_f32(int32_t family, float omega, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `omega` | `double` | no unit | Acentric factor. | In [-1, 3]. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

- **Result:** Return value `int32_t`: 0 on success, or an error code. The dimensionless factor m.

- **Errors:**

- Cause: Omega is nonfinite or outside [-1, 3].
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_m_factor(RM_CUBICEOS_FAMILY_PR, 0.01142, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.392217407205312
```

- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### `alpha`

- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:**

```c
int32_t rm_cubiceos_alpha(int32_t family, double omega, double tr, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_alpha_f32(int32_t family, float omega, float tr, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `omega` | `double` | no unit | Acentric factor. | In [-1, 3]. |
| `tr` | `double` | no unit | Reduced temperature, T divided by tc. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The dimensionless attraction multiplier.

- **Errors:**

- Cause: Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_alpha(RM_CUBICEOS_FAMILY_PR, 0.01142, 1.3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.893064233454822
```

- **Method:** Squares the temperature root factor.

### `pure_a`

- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:**

```c
int32_t rm_cubiceos_pure_a(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_a_f32(int32_t family, const rm_cubiceos_component_f32 *comp, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Attraction a in Pa m⁶/mol².

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_pure_a(RM_CUBICEOS_FAMILY_PR, &c[0], 250, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.221928064710088
```

- **Method:** Scales the critical attraction parameter by alpha.

### `pure_da_dt`

- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:**

```c
int32_t rm_cubiceos_pure_da_dt(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_da_dt_f32(int32_t family, const rm_cubiceos_component_f32 *comp, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The derivative da/dT in Pa m⁶/(mol² K).

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_pure_da_dt(RM_CUBICEOS_FAMILY_PR, &c[0], 250, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 -0.000422908510718126
```

- **Method:** Differentiates the attraction rule analytically.

### `pure_b`

- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:**

```c
int32_t rm_cubiceos_pure_b(int32_t family, const rm_cubiceos_component *comp, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_b_f32(int32_t family, const rm_cubiceos_component_f32 *comp, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Co-volume b in m³/mol.

- **Errors:**

- Cause: A component field breaks a stated rule or the result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_pure_b(RM_CUBICEOS_FAMILY_PR, &c[0], &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 2.68009648931798e-05
```

- **Method:** Scales the critical molar volume by the family constant.

### `mixture_params`

- **In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

- **Call:**

```c
int32_t rm_cubiceos_mixture_params(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double *work, size_t work_len, rm_cubiceos_mix_params *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_mixture_params_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float *work, size_t work_len, rm_cubiceos_mix_params_f32 *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `work` | `double *` | no unit | Temporary array for the call. | Not null. At least `RM_CUBICEOS_MIX_WORK` (3) entries for each component. |
| `work_len` | `size_t` | count | Number of entries of `work`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `rm_cubiceos_mix_params *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

- **Result:** Return value `int32_t`: 0 on success, or an error code. MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double work[6];
rm_cubiceos_mix_params mp = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_mixture_params(&m, z, 2, 250, work, 6, &mp, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, mp.a, mp.b, mp.da_dt);
```

```text
0 1.08182423974054 5.41847727488763e-05 -0.00195562777348593
```

- **Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### `mixture_d2a_dt2`

- **In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

- **Call:**

```c
int32_t rm_cubiceos_mixture_d2a_dt2(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double *work, size_t work_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_mixture_d2a_dt2_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float *work, size_t work_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `work` | `double *` | no unit | Temporary array for the call. | Not null. At least `RM_CUBICEOS_MIX_WORK` (3) entries for each component. |
| `work_len` | `size_t` | count | Number of entries of `work`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The second derivative of a in Pa m⁶/(mol² K²).

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double work[6];
double out = 0.0;
int32_t code = rm_cubiceos_mixture_d2a_dt2(&m, z, 2, 250, work, 6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 5.67886245017212e-06
```

- **Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### `reduced`

- **In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

- **Call:**

```c
int32_t rm_cubiceos_reduced(const rm_cubiceos_mix_params *params, double t, double p, rm_cubiceos_reduced_values *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_reduced_f32(const rm_cubiceos_mix_params_f32 *params, float t, float p, rm_cubiceos_reduced_values_f32 *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `params` | `const rm_cubiceos_mix_params *` | Pa m⁶/mol², m³/mol | Mixture values from `rm_cubiceos_mixture_params`. | Not null. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `rm_cubiceos_reduced_values *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Reduced with dimensionless A and B.

- **Errors:**

- Cause: It has no checks or error return; bad inputs or overflow can give nonfinite values.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double work[6];
rm_cubiceos_mix_params mp;
rm_cubiceos_mixture_params(&m, z, 2, 250, work, 6, &mp, NULL);
rm_cubiceos_reduced_values rv = {0.0, 0.0};
int32_t code = rm_cubiceos_reduced(&mp, 250, 3e6, &rv, NULL);
printf("%d %.15g %.15g\n", (int)code, rv.a, rv.b);
```

```text
0 0.751155022460187 0.0782031627115472
```

- **Method:** Scales a and b with temperature, pressure and the gas constant.

### `z_roots`

- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:**

```c
int32_t rm_cubiceos_z_roots(int32_t family, double a, double b, rm_cubiceos_roots *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_roots_f32(int32_t family, float a, float b, rm_cubiceos_roots_f32 *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `a` | `double` | no unit | Reduced attraction A. | Finite. |
| `b` | `double` | no unit | Reduced co-volume B. | Finite and greater than 0. |
| `out` | `rm_cubiceos_roots *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

- **Errors:**

- Cause: A or B breaks a stated rule, no root is greater than B, or a required result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double work[6];
rm_cubiceos_mix_params mp;
rm_cubiceos_mixture_params(&m, z, 2, 250, work, 6, &mp, NULL);
rm_cubiceos_reduced_values rv = {0.0, 0.0};
rm_cubiceos_roots roots = {0, {0.0, 0.0, 0.0}};
int32_t code;
rm_cubiceos_reduced(&mp, 250, 3e6, &rv, NULL);
code = rm_cubiceos_z_roots(RM_CUBICEOS_FAMILY_PR, rv.a, rv.b, &roots, NULL);
printf("%d %d %.15g\n", (int)code, (int)roots.count, roots.z[0]);
```

```text
0 1 0.106522304169506
```

- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `z_phase`

- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:**

```c
int32_t rm_cubiceos_z_phase(int32_t family, double a, double b, int32_t phase, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_phase_f32(int32_t family, float a, float b, int32_t phase, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `a` | `double` | no unit | Reduced attraction A. | Finite. |
| `b` | `double` | no unit | Reduced co-volume B. | Finite and greater than 0. |
| `phase` | `int32_t` | no unit | Phase choice: 0 liquid, 1 vapor, 2 stable. | 0 to 2 (`RM_CUBICEOS_PHASE_*`). |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

- **Result:** Return value `int32_t`: 0 on success, or an error code. One dimensionless compressibility factor Z > B.

- **Errors:**

- Cause: A or B breaks a stated rule, no root is greater than B, or a required result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double work[6];
rm_cubiceos_mix_params mp;
rm_cubiceos_mixture_params(&m, z, 2, 250, work, 6, &mp, NULL);
rm_cubiceos_reduced_values rv = {0.0, 0.0};
double out = 0.0;
int32_t code;
rm_cubiceos_reduced(&mp, 250, 3e6, &rv, NULL);
code = rm_cubiceos_z_phase(RM_CUBICEOS_FAMILY_PR, rv.a, rv.b, RM_CUBICEOS_PHASE_STABLE, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.106522304169506
```

- **Method:** Selects from z_roots by size or residual Gibbs energy.

### `pressure`

- **In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

- **Call:**

```c
int32_t rm_cubiceos_pressure(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double v, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pressure_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float v, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `v` | `double` | m³/mol | Molar volume. | Finite. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

- **Result:** Return value `int32_t`: 0 on success, or an error code. Pressure in Pa; the returned finite value can be negative.

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_pressure(&m, z, 2, 250, 1e-3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 1219054.90526044
```

- **Method:** Evaluates the chosen cubic pressure model without volume translation.

### `translated_volume`

- **In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

- **Call:**

```c
int32_t rm_cubiceos_translated_volume(const double *x, size_t x_len, const double *c, size_t c_len, double v, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_translated_volume_f32(const float *x, size_t x_len, const float *c, size_t c_len, float v, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `c` | `const double *` | m³/mol | Volume shift of each component. | Not null. Finite. |
| `c_len` | `size_t` | count | Number of entries of `c`. | Must match the problem size. At most 64 for mixtures. |
| `v` | `double` | m³/mol | Molar volume. | Finite. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The shifted molar volume in m³/mol; it can be zero or negative.

- **Errors:**

- Cause: The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double shift[2] = {1e-6, 2e-6};
double out = 0.0;
int32_t code = rm_cubiceos_translated_volume(z, 2, shift, 2, 1e-3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.0009984
```

- **Method:** Subtracts the composition-weighted shift from v.

### `ln_phi_shift`

- **In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

- **Call:**

```c
int32_t rm_cubiceos_ln_phi_shift(double c, double t, double p, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ln_phi_shift_f32(float c, float t, float p, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `double` | m³/mol | Volume shift of the component. | Finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. An additive dimensionless correction to ln phi.

- **Errors:**

- Cause: An input breaks a stated rule or the result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_ln_phi_shift(1e-6, 250, 3e6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 -0.00144326826051271
```

- **Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### `ln_phi`

- **In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

- **Call:**

```c
int32_t rm_cubiceos_ln_phi(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, size_t out_len, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ln_phi_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float p, float z, float *out, size_t out_len, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `z` | `double` | no unit | Compressibility factor of the phase. | Finite and greater than B. |
| `out` | `double *` | no unit | Natural logarithm of the fugacity coefficient of each component. | Not null. `out_len` entries. Written only when the code is 0. |
| `out_len` | `size_t` | count | Number of entries of `out`. | Must match the problem size. At most 64 for mixtures. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n). - `out` (1): writable output with at least n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes n dimensionless natural logarithms of fugacity coefficients.

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out[2] = {0.0, 0.0};
int32_t code = rm_cubiceos_ln_phi(&m, z, 2, 250, 3e6, zs, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 1.19194584193062 -4.16680440820374
```

- **Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### `residual_enthalpy`

- **In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

- **Call:**

```c
int32_t rm_cubiceos_residual_enthalpy(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_residual_enthalpy_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float p, float z, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `z` | `double` | no unit | Compressibility factor of the phase. | Finite and greater than B. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

- **Result:** Return value `int32_t`: 0 on success, or an error code. Residual enthalpy in J/mol.

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_residual_enthalpy(&m, z, 2, 250, 3e6, zs, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 -16023.8251106837
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_entropy`

- **In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

- **Call:**

```c
int32_t rm_cubiceos_residual_entropy(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_residual_entropy_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float p, float z, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `z` | `double` | no unit | Compressibility factor of the phase. | Finite and greater than B. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

- **Result:** Return value `int32_t`: 0 on success, or an error code. Residual entropy in J/(mol K).

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_residual_entropy(&m, z, 2, 250, 3e6, zs, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 -47.2726124074733
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_gibbs`

- **In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

- **Call:**

```c
int32_t rm_cubiceos_residual_gibbs(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_residual_gibbs_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float p, float z, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `z` | `double` | no unit | Compressibility factor of the phase. | Finite and greater than B. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

- **Result:** Return value `int32_t`: 0 on success, or an error code. Residual Gibbs energy in J/mol.

- **Errors:**

- Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_residual_gibbs(&m, z, 2, 250, 3e6, zs, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 -4205.67200881538
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `rachford_rice`

- **In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

- **Call:**

```c
int32_t rm_cubiceos_rachford_rice(const double *z, size_t z_len, const double *k, size_t k_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_rachford_rice_f32(const float *z, size_t z_len, const float *k, size_t k_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `z` | `const double *` | no unit | Mole fractions of the feed. | Not null. Finite, nonnegative and with a positive sum. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must match the problem size. At most 64 for mixtures. |
| `k` | `const double *` | no unit | K values (vapor mole fraction divided by liquid mole fraction). | Not null. Positive. |
| `k_len` | `size_t` | count | Number of entries of `k`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

- **Result:** Return value `int32_t`: 0 on success, or an error code. A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

- **Errors:**

- Cause: An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_rachford_rice(z, 2, kv, 2, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.294444444444444
```

- **Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### `phase_compositions`

- **In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

- **Call:**

```c
int32_t rm_cubiceos_phase_compositions(const double *z, size_t z_len, const double *k, size_t k_len, double v, double *x, double *y, size_t xy_len, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_phase_compositions_f32(const float *z, size_t z_len, const float *k, size_t k_len, float v, float *x, float *y, size_t xy_len, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `z` | `const double *` | no unit | Mole fractions of the feed. | Not null. Finite, nonnegative and with a positive sum. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must match the problem size. At most 64 for mixtures. |
| `k` | `const double *` | no unit | K values (vapor mole fraction divided by liquid mole fraction). | Not null. Positive. |
| `k_len` | `size_t` | count | Number of entries of `k`. | Must match the problem size. At most 64 for mixtures. |
| `v` | `double` | no unit | Vapor fraction. | Finite. |
| `x` | `double *` | no unit | Mole fractions of the liquid (or of the feed). Output array. | Not null. Written only when the code is 0. |
| `y` | `double *` | no unit | Mole fractions of the vapor. Output array. | Not null. Written only when the code is 0. |
| `xy_len` | `size_t` | count | Number of entries of `xy`. | Must match the problem size. At most 64 for mixtures. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes liquid x and vapor y; with a balance root, each phase sums to one.

- **Errors:**

- Cause: An input breaks a stated rule or an output value is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double x[2] = {0.0, 0.0};
double y[2] = {0.0, 0.0};
int32_t code = rm_cubiceos_phase_compositions(z, 2, kv, 2, 0.3, x, y, 2, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", (int)code, x[0], x[1], y[0], y[1]);
```

```text
0 0.181818181818182 0.821917808219178 0.909090909090909 0.0821917808219178
```

- **Method:** Uses the component amount balance and multiplies liquid fractions by K.

### `wilson_k`

- **In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

- **Call:**

```c
int32_t rm_cubiceos_wilson_k(const rm_cubiceos_component *comp, double t, double p, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_k_f32(const rm_cubiceos_component_f32 *comp, float t, float p, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. A dimensionless K estimate.

- **Errors:**

- Cause: A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_wilson_k(&c[0], 250, 3e6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 5.5803778528541
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_ln_k`

- **In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

- **Call:**

```c
int32_t rm_cubiceos_wilson_ln_k(const rm_cubiceos_component *comp, double t, double p, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_ln_k_f32(const rm_cubiceos_component_f32 *comp, float t, float p, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The dimensionless natural logarithm of the K estimate.

- **Errors:**

- Cause: A component or state input breaks a stated rule or the result is not finite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_wilson_ln_k(&c[0], 250, 3e6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 1.71925648966587
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_pressure`

- **In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

- **Call:**

```c
int32_t rm_cubiceos_wilson_pressure(const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_pressure_f32(const rm_cubiceos_component_f32 *comp, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. An estimated vapor pressure in Pa.

- **Errors:**

- Cause: A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_wilson_pressure(&c[0], 250, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 16741133.5585623
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_bubble_pressure`

- **In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```c
int32_t rm_cubiceos_wilson_bubble_pressure(const rm_cubiceos_component *comps, size_t comps_len, const double *x, size_t x_len, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_bubble_pressure_f32(const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *x, size_t x_len, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | `const rm_cubiceos_component *` | K, Pa, no unit | Array of components. | Not null, even for length 0. At most 64 entries. |
| `comps_len` | `size_t` | count | Number of entries of `comps`. | Must match the problem size. At most 64 for mixtures. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The estimated bubble pressure in Pa.

- **Errors:**

- Cause: An input breaks a stated rule, no finite result exists.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_wilson_bubble_pressure(c, 2, z, 2, 250, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 6721246.63650183
```

- **Method:** Combines pure Wilson pressures with composition weights.

### `wilson_bubble_temperature`

- **In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```c
int32_t rm_cubiceos_wilson_bubble_temperature(const rm_cubiceos_component *comps, size_t comps_len, const double *x, size_t x_len, double p, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_bubble_temperature_f32(const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *x, size_t x_len, float p, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | `const rm_cubiceos_component *` | K, Pa, no unit | Array of components. | Not null, even for length 0. At most 64 entries. |
| `comps_len` | `size_t` | count | Number of entries of `comps`. | Must match the problem size. At most 64 for mixtures. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The estimated bubble temperature in K.

- **Errors:**

- Cause: An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_wilson_bubble_temperature(c, 2, z, 2, 3e6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 209.366339237796
```

- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_dew_pressure`

- **In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```c
int32_t rm_cubiceos_wilson_dew_pressure(const rm_cubiceos_component *comps, size_t comps_len, const double *y, size_t y_len, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_dew_pressure_f32(const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *y, size_t y_len, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | `const rm_cubiceos_component *` | K, Pa, no unit | Array of components. | Not null, even for length 0. At most 64 entries. |
| `comps_len` | `size_t` | count | Number of entries of `comps`. | Must match the problem size. At most 64 for mixtures. |
| `y` | `const double *` | no unit | Mole fractions of the vapor. | Not null. Finite, nonnegative and with a positive sum. |
| `y_len` | `size_t` | count | Number of entries of `y`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The estimated dew pressure in Pa.

- **Errors:**

- Cause: An input breaks a stated rule, no finite result exists.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_wilson_dew_pressure(c, 2, z, 2, 250, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 68756.8948858645
```

- **Method:** Combines pure Wilson pressures with composition weights.

### `wilson_dew_temperature`

- **In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```c
int32_t rm_cubiceos_wilson_dew_temperature(const rm_cubiceos_component *comps, size_t comps_len, const double *y, size_t y_len, double p, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_dew_temperature_f32(const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *y, size_t y_len, float p, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | `const rm_cubiceos_component *` | K, Pa, no unit | Array of components. | Not null, even for length 0. At most 64 entries. |
| `comps_len` | `size_t` | count | Number of entries of `comps`. | Must match the problem size. At most 64 for mixtures. |
| `y` | `const double *` | no unit | Mole fractions of the vapor. | Not null. Finite, nonnegative and with a positive sum. |
| `y_len` | `size_t` | count | Number of entries of `y`. | Must match the problem size. At most 64 for mixtures. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The estimated dew temperature in K.

- **Errors:**

- Cause: An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_wilson_dew_temperature(c, 2, z, 2, 3e6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 381.97940310669
```

- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_vapor_fraction`

- **In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

- **Call:**

```c
int32_t rm_cubiceos_wilson_vapor_fraction(const rm_cubiceos_component *comps, size_t comps_len, const double *z, size_t z_len, double t, double p, double *k, size_t k_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_vapor_fraction_f32(const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *z, size_t z_len, float t, float p, float *k, size_t k_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | `const rm_cubiceos_component *` | K, Pa, no unit | Array of components. | Not null, even for length 0. At most 64 entries. |
| `comps_len` | `size_t` | count | Number of entries of `comps`. | Must match the problem size. At most 64 for mixtures. |
| `z` | `const double *` | no unit | Mole fractions of the feed. | Not null. Finite, nonnegative and with a positive sum. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `k` | `double *` | no unit | K values (vapor mole fraction divided by liquid mole fraction). Output array. | Not null. Written only when the code is 0. |
| `k_len` | `size_t` | count | Number of entries of `k`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

- **Errors:**

- Cause: An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double k[2] = {0.0, 0.0};
double out = 0.0;
int32_t code = rm_cubiceos_wilson_vapor_fraction(c, 2, z, 2, 250, 3e6, k, 2, &out, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, out, k[0], k[1]);
```

```text
0 0.274592992353487 5.5803778528541 0.0137740072649495
```

- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### `wilson_flash`

- **In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

- **Call:**

```c
int32_t rm_cubiceos_wilson_flash(const rm_cubiceos_component *comps, size_t comps_len, const double *z, size_t z_len, double t, double p, double *k, double *x, double *y, size_t xyk_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_flash_f32(const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *z, size_t z_len, float t, float p, float *k, float *x, float *y, size_t xyk_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | `const rm_cubiceos_component *` | K, Pa, no unit | Array of components. | Not null, even for length 0. At most 64 entries. |
| `comps_len` | `size_t` | count | Number of entries of `comps`. | Must match the problem size. At most 64 for mixtures. |
| `z` | `const double *` | no unit | Mole fractions of the feed. | Not null. Finite, nonnegative and with a positive sum. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `k` | `double *` | no unit | K values (vapor mole fraction divided by liquid mole fraction). Output array. | Not null. Written only when the code is 0. |
| `x` | `double *` | no unit | Mole fractions of the liquid (or of the feed). Output array. | Not null. Written only when the code is 0. |
| `y` | `double *` | no unit | Mole fractions of the vapor. Output array. | Not null. Written only when the code is 0. |
| `xyk_len` | `size_t` | count | Number of entries of `xyk`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `k` (1): writable K output with at least n entries. - `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

- **Errors:**

- Cause: An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double k[2] = {0.0, 0.0};
double x[2] = {0.0, 0.0};
double y[2] = {0.0, 0.0};
double out = 0.0;
int32_t code = rm_cubiceos_wilson_flash(c, 2, z, 2, 250, 3e6, k, x, y, 2, &out, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, out, x[0], y[0]);
```

```text
0 0.274592992353487 0.177168345384684 0.988666310811498
```

- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### `pt_flash`

- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

- **Call:**

```c
int32_t rm_cubiceos_pt_flash(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double p, double *x, double *y, size_t xy_len, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pt_flash_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, float t, float p, float *x, float *y, size_t xy_len, rm_cubiceos_flash_f32 *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Mole fractions of the feed. | Not null. Finite, nonnegative and with a positive sum. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `x` | `double *` | no unit | Mole fractions of the liquid (or of the feed). Output array. | Not null. Written only when the code is 0. |
| `y` | `double *` | no unit | Mole fractions of the vapor. Output array. | Not null. Written only when the code is 0. |
| `xy_len` | `size_t` | count | Number of entries of `xy`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `rm_cubiceos_flash *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `mix` (no unit): a checked Mixture, made with new. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `work` (temporary values): at least 6 * n entries (FLASH_WORK * n). - `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

- **Errors:**

- Cause: An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double x[2] = {0.0, 0.0};
double y[2] = {0.0, 0.0};
rm_cubiceos_flash flash = {0.0, 0.0, 0.0, 0, 0};
int32_t code = rm_cubiceos_pt_flash(&m, z, 2, 250, 3e6, x, y, 2, &flash, NULL);
printf("%d %d %.15g %.15g %.15g\n", (int)code, (int)flash.phase, flash.v, x[0], y[0]);
```

```text
0 2 0.216015949467019 0.241156093641489 0.976490251838746
```

- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### `ph_flash`

- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

- **Call:**

```c
int32_t rm_cubiceos_ph_flash(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, const double *coefficients, size_t coefficients_len, const double *reference, size_t reference_len, double p, double target, double t_min, double t_max, double *x, double *y, size_t xy_len, double *t_out, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ph_flash_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, const float *coefficients, size_t coefficients_len, const float *reference, size_t reference_len, float p, float target, float t_min, float t_max, float *x, float *y, size_t xy_len, float *t_out, rm_cubiceos_flash_f32 *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Amounts of the feed; they are normalized by their sum. | Not null. Finite, nonnegative and with a positive sum. The critical point needs positive amounts. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must equal the number of components. |
| `coefficients` | `const double *` | J/(mol K^(k+1)) | Ideal-gas heat capacity `Cp(T) = sum c[k] T^k`: n rows of equal length, one row per component. | Not null. Finite. `coefficients_len` is a positive multiple of n. |
| `coefficients_len` | `size_t` | count | Number of entries of `coefficients`. | Positive multiple of n. |
| `reference` | `const double *` | K, Pa, J/mol, J/(mol K) | Four values per component: `t_ref`, `p_ref`, `h_ref`, `s_ref`. | Not null. `t_ref` and `p_ref` finite and greater than 0; `h_ref` and `s_ref` finite. |
| `reference_len` | `size_t` | count | Number of entries of `reference`. | Must be 4 n. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `target` | `double` | J/mol or J/(mol K) | Molar enthalpy (PH) or molar entropy (PS) to reach. | Finite. It must lie between the values at `t_min` and `t_max`. |
| `t_min` | `double` | K | Lower end of the temperature search interval. | Finite and greater than 0. |
| `t_max` | `double` | K | Upper end of the temperature search interval. | Finite and greater than `t_min`. |
| `x` | `double *` | no unit | Liquid mole fractions. Output array. | Not null. Written only when the code is 0. |
| `y` | `double *` | no unit | Vapor mole fractions. Output array. | Not null. Written only when the code is 0. |
| `xy_len` | `size_t` | count | Number of entries of `x` and of `y`. | At least n. At most 64. |
| `t_out` | `double *` | K | Temperature found. Output. | Not null. Written only when the code is 0. |
| `out` | `rm_cubiceos_flash *` | see Result | Phase split and compressibility factors at the temperature found. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes the temperature to `t_out`, the liquid and vapor compositions to `x` and `y`, and a flash with phase, vapor fraction, both roots and iteration count to `out`. Outputs change only when the code is 0.

- **Errors:**

- Cause: An input breaks a stated rule, the target is not between the values at the interval ends, or the search does not converge.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- `no_value` (kind 2): the target is not between the values at `t_min` and `t_max`. Widen the interval.
- `no_convergence` (kind 3): the search did not converge.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double coef[6] = {30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001};
const double ref[8] = {300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0};
double x[2] = {0.0, 0.0};
double y[2] = {0.0, 0.0};
double tf = 0.0;
rm_cubiceos_flash flash = {0.0, 0.0, 0.0, 0, 0};
int32_t code = rm_cubiceos_ph_flash(&m, z, 2, coef, 6, ref, 8, 2e6, -4000.0, 250, 400, x, y, 2, &tf, &flash, NULL);
printf("%d %d %.9g %.9g\n", (int)code, (int)flash.phase, tf, flash.v);
```

```text
0 2 343.622392 0.745586033
```

- **Method:** Brackets the temperature in the interval and solves the total residual-plus-ideal enthalpy with a flash at each trial temperature.

### `ps_flash`

- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

- **Call:**

```c
int32_t rm_cubiceos_ps_flash(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, const double *coefficients, size_t coefficients_len, const double *reference, size_t reference_len, double p, double target, double t_min, double t_max, double *x, double *y, size_t xy_len, double *t_out, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ps_flash_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, const float *coefficients, size_t coefficients_len, const float *reference, size_t reference_len, float p, float target, float t_min, float t_max, float *x, float *y, size_t xy_len, float *t_out, rm_cubiceos_flash_f32 *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Amounts of the feed; they are normalized by their sum. | Not null. Finite, nonnegative and with a positive sum. The critical point needs positive amounts. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must equal the number of components. |
| `coefficients` | `const double *` | J/(mol K^(k+1)) | Ideal-gas heat capacity `Cp(T) = sum c[k] T^k`: n rows of equal length, one row per component. | Not null. Finite. `coefficients_len` is a positive multiple of n. |
| `coefficients_len` | `size_t` | count | Number of entries of `coefficients`. | Positive multiple of n. |
| `reference` | `const double *` | K, Pa, J/mol, J/(mol K) | Four values per component: `t_ref`, `p_ref`, `h_ref`, `s_ref`. | Not null. `t_ref` and `p_ref` finite and greater than 0; `h_ref` and `s_ref` finite. |
| `reference_len` | `size_t` | count | Number of entries of `reference`. | Must be 4 n. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `target` | `double` | J/mol or J/(mol K) | Molar enthalpy (PH) or molar entropy (PS) to reach. | Finite. It must lie between the values at `t_min` and `t_max`. |
| `t_min` | `double` | K | Lower end of the temperature search interval. | Finite and greater than 0. |
| `t_max` | `double` | K | Upper end of the temperature search interval. | Finite and greater than `t_min`. |
| `x` | `double *` | no unit | Liquid mole fractions. Output array. | Not null. Written only when the code is 0. |
| `y` | `double *` | no unit | Vapor mole fractions. Output array. | Not null. Written only when the code is 0. |
| `xy_len` | `size_t` | count | Number of entries of `x` and of `y`. | At least n. At most 64. |
| `t_out` | `double *` | K | Temperature found. Output. | Not null. Written only when the code is 0. |
| `out` | `rm_cubiceos_flash *` | see Result | Phase split and compressibility factors at the temperature found. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes the temperature to `t_out`, the liquid and vapor compositions to `x` and `y`, and a flash with phase, vapor fraction, both roots and iteration count to `out`. Outputs change only when the code is 0.

- **Errors:**

- Cause: An input breaks a stated rule, the target is not between the values at the interval ends, or the search does not converge.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- `no_value` (kind 2): the target is not between the values at `t_min` and `t_max`. Widen the interval.
- `no_convergence` (kind 3): the search did not converge.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double coef[6] = {30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001};
const double ref[8] = {300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0};
double x[2] = {0.0, 0.0};
double y[2] = {0.0, 0.0};
double tf = 0.0;
rm_cubiceos_flash flash = {0.0, 0.0, 0.0, 0, 0};
int32_t code = rm_cubiceos_ps_flash(&m, z, 2, coef, 6, ref, 8, 2e6, -30.0, 250, 400, x, y, 2, &tf, &flash, NULL);
printf("%d %d %.9g %.9g\n", (int)code, (int)flash.phase, tf, flash.v);
```

```text
0 2 341.771823 0.715735865
```

- **Method:** Same method as `ph_flash`, with the molar entropy, which includes the mixing term, as the target.

### `critical_point`

- **In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

- **Call:**

```c
int32_t rm_cubiceos_critical_point(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_critical_point_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Amounts of the feed; they are normalized by their sum. | Not null. Finite, nonnegative and with a positive sum. The critical point needs positive amounts. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must equal the number of components. |
| `out` | `double *` | K, Pa, m^3/mol | Three values: temperature, pressure and volume of one mole of feed. Output array. | Not null, with room for 3 values. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes the critical temperature, pressure and volume to `out`. Outputs change only when the code is 0.

- **Errors:**

- Cause: An input breaks a stated rule, or the iteration fails.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- `no_convergence` (kind 3): the iteration failed.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double cr[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_critical_point(&m, z, 2, cr, NULL);
printf("%d %.6g %.6g %.6g\n", (int)code, cr[0], cr[1], cr[2]);
```

```text
0 389.604 8.16354e+06 0.000184753
```

- **Method:** Solves, with a damped Newton method, that the smallest eigenvalue of the composition Hessian and the cubic condition are both zero; the start is the weighted critical temperature.

### `critical_point_from`

- **In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

- **Call:**

```c
int32_t rm_cubiceos_critical_point_from(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t_guess, double v_guess, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_critical_point_from_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, float t_guess, float v_guess, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Amounts of the feed; they are normalized by their sum. | Not null. Finite, nonnegative and with a positive sum. The critical point needs positive amounts. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must equal the number of components. |
| `t_guess` | `double` | K | Start value of the temperature. | Finite and greater than 0. |
| `v_guess` | `double` | m^3/mol | Start value of the volume of one mole of feed. | Finite and greater than 0. |
| `out` | `double *` | K, Pa, m^3/mol | Three values: temperature, pressure and volume. Output array. | Not null, with room for 3 values. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes the critical temperature, pressure and volume to `out`. Outputs change only when the code is 0.

- **Errors:**

- Cause: An input breaks a stated rule, or the iteration fails from this guess.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- `no_convergence` (kind 3): the iteration failed. Try another guess.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double cr[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_critical_point_from(&m, z, 2, 400.0, 2.5e-4, cr, NULL);
printf("%d %.6g %.6g %.6g\n", (int)code, cr[0], cr[1], cr[2]);
```

```text
0 389.604 8.16354e+06 0.000184753
```

- **Method:** The method of `critical_point`, with the start values of the caller.

### `phase_envelope`

- **In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

- **Call:**

```c
int32_t rm_cubiceos_phase_envelope(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double *points, size_t points_len, double *incipient, size_t incipient_len, size_t *sizes, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_phase_envelope_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, float t, float *points, size_t points_len, float *incipient, size_t incipient_len, size_t *sizes, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Amounts of the feed; they are normalized by their sum. | Not null. Finite, nonnegative and with a positive sum. The critical point needs positive amounts. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must equal the number of components. |
| `t` | `double` | K | Start temperature of the curve. | Finite and greater than 0. |
| `points` | `double *` | K, Pa, no unit | Per point four values: temperature, pressure, liquid Z, vapor Z. Output array. | Not null. Written only when the code is 0. |
| `points_len` | `size_t` | count | Number of `double` entries of `points`. | Four per point. At most 4096. |
| `incipient` | `double *` | no unit | Per point n incipient mole fractions. Output array. | Not null. Written only when the code is 0. |
| `incipient_len` | `size_t` | count | Number of entries of `incipient`. | n per point. At most 8192. |
| `sizes` | `size_t *` | count | Three values: points written, index of the highest temperature, index of the highest pressure. | Not null, with room for 3 values. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. The number of points is `points_len / 4`. Writes the points, the incipient vapor compositions and the three sizes. Call `rm_cubiceos_phase_envelope_size` for the lengths. Outputs change only when the code is 0.

- **Errors:**

- Cause: An input breaks a stated rule, a buffer is too short, the start cannot converge, or the continuation fails.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- A short buffer gives `invalid_input` and writes nothing. Call `rm_cubiceos_phase_envelope_size` and pass the lengths it gives.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double pts[32];
double inc[16];
size_t sz[3] = {0, 0, 0};
int32_t code = rm_cubiceos_phase_envelope(&m, z, 2, 180.0, pts, 32, inc, 16, sz, NULL);
printf("%d %zu %.6g %.6g\n", (int)code, sz[0], pts[0], pts[1]);
```

```text
0 8 180 1.41755e+06
```

- **Method:** Newton continuation of equal-fugacity states with a step of 1/32 in the fastest-changing log coordinate.

### `phase_envelope_with_options`

- **In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

- **Call:**

```c
int32_t rm_cubiceos_phase_envelope_with_options(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, int32_t branch, double step, size_t npoints, double *points, size_t points_len, double *incipient, size_t incipient_len, size_t *sizes, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_phase_envelope_with_options_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, float t, int32_t branch, float step, size_t npoints, float *points, size_t points_len, float *incipient, size_t incipient_len, size_t *sizes, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Amounts of the feed; they are normalized by their sum. | Not null. Finite, nonnegative and with a positive sum. The critical point needs positive amounts. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must equal the number of components. |
| `t` | `double` | K | Start temperature of the curve. | Finite and greater than 0. |
| `branch` | `int32_t` | code | 0 for the bubble branch, 1 for the dew branch (`RM_CUBICEOS_ENVELOPE_BUBBLE`, `RM_CUBICEOS_ENVELOPE_DEW`). | 0 or 1. |
| `step` | `double` | no unit | Largest step in the log coordinates. A negative value starts with falling temperature. | Finite, not zero, absolute value at most 1. |
| `npoints` | `size_t` | count | Number of points to trace. | At least 1 and at most 1024; n times `npoints` at most 8192. |
| `points` | `double *` | K, Pa, no unit | Per point four values: temperature, pressure, liquid Z, vapor Z. Output array. | Not null. Written only when the code is 0. |
| `points_len` | `size_t` | count | Number of `double` entries of `points`. | Four per point. At most 4096. |
| `incipient` | `double *` | no unit | Per point n incipient mole fractions. Output array. | Not null. Written only when the code is 0. |
| `incipient_len` | `size_t` | count | Number of entries of `incipient`. | n per point. At most 8192. |
| `sizes` | `size_t *` | count | Three values: points written, index of the highest temperature, index of the highest pressure. | Not null, with room for 3 values. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes `npoints` points, the incipient compositions and the three sizes. Outputs change only when the code is 0.

- **Errors:**

- Cause: An input breaks a stated rule, a buffer is too short, or the continuation fails.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- A short buffer gives `invalid_input` and writes nothing. Call `rm_cubiceos_phase_envelope_size` and pass the lengths it gives.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double pts[32];
double inc[16];
size_t sz[3] = {0, 0, 0};
int32_t code = rm_cubiceos_phase_envelope_with_options(&m, z, 2, 180.0, RM_CUBICEOS_ENVELOPE_BUBBLE, 1.0 / 32.0, 8, pts, 32, inc, 16, sz, NULL);
printf("%d %zu %.6g %.6g\n", (int)code, sz[0], pts[0], pts[1]);
```

```text
0 8 180 1.41755e+06
```

- **Method:** Newton continuation as in `phase_envelope`.

### `full_phase_envelope`

- **In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

- **Call:**

```c
int32_t rm_cubiceos_full_phase_envelope(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double step, size_t npoints, double *points, size_t points_len, double *incipient, size_t incipient_len, size_t *sizes, double *values, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_full_phase_envelope_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, float t, float step, size_t npoints, float *points, size_t points_len, float *incipient, size_t incipient_len, size_t *sizes, float *values, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Amounts of the feed; they are normalized by their sum. | Not null. Finite, nonnegative and with a positive sum. The critical point needs positive amounts. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must equal the number of components. |
| `t` | `double` | K | Start temperature of the curve. | Finite and greater than 0. |
| `step` | `double` | no unit | Largest step in the log coordinates. | Finite, greater than 0, at most 1. |
| `npoints` | `size_t` | count | Largest number of points of each branch. | At least 1. `2 npoints + 1` at most 1024, and n times that at most 8192. |
| `points` | `double *` | K, Pa, no unit | Per point four values: temperature, pressure, liquid Z, vapor Z. Output array. | Not null. Written only when the code is 0. |
| `points_len` | `size_t` | count | Number of `double` entries of `points`. | Four per point. At most 4096. |
| `incipient` | `double *` | no unit | Per point n incipient mole fractions. Output array. | Not null. Written only when the code is 0. |
| `incipient_len` | `size_t` | count | Number of entries of `incipient`. | n per point. At most 8192. |
| `sizes` | `size_t *` | count | Two values: points written and index of the critical point. | Not null, with room for 2 values. |
| `values` | `double *` | K, Pa, m^3/mol, no unit | Eleven values: critical temperature, pressure and volume; then temperature, pressure, liquid Z and vapor Z of the point of highest temperature and of the point of highest pressure. | Not null, with room for 11 values. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes the points in order (bubble branch, critical point, dew branch), the incipient compositions, the two sizes and the eleven values. For the lengths, pass `2 * npoints + 1` as `points` to `rm_cubiceos_phase_envelope_size`. Outputs change only when the code is 0.

- **Errors:**

- Cause: An input breaks a stated rule, a buffer is too short, or a branch does not reach the critical point in `npoints` points.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- A short buffer gives `invalid_input` and writes nothing. Call `rm_cubiceos_phase_envelope_size`.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double pts[3208];
double inc[1604];
size_t sz[2] = {0, 0};
double v[11];
const double zb[2] = {0.4, 0.6};
int32_t code = rm_cubiceos_full_phase_envelope(&m, zb, 2, 250.0, 1.0 / 32.0, 400, pts, 3208, inc, 1604, sz, v, NULL);
printf("%d %.6g %.6g\n", (int)code, v[0], v[1]);
```

```text
0 389.604 8.16354e+06
```

- **Method:** Continuation of both branches up to the critical point, which `critical_point` solves; the maxima are refined between the samples.

### `phase_envelope_size`

- **In plain words:** Gives the buffer lengths that an envelope call needs.

- **Call:**

```c
int32_t rm_cubiceos_phase_envelope_size(size_t n, size_t points, size_t *out, rm_cubiceos_error_detail *detail);
```
  This function has no `_f32` form: the lengths do not depend on the type.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | Number of components. | 1 to 64. |
| `points` | `size_t` | count | Number of points of the envelope. For `rm_cubiceos_full_phase_envelope` pass `2 * npoints + 1`. | At least 1 and at most 1024; n times `points` at most 8192. |
| `out` | `size_t *` | count | Two values: the length of `points` and the length of `incipient`, in reals. Output array. | Not null, with room for 2 values. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Writes `4 * points` and `n * points` to `out`.

- **Errors:**

- Cause: `n` or `points` is outside its limits.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
size_t need[2] = {0, 0};
int32_t code = rm_cubiceos_phase_envelope_size(2, 8, need, NULL);
printf("%d %zu %zu\n", (int)code, need[0], need[1]);
```

```text
0 32 16
```

- **Method:** Four reals per point and n reals per point.

### `tangent_plane_distance`

- **In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

- **Call:**

```c
int32_t rm_cubiceos_tangent_plane_distance(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, const double *w, size_t w_len, double t, double p, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_tangent_plane_distance_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, const float *w, size_t w_len, float t, float p, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Mole fractions of the feed. | Not null. Finite, nonnegative and with a positive sum. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must match the problem size. At most 64 for mixtures. |
| `w` | `const double *` | no unit | Mole fractions of the trial composition. | Not null. Finite, nonnegative and with a positive sum. |
| `w_len` | `size_t` | count | Number of entries of `w`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `mix` (no unit): a checked Mixture, made with new. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `w` (1 or mol): trial composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `work` (temporary values): at least 5 * n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

- **Errors:**

- Cause: An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double w[2] = {0.5, 0.5};
double out = 0.0;
int32_t code = rm_cubiceos_tangent_plane_distance(&m, z, 2, w, 2, 250, 3e6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.0140009738246162
```

- **Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### `stability_test`

- **In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

- **Call:**

```c
int32_t rm_cubiceos_stability_test(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double p, double *out, size_t out_len, double *tm, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_stability_test_f32(const rm_cubiceos_mixture_f32 *mixture, const float *z, size_t z_len, float t, float p, float *out, size_t out_len, float *tm, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `z` | `const double *` | no unit | Mole fractions of the feed. | Not null. Finite, nonnegative and with a positive sum. |
| `z_len` | `size_t` | count | Number of entries of `z`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `out_len` | `size_t` | count | Number of entries of `out`. | Must match the problem size. At most 64 for mixtures. |
| `tm` | `double *` | no unit | Result: tangent-plane distance of the best trial composition. | Not null. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: - `mix` (no unit): a checked Mixture, made with new. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `work` (temporary values): at least 6 * n entries. - `out` (1): writable trial-composition output with at least n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

- **Errors:**

- Cause: An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double trial[2] = {0.0, 0.0};
double tm = 0.0;
int32_t code = rm_cubiceos_stability_test(&m, z, 2, 250, 3e6, trial, 2, &tm, NULL);
printf("%d %.15g %.15g\n", (int)code, tm, trial[0]);
```

```text
0 -0.497083602292431 0.987245374732208
```

- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### `saturation_pressure`

- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:**

```c
int32_t rm_cubiceos_saturation_pressure(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_pressure_f32(int32_t family, const rm_cubiceos_component_f32 *comp, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Saturation pressure in Pa.

- **Errors:**

- Cause: An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_saturation_pressure(RM_CUBICEOS_FAMILY_PR, &c[0], 150, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 1046929.9909661
```

- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### `saturation_z`

- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:**

```c
int32_t rm_cubiceos_saturation_z(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_z_f32(int32_t family, const rm_cubiceos_component_f32 *comp, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | no unit | Two compressibility factors, liquid then vapor. | Not null. Two entries. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Two dimensionless Z values in liquid, vapor order.

- **Errors:**

- Cause: An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out[2] = {0.0, 0.0};
int32_t code = rm_cubiceos_saturation_z(RM_CUBICEOS_FAMILY_PR, &c[0], 150, out, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 0.0346526119769993 0.815298703059998
```

- **Method:** Solves saturation pressure, then selects the smallest and largest roots.

### `saturation_temperature`

- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:**

```c
int32_t rm_cubiceos_saturation_temperature(int32_t family, const rm_cubiceos_component *comp, double p, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_temperature_f32(int32_t family, const rm_cubiceos_component_f32 *comp, float p, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3 (`RM_CUBICEOS_FAMILY_*`). |
| `comp` | `const rm_cubiceos_component *` | K, Pa, no unit | One component (fields `tc`, `pc`, `omega`). | Not null. tc > 0, pc > 0, omega in [-1, 3], all finite. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Saturation temperature in K.

- **Errors:**

- Cause: An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_saturation_temperature(RM_CUBICEOS_FAMILY_PR, &c[0], 1e6, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 148.995059394857
```

- **Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### `bubble_pressure`

- **In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:**

```c
int32_t rm_cubiceos_bubble_pressure(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double *y, size_t y_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_bubble_pressure_f32(const rm_cubiceos_mixture_f32 *mixture, const float *x, size_t x_len, float t, float *y, size_t y_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `x` | `const double *` | no unit | Mole fractions of the liquid (or of the feed). | Not null. Finite, nonnegative and with a positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `y` | `double *` | no unit | Mole fractions of the vapor. Output array. | Not null. Written only when the code is 0. |
| `y_len` | `size_t` | count | Number of entries of `y`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Pressure in Pa and the normalized new-phase composition in y.

- **Errors:**

- Cause: An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double y[2] = {0.0, 0.0};
double out = 0.0;
int32_t code = rm_cubiceos_bubble_pressure(&m, z, 2, 250, y, 2, &out, NULL);
printf("%d %.15g %.15g\n", (int)code, out, y[0]);
```

```text
0 5248060.55098985 0.977767942649516
```

- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `dew_pressure`

- **In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:**

```c
int32_t rm_cubiceos_dew_pressure(const rm_cubiceos_mixture *mixture, const double *y, size_t y_len, double t, double *x, size_t x_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_dew_pressure_f32(const rm_cubiceos_mixture_f32 *mixture, const float *y, size_t y_len, float t, float *x, size_t x_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `y` | `const double *` | no unit | Mole fractions of the vapor. | Not null. Finite, nonnegative and with a positive sum. |
| `y_len` | `size_t` | count | Number of entries of `y`. | Must match the problem size. At most 64 for mixtures. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `x` | `double *` | no unit | Mole fractions of the liquid (or of the feed). Output array. | Not null. Written only when the code is 0. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Must match the problem size. At most 64 for mixtures. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

Limits of the model, as the reference page states them: `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.

- **Result:** Return value `int32_t`: 0 on success, or an error code. Pressure in Pa and the normalized new-phase composition in x.

- **Errors:**

- Cause: An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double x[2] = {0.0, 0.0};
double out = 0.0;
int32_t code = rm_cubiceos_dew_pressure(&m, z, 2, 250, x, 2, &out, NULL);
printf("%d %.15g %.15g\n", (int)code, out, x[0]);
```

```text
0 66029.3826090181 0.00237008119879913
```

- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `mixture_check`

- **In plain words:** Checks a mixture without calculating anything. Use it to find a bad component or interaction early.

- **Call:**

```c
int32_t rm_cubiceos_mixture_check(const rm_cubiceos_mixture *mixture, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_mixture_check_f32(const rm_cubiceos_mixture_f32 *mixture, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. kij is null with length 0, or a symmetric n by n array with zero diagonal and entries less than 1. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Only the return code. It is 0 when the mixture is valid.

- **Errors:**

- Cause: A component, kij entry, count or family breaks a stated rule.
- `invalid_input` (kind 1): an input is outside its limits. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
int32_t code = rm_cubiceos_mixture_check(&m, NULL);
printf("%d\n", (int)code);
```

```text
0
```

- **Method:** Runs the same mixture checks that every other call runs.

### `error_kind`

- **In plain words:** Gets the error kind from a return code. Use it to test the kind without the position.

- **Call:**

```c
int32_t rm_cubiceos_error_kind(int32_t code);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | no unit | A return code from any call. | Any value. |

- **Result:** `int32_t`: the kind, 0 to 6.

- **Errors:**

- Cause: It does not fail.

- **Example:**

```c
printf("%d\n", (int)rm_cubiceos_error_kind(769));
```

```text
1
```

- **Method:** Takes the code modulo 256.

### `error_kind_name`

- **In plain words:** Gets the name of the error kind of a return code. Use it for messages.

- **Call:**

```c
const char *rm_cubiceos_error_kind_name(int32_t code);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | `int32_t` | no unit | A return code from any call. | Any value. |

- **Result:** `const char *`: a static text such as `invalid_input`. Do not free it.

- **Errors:**

- Cause: It does not fail. An unknown kind gives `unknown`.

- **Example:**

```c
printf("%s\n", rm_cubiceos_error_kind_name(769));
```

```text
invalid_input
```

- **Method:** Looks the kind up in a fixed list.

### `version`

- **In plain words:** Gets the version of the library. Use it to log which build you call.

- **Call:**

```c
const char *rm_cubiceos_version(void);
```

- **Inputs:**

This function has no inputs.

- **Result:** `const char *`: a static text such as `0.1.2`. Do not free it.

- **Errors:**

- Cause: It does not fail.

- **Example:**

```c
printf("%s\n", rm_cubiceos_version());
```

```text
0.1.2
```

- **Method:** Returns the version text of the crate.

### `alpha_derivs`

- **In plain words:** Gives the attraction multiplier of an alpha form and its first two temperature derivatives. Use it to check an alpha form alone.

- **Call:**

```c
int32_t rm_cubiceos_alpha_derivs(int32_t form, double f1, double f2, double f3, double tc, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_alpha_derivs_f32(int32_t form, float f1, float f2, float f3, float tc, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `form` | `int32_t` | code | Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman. | 0, 1 or 2. |
| `f1` | `double` | no unit | First form constant (Twu L, Mathias-Copeman c1). | Finite. Not used by form 0. |
| `f2` | `double` | no unit | Second form constant (Twu M, Mathias-Copeman c2). | Finite. Not used by form 0. |
| `f3` | `double` | no unit | Third form constant (Twu N, Mathias-Copeman c3). | Finite. Not used by form 0. |
| `tc` | `double` | K | Critical temperature. | Finite and greater than 0. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Three values in `out`: alpha, d alpha/dT and d2 alpha/dT2.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_alpha_derivs(2, 0.6, 0.1, 0.05, 190.564, 150, out, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2]);
```

```text
0 1.14280262591493 -0.00394847075966776 2.43552875957822e-05
```

### `pure_a_derivs`

- **In plain words:** Gives the attraction term of one component with an alpha form, with its first two temperature derivatives.

- **Call:**

```c
int32_t rm_cubiceos_pure_a_derivs(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_a_derivs_f32(int32_t family, int32_t form, float f1, float f2, float f3, const rm_cubiceos_component_f32 *comp, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | code | Equation family. | A family code of the header. |
| `form` | `int32_t` | code | Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman. | 0, 1 or 2. |
| `f1` | `double` | no unit | First form constant (Twu L, Mathias-Copeman c1). | Finite. Not used by form 0. |
| `f2` | `double` | no unit | Second form constant (Twu M, Mathias-Copeman c2). | Finite. Not used by form 0. |
| `f3` | `double` | no unit | Third form constant (Twu N, Mathias-Copeman c3). | Finite. Not used by form 0. |
| `comp` | `const rm_cubiceos_component *` | see fields | One component: tc, pc and omega. | Not null. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Three values in `out`: a(T) in Pa m6/mol2, da/dT and d2a/dT2.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_pure_a_derivs(RM_CUBICEOS_FAMILY_PR, 1, 0.45, 0.9, 1.2, &c[0], 150, out, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2]);
```

```text
0 0.284576893138006 -0.000939660007829194 4.24072567301762e-06
```

### `pressure_alpha`

- **In plain words:** Gives the pressure of one component at a temperature and molar volume with an alpha form.

- **Call:**

```c
int32_t rm_cubiceos_pressure_alpha(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double v, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pressure_alpha_f32(int32_t family, int32_t form, float f1, float f2, float f3, const rm_cubiceos_component_f32 *comp, float t, float v, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | code | Equation family. | A family code of the header. |
| `form` | `int32_t` | code | Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman. | 0, 1 or 2. |
| `f1` | `double` | no unit | First form constant (Twu L, Mathias-Copeman c1). | Finite. Not used by form 0. |
| `f2` | `double` | no unit | Second form constant (Twu M, Mathias-Copeman c2). | Finite. Not used by form 0. |
| `f3` | `double` | no unit | Third form constant (Twu N, Mathias-Copeman c3). | Finite. Not used by form 0. |
| `comp` | `const rm_cubiceos_component *` | see fields | One component: tc, pc and omega. | Not null. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `v` | `double` | m3/mol | Molar volume. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Pressure in Pa in `out[0]`.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_pressure_alpha(RM_CUBICEOS_FAMILY_SRK, 0, 0, 0, 0, &c[0], 150, 1e-3, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 1030160.76002433
```

### `z_alpha`

- **In plain words:** Gives the compressibility factor of one component with an alpha form.

- **Call:**

```c
int32_t rm_cubiceos_z_alpha(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double p, int32_t phase, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_alpha_f32(int32_t family, int32_t form, float f1, float f2, float f3, const rm_cubiceos_component_f32 *comp, float t, float p, int32_t phase, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | code | Equation family. | A family code of the header. |
| `form` | `int32_t` | code | Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman. | 0, 1 or 2. |
| `f1` | `double` | no unit | First form constant (Twu L, Mathias-Copeman c1). | Finite. Not used by form 0. |
| `f2` | `double` | no unit | Second form constant (Twu M, Mathias-Copeman c2). | Finite. Not used by form 0. |
| `f3` | `double` | no unit | Third form constant (Twu N, Mathias-Copeman c3). | Finite. Not used by form 0. |
| `comp` | `const rm_cubiceos_component *` | see fields | One component: tc, pc and omega. | Not null. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `phase` | `int32_t` | code | Phase choice: 0 liquid, 1 vapor, 2 stable. | 0, 1 or 2. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Compressibility factor in `out[0]`.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out = 0.0;
int32_t code = rm_cubiceos_z_alpha(RM_CUBICEOS_FAMILY_PR, 2, 0.6, 0.1, 0.05, &c[0], 150, 1e6, RM_CUBICEOS_PHASE_STABLE, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.0318723304321626
```

### `ln_phi_alpha`

- **In plain words:** Gives the log fugacity coefficient and the compressibility factor of one component with an alpha form.

- **Call:**

```c
int32_t rm_cubiceos_ln_phi_alpha(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double p, int32_t phase, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ln_phi_alpha_f32(int32_t family, int32_t form, float f1, float f2, float f3, const rm_cubiceos_component_f32 *comp, float t, float p, int32_t phase, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `int32_t` | code | Equation family. | A family code of the header. |
| `form` | `int32_t` | code | Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman. | 0, 1 or 2. |
| `f1` | `double` | no unit | First form constant (Twu L, Mathias-Copeman c1). | Finite. Not used by form 0. |
| `f2` | `double` | no unit | Second form constant (Twu M, Mathias-Copeman c2). | Finite. Not used by form 0. |
| `f3` | `double` | no unit | Third form constant (Twu N, Mathias-Copeman c3). | Finite. Not used by form 0. |
| `comp` | `const rm_cubiceos_component *` | see fields | One component: tc, pc and omega. | Not null. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `phase` | `int32_t` | code | Phase choice: 0 liquid, 1 vapor, 2 stable. | 0, 1 or 2. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Two values in `out`: ln phi and Z.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
double out[2] = {0.0, 0.0};
int32_t code = rm_cubiceos_ln_phi_alpha(RM_CUBICEOS_FAMILY_PR, 1, 0.45, 0.9, 1.2, &c[0], 150, 1e6, RM_CUBICEOS_PHASE_STABLE, out, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 -0.294466611039202 0.03192646738616
```

### `mixture_pressure_alpha`

- **In plain words:** Gives the pressure of a mixture when each component has its own alpha form.

- **Call:**

```c
int32_t rm_cubiceos_mixture_pressure_alpha(const rm_cubiceos_mixture *mixture, const double *forms, size_t forms_len, const double *x, size_t x_len, double t, double v, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_mixture_pressure_alpha_f32(const rm_cubiceos_mixture_f32 *mixture, const float *forms, size_t forms_len, const float *x, size_t x_len, float t, float v, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. |
| `forms` | `const double *` | no unit | Four values per component: form code, f1, f2, f3. | Not null. Length is 4 times the component count. |
| `forms_len` | `size_t` | count | Number of entries of `forms`. | 4 times the component count. |
| `x` | `const double *` | no unit | Mole fractions. | Not null. Finite, nonnegative, positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Equals the component count. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `v` | `double` | m3/mol | Molar volume. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Pressure in Pa in `out[0]`.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double forms[8] = {1, 0.45, 0.9, 1.2, 2, 0.6, 0.1, 0.05};
double out[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_mixture_pressure_alpha(&m, forms, 8, z, 2, 250, 1e-3, out, NULL);
printf("%d %.15g\n", (int)code, out[0]);
```

```text
0 1246201.18096777
```

### `mixture_z_alpha`

- **In plain words:** Gives the compressibility factor of a mixture when each component has its own alpha form.

- **Call:**

```c
int32_t rm_cubiceos_mixture_z_alpha(const rm_cubiceos_mixture *mixture, const double *forms, size_t forms_len, const double *x, size_t x_len, double t, double p, int32_t phase, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_mixture_z_alpha_f32(const rm_cubiceos_mixture_f32 *mixture, const float *forms, size_t forms_len, const float *x, size_t x_len, float t, float p, int32_t phase, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. |
| `forms` | `const double *` | no unit | Four values per component: form code, f1, f2, f3. | Not null. Length is 4 times the component count. |
| `forms_len` | `size_t` | count | Number of entries of `forms`. | 4 times the component count. |
| `x` | `const double *` | no unit | Mole fractions. | Not null. Finite, nonnegative, positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Equals the component count. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `phase` | `int32_t` | code | Phase choice: 0 liquid, 1 vapor, 2 stable. | 0, 1 or 2. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Compressibility factor in `out[0]`.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double forms[8] = {1, 0.45, 0.9, 1.2, 2, 0.6, 0.1, 0.05};
double out[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_mixture_z_alpha(&m, forms, 8, z, 2, 250, 3e6, RM_CUBICEOS_PHASE_STABLE, out, NULL);
printf("%d %.15g\n", (int)code, out[0]);
```

```text
0 0.108026333920043
```

### `mixture_ln_phi_alpha`

- **In plain words:** Gives the log fugacity coefficients of a mixture when each component has its own alpha form.

- **Call:**

```c
int32_t rm_cubiceos_mixture_ln_phi_alpha(const rm_cubiceos_mixture *mixture, const double *forms, size_t forms_len, const double *x, size_t x_len, double t, double p, int32_t phase, double *out, size_t out_len, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_mixture_ln_phi_alpha_f32(const rm_cubiceos_mixture_f32 *mixture, const float *forms, size_t forms_len, const float *x, size_t x_len, float t, float p, int32_t phase, float *out, size_t out_len, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mixture` | `const rm_cubiceos_mixture *` | see fields | Mixture: components, optional kij matrix and family. | Not null. At most 64 components. |
| `forms` | `const double *` | no unit | Four values per component: form code, f1, f2, f3. | Not null. Length is 4 times the component count. |
| `forms_len` | `size_t` | count | Number of entries of `forms`. | 4 times the component count. |
| `x` | `const double *` | no unit | Mole fractions. | Not null. Finite, nonnegative, positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Equals the component count. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `phase` | `int32_t` | code | Phase choice: 0 liquid, 1 vapor, 2 stable. | 0, 1 or 2. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `out_len` | `size_t` | count | Number of entries of `out`. | At least the component count plus 1. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. The ln phi of each component in `out`, then Z in `out[n]`.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double forms[8] = {1, 0.45, 0.9, 1.2, 2, 0.6, 0.1, 0.05};
double out[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_mixture_ln_phi_alpha(&m, forms, 8, z, 2, 250, 3e6, RM_CUBICEOS_PHASE_STABLE, out, 3, NULL);
printf("%d %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2]);
```

```text
0 1.29651437314457 -4.02066730859812 0.108026333920043
```

### `ge_params`

- **In plain words:** Gives the mixture parameters a and b from an excess-Gibbs mixing rule. Method 0 needs no excess energy.

- **Call:**

```c
int32_t rm_cubiceos_ge_params(int32_t method, int32_t family, const rm_cubiceos_component *comps, size_t comps_len, const double *ka, const double *kb, const double *kc, size_t k_len, const double *x, size_t x_len, double t, double ge, const double *ln_gamma, size_t ln_gamma_len, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ge_params_f32(int32_t method, int32_t family, const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *ka, const float *kb, const float *kc, size_t k_len, const float *x, size_t x_len, float t, float ge, const float *ln_gamma, size_t ln_gamma_len, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `method` | `int32_t` | code | Mixing rule: 0 asymmetric van der Waals, 1 Huron-Vidal, 2 Wong-Sandler. | 0, 1 or 2. |
| `family` | `int32_t` | code | Equation family. | A family code of the header. |
| `comps` | `const rm_cubiceos_component *` | see fields | Components. | Not null. At most 64. |
| `comps_len` | `size_t` | count | Number of components. | At most 64. |
| `ka` | `const double *` | no unit | A part of kij = A + B t + C / t, n by n. | Not null. Symmetric, zero diagonal. |
| `kb` | `const double *` | 1/K | B part of kij, n by n. | Not null. Same size as `ka`. |
| `kc` | `const double *` | K | C part of kij, n by n. | Not null. Same size as `ka`. |
| `k_len` | `size_t` | count | Number of entries of each of `ka`, `kb` and `kc`. | n times n. |
| `x` | `const double *` | no unit | Mole fractions. | Not null. Finite, nonnegative, positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Equals the component count. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `ge` | `double` | J/mol | Excess Gibbs energy of the mixture. | Finite. Not used by method 0. |
| `ln_gamma` | `const double *` | no unit | Natural log of the activity coefficients. | Not null. Finite. |
| `ln_gamma_len` | `size_t` | count | Number of entries of `ln_gamma`. | Equals the component count. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. Two values in `out`: a in Pa m6/mol2 and b in m3/mol.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double ka[4] = {0, 0.02, 0.02, 0};
const double kb[4] = {0, 0, 0, 0};
const double kc[4] = {0, 0, 0, 0};
const double lg[2] = {0.1, 0.05};
double out[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_ge_params(1, RM_CUBICEOS_FAMILY_PR, c, 2, ka, kb, kc, 4, z, 2, 250, -150.0, lg, 2, out, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 1.09676170764147 5.41847727488763e-05
```

### `ge_ln_phi`

- **In plain words:** Gives the log fugacity coefficients of a mixture with an excess-Gibbs mixing rule.

- **Call:**

```c
int32_t rm_cubiceos_ge_ln_phi(int32_t method, int32_t family, const rm_cubiceos_component *comps, size_t comps_len, const double *ka, const double *kb, const double *kc, size_t k_len, const double *x, size_t x_len, double t, double p, int32_t phase, double ge, const double *ln_gamma, size_t ln_gamma_len, double *out, size_t out_len, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ge_ln_phi_f32(int32_t method, int32_t family, const rm_cubiceos_component_f32 *comps, size_t comps_len, const float *ka, const float *kb, const float *kc, size_t k_len, const float *x, size_t x_len, float t, float p, int32_t phase, float ge, const float *ln_gamma, size_t ln_gamma_len, float *out, size_t out_len, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `method` | `int32_t` | code | Mixing rule: 0 asymmetric van der Waals, 1 Huron-Vidal, 2 Wong-Sandler. | 0, 1 or 2. |
| `family` | `int32_t` | code | Equation family. | A family code of the header. |
| `comps` | `const rm_cubiceos_component *` | see fields | Components. | Not null. At most 64. |
| `comps_len` | `size_t` | count | Number of components. | At most 64. |
| `ka` | `const double *` | no unit | A part of kij = A + B t + C / t, n by n. | Not null. Symmetric, zero diagonal. |
| `kb` | `const double *` | 1/K | B part of kij, n by n. | Not null. Same size as `ka`. |
| `kc` | `const double *` | K | C part of kij, n by n. | Not null. Same size as `ka`. |
| `k_len` | `size_t` | count | Number of entries of each of `ka`, `kb` and `kc`. | n times n. |
| `x` | `const double *` | no unit | Mole fractions. | Not null. Finite, nonnegative, positive sum. |
| `x_len` | `size_t` | count | Number of entries of `x`. | Equals the component count. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `p` | `double` | Pa | Pressure. | Finite and greater than 0. |
| `phase` | `int32_t` | code | Phase choice: 0 liquid, 1 vapor, 2 stable. | 0, 1 or 2. |
| `ge` | `double` | J/mol | Excess Gibbs energy of the mixture. | Finite. Not used by method 0. |
| `ln_gamma` | `const double *` | no unit | Natural log of the activity coefficients. | Not null. Finite. |
| `ln_gamma_len` | `size_t` | count | Number of entries of `ln_gamma`. | Equals the component count. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `out_len` | `size_t` | count | Number of entries of `out`. | At least the component count plus 1. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. The ln phi of each component in `out`.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double ka[4] = {0, 0.02, 0.02, 0};
const double kb[4] = {0, 0, 0, 0};
const double kc[4] = {0, 0, 0, 0};
const double lg[2] = {0.1, 0.05};
double out[3] = {0.0, 0.0, 0.0};
int32_t code = rm_cubiceos_ge_ln_phi(1, RM_CUBICEOS_FAMILY_PR, c, 2, ka, kb, kc, 4, z, 2, 250, 3e6, RM_CUBICEOS_PHASE_STABLE, -150.0, lg, 2, out, 2, NULL);
printf("%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
0 1.26873808796249 -4.13955940712552
```

### `kij_value`

- **In plain words:** Gives the binary interaction parameter of one pair at a temperature, from kij = A + B t + C / t.

- **Call:**

```c
int32_t rm_cubiceos_kij_value(size_t n, const double *ka, const double *kb, const double *kc, size_t k_len, size_t i, size_t j, double t, double *out, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_kij_value_f32(size_t n, const float *ka, const float *kb, const float *kc, size_t k_len, size_t i, size_t j, float t, float *out, rm_cubiceos_error_detail *detail);
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | count | Matrix size. | Greater than 0, at most 64. |
| `ka` | `const double *` | no unit | A part of kij = A + B t + C / t, n by n. | Not null. Symmetric, zero diagonal. |
| `kb` | `const double *` | 1/K | B part of kij, n by n. | Not null. Same size as `ka`. |
| `kc` | `const double *` | K | C part of kij, n by n. | Not null. Same size as `ka`. |
| `k_len` | `size_t` | count | Number of entries of each of `ka`, `kb` and `kc`. | n times n. |
| `i` | `size_t` | index | Row of the pair. | Less than `n`. |
| `j` | `size_t` | index | Column of the pair. | Less than `n`. |
| `t` | `double` | K | Temperature. | Finite and greater than 0. |
| `out` | `double *` | see Result | Result. | Not null. Written only when the code is 0. |
| `detail` | `rm_cubiceos_error_detail *` | no unit | Caller-owned error detail. | May be null. If not null, written once on every outcome. |

- **Result:** Return value `int32_t`: 0 on success, or an error code. kij in `out[0]`.

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
const double ka[4] = {0, 0.02, 0.02, 0};
const double kb[4] = {0, 0.0001, 0.0001, 0};
const double kc[4] = {0, 1.0, 1.0, 0};
double out = 0.0;
int32_t code = rm_cubiceos_kij_value(2, ka, kb, kc, 4, 0, 1, 250, &out, NULL);
printf("%d %.15g\n", (int)code, out);
```

```text
0 0.049
```

## Errors

Every function returns an `int32_t` code:

- 0 means success. The outputs are written.
- A nonzero code is `kind + 256 * (position + 1)`, where position is the zero-based position of the argument that failed. For example, `pure_a` with `t = -1` returns 769 = 1 + 256 * (2 + 1).
- A code can also be the kind alone, when no argument matches.
- `rm_cubiceos_error_kind(code)` gives the kind. `rm_cubiceos_error_kind_name(code)` gives its name, even for a code with a position. An unknown kind gives `unknown`.
- Outputs are written only when the code is 0.

| Kind | Name | Cause and what to correct |
| --- | --- | --- |
| 0 | `ok` | The call worked. |
| 1 | `invalid_input` | An input is outside its limits. Correct the input named in `detail->field`. |
| 2 | `no_value` | The result does not exist for these inputs. Change the state. |
| 3 | `no_convergence` | The solver did not converge. Try a state away from the critical point. |
| 4 | `null_pointer` | A required pointer is null. Pass valid storage. |
| 5 | `panic` | The library stopped on an internal fault. |
| 6 | `unknown_error` | An unknown kind. |

Pass a `rm_cubiceos_error_detail *detail` to read more. It may be null. It is never a `null_pointer` fault. If it is not null, the call writes it once on every outcome, all zero on success. It has `code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`, `field[32]` and `reason[128]`. `field` is the name of the failed input, such as `tc`. `reason` is a plain text. Both are null-terminated UTF-8. The code gives the C argument that failed, such as `comp`. Use one detail struct for each call in progress. Do not share it with another argument.

Other pointers must be non-null, even for length 0. The first null parameter gives the error. A null `kij` with `kij_len` 0 means no interactions. Returned strings are static. Do not free them. You own all other memory: give valid, aligned storage for the stated lengths. Input, output and work arrays must not overlap. A function keeps no state, so calls with separate outputs can run at the same time on any thread.

## Number types


`_ratio` accepts `rm_ratio { int64_t num; int64_t den; }` for each scalar real input.
A zero denominator is an error. Rounded forms return the same `double` (or result
structure) as the plain call. A ratio that reduces to an integer which `double`
cannot represent, including 2^53 + 1, is an error. Other ratios round once on input.
The exact `ln_phi_shift_ratio` result is an `rm_ratio`; an exact numerator or
denominator that does not fit in `int64_t` is an error. Outputs change only on success.

`_i64` accepts `int64_t` instead of each scalar real input and returns what `_ratio`
returns. It is needed because C silently converts an `int64_t` to `double`, including
integers above 2^53 that lose digits. An `int32_t` can enter `_i64` without loss.
The library allocates no memory for these calls.

For example, these calls print the shown results (0 means success):

```c
float single = 0;
double rounded = 0, integer = 0;
rm_ratio exact = {0, 1};
int32_t code = rm_cubiceos_alpha_f32(2, 0.2f, 1.0f, &single, NULL);
printf("float: %d %.0f\n", (int)code, (double)single);
code = rm_cubiceos_alpha_ratio(2, (rm_ratio){1, 5}, (rm_ratio){1, 1}, &rounded, NULL);
printf("ratio: %d %.0f\n", (int)code, rounded);
code = rm_cubiceos_alpha_i64(2, 0, 1, &integer, NULL);
printf("integer: %d %.0f\n", (int)code, integer);
code = rm_cubiceos_ln_phi_shift_ratio((rm_ratio){0, 1}, (rm_ratio){300, 1},
                                     (rm_ratio){100000, 1}, &exact, NULL);
printf("exact: %d %lld/%lld\n", (int)code, (long long)exact.num, (long long)exact.den);
```

```text
float: 0 1
ratio: 0 1
integer: 0 1
exact: 0 0/1
```

The [number form exceptions](c-number-form-coverage.md) name each indexed function
without these forms and its reason. Input arrays and structures retain the types
of the present binding; the ratio and integer forms for those inputs are absent.
A `-` in [the shared index](number-forms.tsv) never adds a new C form.

- `rm_cubiceos_<function>` uses `double`. The `_f32` form uses `float`.
- Slices are a pointer and a length (`size_t`). Counts and indexes are `size_t`. Family and phase codes are `int32_t`.
- A mixture has at most `RM_CUBICEOS_MAX_COMPONENTS` (64) components.
- Feed fractions are used as `x_i / sum(x)`. Fractions must be nonnegative with a positive sum.
- Only `rm_cubiceos_mixture_params` and `rm_cubiceos_mixture_d2a_dt2` (and their `_f32` forms) take a `work` array. Give at least `RM_CUBICEOS_MIX_WORK * comps_len` (3 per component) entries.

These structs exist in both precisions (add `_f32` for `float` fields). Names have the prefix `rm_cubiceos_`.

| Struct | Fields and meaning |
| --- | --- |
| `component` | `tc` (K), `pc` (Pa), `omega` (no unit) |
| `mixture` | `comps`, `comps_len`, `kij`, `kij_len`, `family` (`int32_t`) |
| `mix_params` | `a` (Pa m⁶/mol²), `b` (m³/mol), `da_dt` (Pa m⁶/(mol² K)) |
| `reduced_values` | `a`, `b`: A and B, no unit |
| `roots` | `count` (`size_t`), `z[3]`: real roots greater than B, ascending; unused entries are zero |
| `flash` | `v` (vapor fraction, NaN for a trivial solution), `z_liquid`, `z_vapor`, `phase` (`int32_t`), `iterations` (`uint32_t`) |

| Code | Values (macros have the prefix `RM_CUBICEOS_`) |
| --- | --- |
| `FAMILY_` | 0 `VAN_DER_WAALS`, 1 `SRK`, 2 `PR`, 3 `PR78` |
| `PHASE_` | 0 `LIQUID`, 1 `VAPOR`, 2 `STABLE` |
| `FLASH_` | 0 `LIQUID`, 1 `VAPOR`, 2 `TWO_PHASE`, 3 `SINGLE` (trivial), -1 `UNKNOWN` |

## Accuracy

The tests of the library compared 23 functions, in f64 and in f32, with reference values from independent routes: 3,153 cases for each type, including 291 error cases. The reference values are 60-digit mpmath numbers that a second route checked at 80 digits. Other routes use numpy and scipy in float64. The error is measured in units of eps times the absolute reference value. Here eps is the smallest relative step of the number type. The largest measured error is for `pressure`: 152,700 units for f64 and 61,890 units for f32. The bound in the tests is 1,049,000 units for f64 and 262,100 units for f32. These are measurements on the test cases. They are not a promise for every input. Near-double roots and ties of Gibbs energy are not in the tests. The C library gives the same bits as the Rust functions in the tests of the repository.

## Prebuilt archives

Prebuilt archives are on the release page: https://github.com/ricemath/ricemath-cubic-eos/releases

Each archive is named `ricemath-cubic-eos-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each archive holds `include/ricemath_cubiceos.h`, the shared and static libraries in `lib/`, and the license files.

Each release has a `SHA256SUMS.txt` file. Download it with the archives. Then run this command:

```sh
sha256sum -c SHA256SUMS.txt
```

### Archives for a fixed processor level

Use the normal archive unless you know your processor level. The other archives are built for a fixed x86-64 level, without fused multiply-add, so the results stay bit-equal to the normal archive. A program stops on a processor below the level of its archive.

| Archive | Targets | Use |
| --- | --- | --- |
| Baseline (recommended) | all 6 targets above | Runs on every processor of its target. |
| x86-64-v3 | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | Needs avx, avx2, bmi1, bmi2, f16c, fma, lzcnt and movbe. Name ends in `-x86-64-v3`. |
| x86-64-v4 | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | Also needs avx512f, avx512bw, avx512cd, avx512dq and avx512vl. Name ends in `-x86-64-v4`. |

On Linux, see the level of your processor with `/lib64/ld-linux-x86-64.so.2 --help`; it lists the levels that it supports.

## Release notes

The C library has no release of its own yet. It is in this repository only, at version 0.1.2.

### 0.1.1, C, 2026-12-13

- Build the C static or shared library from a checkout, with f64 and f32 calculations.
- Read error details for invalid inputs and failed calculations through a caller-owned struct.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cubic-eos/issues).

### `pt_flash_stable`

```c
rm_cubiceos_component c = {190.6, 4.6e6, 0.011};
rm_cubiceos_mixture m = {&c, 1, NULL, 0, RM_CUBICEOS_FAMILY_PR};
double feed = 1.0, liquid = 0.0, vapor = 0.0;
rm_cubiceos_flash f = {0};
int32_t status = rm_cubiceos_pt_flash_stable(&m, &feed, 1, 300.0, 1e5,
    &liquid, &vapor, 1, &f, NULL);
printf("%d %d %.0f %.0f\n", (int)status, (int)f.phase, liquid, vapor);
```

```text
0 3 1 1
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


## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

This section is optional. The plain calls above do not change. Include `ricemath_cubic_eos_uncertain.h` (it includes `ricemath_cubiceos.h`) to give each real input a standard deviation and to get a standard deviation with each result. The release archive holds both headers in `include/`.

### Plain and measured calls side by side

A standard deviation has the unit of its value: K for `t`, Pa for `p`, and no unit for `omega` and `tr`. For a temperature difference, give the standard deviation in K, not in a scale with an offset. Inputs are independent. A standard deviation of 0 means an exact input.

```c
#include "ricemath_cubic_eos_uncertain.h"
#include <stdio.h>

int main(void)
{
    double plain;
    rm_measured omega = {0.2, 0.01};
    rm_measured tr = {0.9, 0.02};
    rm_measured_out measured;
    /* Plain call */
    if (rm_cubiceos_alpha(RM_CUBICEOS_FAMILY_PR, 0.2, 0.9, &plain, NULL) != 0) { return 1; }
    /* Measured call: same arguments, each real one as value and std_dev */
    if (rm_cubiceos_alpha_u(RM_CUBICEOS_FAMILY_PR, omega, tr, &measured, NULL) != 0) { return 1; }
    printf("plain %.9g\nmeasured %.9g +- %.4g note %d\n", plain, measured.value, measured.std_dev, (int)measured.note);
    return 0;
}
```

```text
plain 1.07019019
measured 1.07019019 +- 0.01474 note 0
```

The `value` of a measured result equals the plain result bit for bit.

The file [capi/examples/example_uncertain.c](https://github.com/ricemath/ricemath-cubic-eos/blob/main/capi/examples/example_uncertain.c) goes further and prints these lines.

<!-- expected output of capi/examples/example_uncertain.c -->
```text
alpha plain 1.07019019
alpha measured 1.07019019 +- 0.01474
alpha wide tr near_limit, input 1: 1.07019019 +- 0.4399
alpha bad std_dev status 775 bad_std_dev
z root 0 0.959479118 +- 0.0001617
z root 1 unavailable
z root 2 unavailable
alpha propagate 1.07019019 +- 0.01474 note 0 grad 0.152285 -0.73311
```

### Notes

Check the status and then the `note` of each output, even when the status is 0. Use only valid results. A note of 0 is normal. Otherwise note = kind + 256 * (zero-based input position + 1). Kind 1 is `near_limit`: an input or a corner is within 2 standard deviations of its limit, and the result is valid but less certain. Kind 2 is unavailable: that output is NaN, while the other outputs of the same call stay valid. On an error status the output memory is unchanged. [capi/examples/example_uncertain.c](https://github.com/ricemath/ricemath-cubic-eos/blob/main/capi/examples/example_uncertain.c) shows each case: it prints the named warning or the unavailable reason and uses only valid results.

### Propagation form

The lower-level `rm_cubiceos_<name>_propagate` calls take plain arrays: values, standard deviations, an optional row-major correlation matrix (`NULL` for independent inputs), and write values, standard deviations, an optional gradient and one note per output. Use them to link inputs with a correlation or to read the gradient. The `_propagate_f32` form is the same in `float`.

### Reference of the measured calls

`ricemath_cubic_eos_uncertain.h` also declares `rm_cubiceos_<name>_u` and `rm_cubiceos_<name>_f32_u` for the 19 functions that have a propagation form. Each real input is one `rm_measured` (`value`, `std_dev`) in plain order; a component is `rm_cubiceos_component_u` (`tc`, `pc`, `omega`). The exact arguments (`family`, `form`, `f1`, `f2`, `f3`, `phase`) keep their plain place. Each output is one `rm_measured_out` (`value`, `std_dev`, then `int32_t note`); `detail` stays last. The layouts are frozen: `rm_measured` is two reals, `rm_measured_out` adds the `int32_t note` after them (24 bytes for `double`, 12 for `float`). Always inspect `note`: 0 is normal, else kind + 256 * (zero-based input position + 1); kind 2 means the output is unavailable and its `value` and `std_dev` are NaN. Inputs are independent. Outputs are written only when the code is 0. Types are guarded by `RM_MEASURED_TYPES_DEFINED`, so a second header may define them too.

## Technical notes

This section is for maintainers.

- `capi/` is a thin layer over the Rust crate. It has no formula of its own. It uses stack arrays, no allocation and no state. The header is generated: `python3 -I tools/gen_capi.py` writes it from `capi/src/lib.rs`.
- The 38 named functions include two stability functions that the Rust crate has in its `fugacity` module. Replay of the reference cases covers the named functions except `tangent_plane_distance` and `stability_test`; separate Rust and C checks cover stability.
- Rust helpers such as `Reduced::log_term`, `Reduced::ln_z_minus_b` and `Mixture::count` are not exported. They are helpers, or the C fields give them. `mixture_check` and `reduced` cover construction and reduction.
- Error lookup: look up the core error name in the C parameters first. Otherwise `tc`, `pc`, `omega` belong to `comp` or `mixture`, and `comps`, `kij`, `family` belong to `mixture`. An inner-step `z` or `x` in `pt_flash`, `tangent_plane_distance` or `stability_test` selects the parameter of that name, when present. If no parameter matches, the code is the kind alone.
- `rm_cubiceos_error_detail` has size 208. Offsets: `code` 0, `set` 4, `expected` 8, `found` 16, `index` 24, `expected_value` 32, `found_value` 40, `field` 48, `reason` 80. The numeric fields are valid only for set mask bits: `RM_CUBICEOS_DETAIL_EXPECTED` (1), `FOUND` (2), `INDEX` (4), `EXPECTED_VALUE` (8), `FOUND_VALUE` (16). No core error of this version sets one.
- Std builds catch unwinding panics and return kind 5. The no_std firmware handler loops instead. The only unsafe code is at the C boundary; the Rust core forbids unsafe code.
- For firmware, install the target first, then build a no_std static library as the gate does. The library has its own panic handler that loops. Firmware links one Rust static library only.

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-cubic-eos-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

- The gate builds and runs [capi/examples/example.c](https://github.com/ricemath/ricemath-cubic-eos/blob/main/capi/examples/example.c) with the static and the shared library, and compares its output with the block above. The test `capi/tests/page_examples.rs` builds and runs every example of this page and compares the printed lines.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
