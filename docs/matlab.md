# ricemath.cubiceos, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
For example, an engineer can estimate how much liquid forms when a gas mixture cools in a tank.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

Use this page from MATLAB or Octave. The package name is `ricemath.cubiceos`. It is not in File Exchange or in the Octave package list. You build it from a checkout of this repository.

## Install
- **Supported:** Octave 8.0.0 or newer on Linux, built with the commands below. MATLAB with a C compiler that `mex` can use. The gate does not run MATLAB.
- **You need:** Rust, Python 3, and `mkoctfile` (Octave) or `mex` (MATLAB).
- **Package registries:** none. This package is only in this repository.
- **Import line:** MATLAB and Octave have no import line. Add the folders to the path (see below). Then call `ricemath.cubiceos.<function>(...)`.

### Octave
Run from the repository root, with Rust, Python 3, Octave >= 8.0.0 and `mkoctfile` installed.
These are the C-library and MEX build commands used by `tools/gate.sh`:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cubic-eos-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cubiceos_mex.mex
```

In Octave, add absolute paths so scripts can change their working directory safely:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
run(fullfile(root, 'matlab/examples/example.m'));
```

To make and install a local binary package, continue in Octave:

```octave
addpath(fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_cubiceos_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-cubiceos');
```

`build_pkg(out_dir, mex_file)` returns the absolute path of `ricemath-cubiceos-0.1.2.tar.gz`. `out_dir` must be outside the checkout. The archive holds the wrappers, generated namespace, prebuilt MEX, DESCRIPTION, INDEX and both licences. Building needs Python 3. Installing needs only Octave. The archive fits one OS, architecture and Octave ABI; rebuild for another platform.
Use `pkg('uninstall', '-local', 'ricemath-cubiceos')` to remove the installed package.

### MATLAB
Build the C library with the cargo command above. With a configured MATLAB C compiler, the
Linux static-library command is:

```matlab-build
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_cubic_eos_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_cubiceos_mex');
```

Use the same `addpath` calls as above. Adapt system libraries and archive naming for other
platforms. The gate does not run MATLAB because no MATLAB licence is available. MATLAB `checkcode`
is an owner step (D54); neither this command nor that check is claimed as validated by the gate.
Octave's `build_pkg` and `pkg` are for Octave only.

### What differs between MATLAB and Octave
- Octave builds the MEX file with `mkoctfile`. MATLAB builds it with `mex`.
- Only Octave has `build_pkg` and `pkg install`. MATLAB uses `addpath` only.
- The gate runs Octave. It does not run MATLAB.

## Quick start
This program gets results and then shows an error. The component constants are example inputs, not a property table.

```matlab
% EXAMPLE Typical calls through the MATLAB/Octave C gateway, in SI units.
% Copyright (c) 2026 Kevin J. Rice
comp = struct('tc', 190.564, 'pc', 4.5992e6, 'omega', 0.01142);
a = ricemath.cubiceos.pure_a(2, comp, 300);
fprintf('pure_a %.12g\n', a);
z = ricemath.cubiceos.z_phase(2, 0.2, 0.03, 1);
fprintf('z_phase %.12g\n', z);
k = ricemath.cubiceos.wilson_k(comp, 300, 1e6);
fprintf('wilson_k %.12g\n', k);
v = ricemath.cubiceos.rachford_rice([0.5, 0.5], [2, 0.5]);
fprintf('rachford_rice %.12g\n', v);
shift = ricemath.cubiceos.ln_phi_shift(single(1e-6), 300, 1e5);
fprintf('ln_phi_shift (single) %.12g\n', shift);
[result, err] = ricemath.cubiceos.alpha(2, 0.1, -1);
fprintf('alpha error %.12g %s %s\n', err.status, err.kind_name, err.field);
```

The script is [matlab/examples/example.m](https://github.com/ricemath/ricemath-cubic-eos/blob/main/matlab/examples/example.m). Its printed output is:

<!-- expected output of matlab/examples/example.m -->
```text
pure_a 0.202204636153
z_phase 0.807807927684
wilson_k 33.3902626872
rachford_rice 0.5
ln_phi_shift (single) -4.00907847506e-05
alpha error 769 invalid_input tr
```

## Functions
Prefix each call with `ricemath.cubiceos.`. Click a name to read its section.
Index: [alpha](#alpha), [bubble_pressure](#bubble_pressure), [dew_pressure](#dew_pressure), [functions](#functions), [ln_phi](#ln_phi), [ln_phi_shift](#ln_phi_shift), [m_factor](#m_factor), [mixture_check](#mixture_check), [mixture_d2a_dt2](#mixture_d2a_dt2), [mixture_params](#mixture_params), [omega_a](#omega_a), [omega_b](#omega_b), [phase_compositions](#phase_compositions), [pressure](#pressure), [pt_flash](#pt_flash), [pure_a](#pure_a), [pure_b](#pure_b), [pure_da_dt](#pure_da_dt), [rachford_rice](#rachford_rice), [reduced](#reduced), [residual_enthalpy](#residual_enthalpy), [residual_entropy](#residual_entropy), [residual_gibbs](#residual_gibbs), [saturation_pressure](#saturation_pressure), [saturation_temperature](#saturation_temperature), [saturation_z](#saturation_z), [stability_test](#stability_test), [tangent_plane_distance](#tangent_plane_distance), [translated_volume](#translated_volume), [version](#version), [wilson_bubble_pressure](#wilson_bubble_pressure), [wilson_bubble_temperature](#wilson_bubble_temperature), [wilson_dew_pressure](#wilson_dew_pressure), [wilson_dew_temperature](#wilson_dew_temperature), [wilson_flash](#wilson_flash), [wilson_k](#wilson_k), [wilson_ln_k](#wilson_ln_k), [wilson_pressure](#wilson_pressure), [wilson_vapor_fraction](#wilson_vapor_fraction), [z_phase](#z_phase), [z_roots](#z_roots), [alpha_derivs](#alpha_derivs), [pure_a_derivs](#pure_a_derivs), [pressure_alpha](#pressure_alpha), [z_alpha](#z_alpha), [ln_phi_alpha](#ln_phi_alpha), [mixture_pressure_alpha](#mixture_pressure_alpha), [mixture_z_alpha](#mixture_z_alpha), [mixture_ln_phi_alpha](#mixture_ln_phi_alpha), [ge_params](#ge_params), [ge_ln_phi](#ge_ln_phi), [kij_value](#kij_value), [ph_flash](#ph_flash), [ps_flash](#ps_flash), [critical_point](#critical_point), [critical_point_from](#critical_point_from), [phase_envelope](#phase_envelope), [phase_envelope_with_options](#phase_envelope_with_options), [full_phase_envelope](#full_phase_envelope)
Not in this language: abs, acos, cbrt, components, cos, count, deltas, exp, family, from_f64, is_finite, kij, ln, ln_1p, ln_z_minus_b, log_term, mul_add, new, sqrt, to_f64, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel.

### `alpha`
- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:** `ricemath.cubiceos.alpha(family, omega, tr)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `omega` | real scalar (double or single) | 1 | finite acentric factor in [-1, 3]. | finite acentric factor in [-1, 3]. |
| `tr` | real scalar (double or single) | 1 | finite temperature ratio T/Tc > 0 | finite temperature ratio T/Tc > 0; its root factor must be positive. |
- **Result:** Multiplier (1). Meaning: The dimensionless attraction multiplier.
- **Errors:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:**
  ```matlab
  [result, err] = ricemath.cubiceos.alpha(2, 0.1, -1);
  fprintf('%.12g %s %s\n', err.status, err.kind_name, err.field);
  ```
  Printed result:
  ```text
  769 invalid_input tr
  ```
- **Method:** Squares the temperature root factor.
### `bubble_pressure`
- **In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** `ricemath.cubiceos.bubble_pressure(mixture, x, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
- **Result:** `y` vapor fractions, `out` pressure (Pa). Meaning: Pressure in Pa and the normalized new-phase composition in y.
- **Errors:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.
### `dew_pressure`
- **In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** `ricemath.cubiceos.dew_pressure(mixture, y, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `y` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
- **Result:** `x` liquid fractions, `out` pressure (Pa). Meaning: Pressure in Pa and the normalized new-phase composition in x.
- **Errors:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.
### `functions`
- **In plain words:** Lists the names of the functions in the package.

- **Call:** `ricemath.cubiceos.functions()`
- **Inputs:** none.
- **Result:** Cell array of gateway names.
- **Errors:** This call has no C error. A wrong argument count or class throws a MATLAB error.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Reads a stored value from the gateway.
### `ln_phi`
- **In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

- **Call:** `ricemath.cubiceos.ln_phi(mixture, x, t, p, z)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
| `z` | real vector, n elements | 1 | finite compressibility factor > 0 and > B at this state. | finite compressibility factor > 0 and > B at this state. |
- **Result:** ln φ vector (1). Meaning: Writes n dimensionless natural logarithms of fugacity coefficients.
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.
### `ln_phi_shift`
- **In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

- **Call:** `ricemath.cubiceos.ln_phi_shift(c, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real vector, n elements | m³/mol | finite component shift | finite component shift; either sign. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** ln φ correction (1). Meaning: An additive dimensionless correction to ln phi.
- **Errors:** An input breaks a stated rule or the result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:**
  ```matlab
  fprintf('%.12g\n', ricemath.cubiceos.ln_phi_shift(single(1e-6), 300, 1e5));
  ```
  Printed result:
  ```text
  -4.00907847506e-05
  ```
- **Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.
### `m_factor`
- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:** `ricemath.cubiceos.m_factor(family, omega)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `omega` | real scalar (double or single) | 1 | finite acentric factor in [-1, 3]. | finite acentric factor in [-1, 3]. |
- **Result:** Factor (1). Meaning: The dimensionless factor m.
- **Errors:** Omega is nonfinite or outside [-1, 3]. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.
### `mixture_check`
- **In plain words:** Checks that a mixture is valid before you use it.

- **Call:** `ricemath.cubiceos.mixture_check(mixture)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
- **Result:** Empty array on success.
- **Errors:** This call has no C error. A wrong argument count or class throws a MATLAB error.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Reads a stored value from the gateway.
### `mixture_d2a_dt2`
- **In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

- **Call:** `ricemath.cubiceos.mixture_d2a_dt2(mixture, x, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
- **Result:** d²a/dT² (a/K²). Meaning: The second derivative of a in Pa m⁶/(mol² K²).
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Differentiates the one-fluid attraction sum twice at fixed composition.
### `mixture_params`
- **In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

- **Call:** `ricemath.cubiceos.mixture_params(mixture, x, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
- **Result:** `a`, `b`, `da_dt`. Meaning: MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.
### `omega_a`
- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:** `ricemath.cubiceos.omega_a(family)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
- **Result:** Constant (1). Meaning: The dimensionless attraction constant.
- **Errors:** It has no error return. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Selects the family constant and rounds it to the chosen precision.
### `omega_b`
- **In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

- **Call:** `ricemath.cubiceos.omega_b(family)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
- **Result:** Constant (1). Meaning: The dimensionless co-volume constant.
- **Errors:** It has no error return. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Selects the family constant and rounds it to the chosen precision.
### `phase_compositions`
- **In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

- **Call:** `ricemath.cubiceos.phase_compositions(z, k, v)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | real vector, n elements | 1 or mol | feed composition with one or more finite entries >= 0 and a finite sum > 0. | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | real vector, n elements | 1 | exactly one finite K value > 0 per feed entry. | exactly one finite K value > 0 per feed entry. |
| `v` | real scalar (double or single) | 1 | finite vapor fraction | finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, |
- **Result:** `x`, `y` liquid/vapor fractions. Meaning: Writes liquid x and vapor y; with a balance root, each phase sums to one.
- **Errors:** An input breaks a stated rule or an output value is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Uses the component amount balance and multiplies liquid fractions by K.
### `pressure`
- **In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

- **Call:** `ricemath.cubiceos.pressure(mixture, x, t, v)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `v` | real scalar (double or single) | m³/mol | finite volume > 0 and > the computed co-volume b. | finite volume > 0 and > the computed co-volume b. |
- **Result:** Pressure (Pa). Meaning: Pressure in Pa; the returned finite value can be negative.
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Evaluates the chosen cubic pressure model without volume translation.
### `pt_flash`
- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

- **Call:** `ricemath.cubiceos.pt_flash(mixture, z, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `z` | real vector, n elements | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** `x`, `y`, `out` flash struct. Meaning: Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.
- **Errors:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.
### `pure_a`
- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:** `ricemath.cubiceos.pure_a(family, comp, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `t` | real scalar (double or single) | K | finite temperature > 0. The root factor must be positive. | finite temperature > 0. The root factor must be positive. |
- **Result:** a. Meaning: Attraction a in Pa m⁶/mol².
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:**
  ```matlab
  comp = struct('tc', 190.564, 'pc', 4.5992e6, 'omega', 0.01142);
  fprintf('%.12g\n', ricemath.cubiceos.pure_a(2, comp, 300));
  ```
  Printed result:
  ```text
  0.202204636153
  ```
- **Method:** Scales the critical attraction parameter by alpha.
### `pure_b`
- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:** `ricemath.cubiceos.pure_b(family, comp)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
- **Result:** b. Meaning: Co-volume b in m³/mol.
- **Errors:** A component field breaks a stated rule or the result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Scales the critical molar volume by the family constant.
### `pure_da_dt`
- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:** `ricemath.cubiceos.pure_da_dt(family, comp, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `t` | real scalar (double or single) | K | finite temperature > 0. The root factor must be positive. | finite temperature > 0. The root factor must be positive. |
- **Result:** da/dT. Meaning: The derivative da/dT in Pa m⁶/(mol² K).
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Differentiates the attraction rule analytically.
### `rachford_rice`
- **In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

- **Call:** `ricemath.cubiceos.rachford_rice(z, k)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | real vector, n elements | 1 or mol | feed composition with one or more finite entries >= 0 and a finite sum > 0. | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | real vector, n elements | 1 | exactly one finite K value > 0 per feed entry. | exactly one finite K value > 0 per feed entry. |
- **Result:** Unconstrained vapor fraction (1). Meaning: A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.
- **Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:**
  ```matlab
  fprintf('%.12g\n', ricemath.cubiceos.rachford_rice([0.5, 0.5], [2, 0.5]));
  ```
  Printed result:
  ```text
  0.5
  ```
- **Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.
### `reduced`
- **In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

- **Call:** `ricemath.cubiceos.reduced(params, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `params` | struct, scalar | no unit | Parameters with fields a, b, da_dt. | Parameters with fields a, b, da_dt. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** `a`, `b` (dimensionless A, B). Meaning: Reduced with dimensionless A and B.
- **Errors:** It has no checks or error return; bad inputs or overflow can give nonfinite values. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Scales a and b with temperature, pressure and the gas constant.
### `residual_enthalpy`
- **In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

- **Call:** `ricemath.cubiceos.residual_enthalpy(mixture, x, t, p, z)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
| `z` | real vector, n elements | 1 | finite compressibility factor > 0 and > B at this state. | finite compressibility factor > 0 and > B at this state. |
- **Result:** Enthalpy (J/mol). Meaning: Residual enthalpy in J/mol.
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Combines the cubic residual-property terms with stable logarithms.
### `residual_entropy`
- **In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

- **Call:** `ricemath.cubiceos.residual_entropy(mixture, x, t, p, z)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
| `z` | real vector, n elements | 1 | finite compressibility factor > 0 and > B at this state. | finite compressibility factor > 0 and > B at this state. |
- **Result:** Entropy (J/(mol K)). Meaning: Residual entropy in J/(mol K).
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Combines the cubic residual-property terms with stable logarithms.
### `residual_gibbs`
- **In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

- **Call:** `ricemath.cubiceos.residual_gibbs(mixture, x, t, p, z)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
| `z` | real vector, n elements | 1 | finite compressibility factor > 0 and > B at this state. | finite compressibility factor > 0 and > B at this state. |
- **Result:** Gibbs energy (J/mol). Meaning: Residual Gibbs energy in J/mol.
- **Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Combines the cubic residual-property terms with stable logarithms.
### `saturation_pressure`
- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:** `ricemath.cubiceos.saturation_pressure(family, comp, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `t` | real scalar (double or single) | K | finite temperature > 0 and < tc. | finite temperature > 0 and < tc. |
- **Result:** Pressure (Pa). Meaning: Saturation pressure in Pa.
- **Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.
### `saturation_temperature`
- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:** `ricemath.cubiceos.saturation_temperature(family, comp, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `p` | real scalar (double or single) | Pa | finite pressure > 0 and < pc. | finite pressure > 0 and < pc. |
- **Result:** Temperature (K). Meaning: Saturation temperature in K.
- **Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.
### `saturation_z`
- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:** `ricemath.cubiceos.saturation_z(family, comp, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `t` | real scalar (double or single) | K | finite temperature > 0 and < tc. | finite temperature > 0 and < tc. |
- **Result:** Row vector `[z_liquid, z_vapor]` (1). Meaning: Two dimensionless Z values in liquid, vapor order.
- **Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Solves saturation pressure, then selects the smallest and largest roots.
### `stability_test`
- **In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

- **Call:** `ricemath.cubiceos.stability_test(mixture, z, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `z` | real vector, n elements | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** `out` trial fractions, `tm` distance (1). Meaning: The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.
- **Errors:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.
### `tangent_plane_distance`
- **In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

- **Call:** `ricemath.cubiceos.tangent_plane_distance(mixture, z, w, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct, scalar | no unit | Mixture with fields comps, kij, family. | Mixture with fields comps, kij, family. |
| `z` | real vector, n elements | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `w` | real vector, n elements | 1 or mol | trial composition with n finite entries >= 0 and a finite sum > 0. | trial composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** Distance (1). Meaning: A dimensionless tangent-plane distance. Zero trial fractions contribute zero.
- **Errors:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Compares the feed and trial using stable-root log fugacity coefficients.
### `translated_volume`
- **In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

- **Call:** `ricemath.cubiceos.translated_volume(x, c, v)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector, n elements | 1 or mol | finite amounts >= 0, with a finite sum > 0. | finite amounts >= 0, with a finite sum > 0. |
| `c` | real vector, n elements | m³/mol | one finite shift per entry of x | one finite shift per entry of x; either sign. |
| `v` | real scalar (double or single) | m³/mol | finite unshifted volume | finite unshifted volume; either sign. |
- **Result:** Shifted volume (m³/mol). Meaning: The shifted molar volume in m³/mol; it can be zero or negative.
- **Errors:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Subtracts the composition-weighted shift from v.
### `version`
- **In plain words:** Tells you which version of the library the package uses.

- **Call:** `ricemath.cubiceos.version()`
- **Inputs:** none.
- **Result:** Version string.
- **Errors:** This call has no C error. A wrong argument count or class throws a MATLAB error.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Reads a stored value from the gateway.
### `wilson_bubble_pressure`
- **In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `ricemath.cubiceos.wilson_bubble_pressure(comps, x, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | struct, scalar | components | a nonempty slice | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. Components with fields tc, pc, omega (equal-length vectors). |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
- **Result:** Pressure (Pa). Meaning: The estimated bubble pressure in Pa.
- **Errors:** An input breaks a stated rule, no finite result exists. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Combines pure Wilson pressures with composition weights.
### `wilson_bubble_temperature`
- **In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `ricemath.cubiceos.wilson_bubble_temperature(comps, x, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | struct, scalar | components | a nonempty slice | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. Components with fields tc, pc, omega (equal-length vectors). |
| `x` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** Temperature (K). Meaning: The estimated bubble temperature in K.
- **Errors:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.
### `wilson_dew_pressure`
- **In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `ricemath.cubiceos.wilson_dew_pressure(comps, y, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | struct, scalar | components | a nonempty slice | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. Components with fields tc, pc, omega (equal-length vectors). |
| `y` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
- **Result:** Pressure (Pa). Meaning: The estimated dew pressure in Pa.
- **Errors:** An input breaks a stated rule, no finite result exists. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Combines pure Wilson pressures with composition weights.
### `wilson_dew_temperature`
- **In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `ricemath.cubiceos.wilson_dew_temperature(comps, y, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | struct, scalar | components | a nonempty slice | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. Components with fields tc, pc, omega (equal-length vectors). |
| `y` | real vector, n elements | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** Temperature (K). Meaning: The estimated dew temperature in K.
- **Errors:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.
### `wilson_flash`
- **In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

- **Call:** `ricemath.cubiceos.wilson_flash(comps, z, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | struct, scalar | components | a nonempty slice | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. Components with fields tc, pc, omega (equal-length vectors). |
| `z` | real vector, n elements | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** `k`, `x`, `y`, `out` vapor fraction. Meaning: A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].
- **Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.
### `wilson_k`
- **In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

- **Call:** `ricemath.cubiceos.wilson_k(comp, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** K ratio (1). Meaning: A dimensionless K estimate.
- **Errors:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:**
  ```matlab
  comp = struct('tc', 190.564, 'pc', 4.5992e6, 'omega', 0.01142);
  fprintf('%.12g\n', ricemath.cubiceos.wilson_k(comp, 300, 1e6));
  ```
  Printed result:
  ```text
  33.3902626872
  ```
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.
### `wilson_ln_k`
- **In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

- **Call:** `ricemath.cubiceos.wilson_ln_k(comp, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** ln K (1). Meaning: The dimensionless natural logarithm of the K estimate.
- **Errors:** A component or state input breaks a stated rule or the result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.
### `wilson_pressure`
- **In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

- **Call:** `ricemath.cubiceos.wilson_pressure(comp, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comp` | struct, scalar | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3] | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. Component with fields tc, pc, omega (real scalars). |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
- **Result:** Pressure (Pa). Meaning: An estimated vapor pressure in Pa.
- **Errors:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.
### `wilson_vapor_fraction`
- **In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

- **Call:** `ricemath.cubiceos.wilson_vapor_fraction(comps, z, t, p)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | struct, scalar | components | a nonempty slice | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. Components with fields tc, pc, omega (equal-length vectors). |
| `z` | real vector, n elements | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | real scalar (double or single) | K | finite temperature > 0. | finite temperature > 0. |
| `p` | real scalar (double or single) | Pa | finite pressure > 0. | finite pressure > 0. |
- **Result:** `k` ratios, `out` vapor fraction. Meaning: A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].
- **Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input, or `ricemath:cubiceos:no_convergence` when the solver does not converge. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance.
### `z_phase`
- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:** `ricemath.cubiceos.z_phase(family, a, b, phase)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `a` | real scalar (double or single) | 1 | finite reduced attraction A >= 0. | finite reduced attraction A >= 0. |
| `b` | real scalar (double or single) | 1 | finite reduced co-volume B > 0. | finite reduced co-volume B > 0. |
| `phase` | double or single scalar | no unit | Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy | Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie. Phase choice: 0 liquid, 1 vapor, 2 stable. |
- **Result:** Selected Z (1). Meaning: One dimensionless compressibility factor Z > B.
- **Errors:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:**
  ```matlab
  fprintf('%.12g\n', ricemath.cubiceos.z_phase(2, 0.2, 0.03, 1));
  ```
  Printed result:
  ```text
  0.807807927684
  ```
- **Method:** Selects from z_roots by size or residual Gibbs energy.
### `z_roots`
- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:** `ricemath.cubiceos.z_roots(family, a, b)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | double or single scalar | no unit | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `a` | real scalar (double or single) | 1 | finite reduced attraction A >= 0. | finite reduced attraction A >= 0. |
| `b` | real scalar (double or single) | 1 | finite reduced co-volume B > 0. | finite reduced co-volume B > 0. |
- **Result:** `count`, `z` (ascending roots > B). Meaning: Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.
- **Errors:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `alpha_derivs`
- **In plain words:** Gives the attraction multiplier of an alpha form and its first two temperature derivatives. Use it to check an alpha form alone.

- **Call:** `ricemath.cubiceos.alpha_derivs(form, f1, f2, f3, tc, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `form` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#alpha_derivs). | Same limits as the C argument. |
| `f1` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#alpha_derivs). | Same limits as the C argument. |
| `f2` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#alpha_derivs). | Same limits as the C argument. |
| `f3` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#alpha_derivs). | Same limits as the C argument. |
| `tc` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#alpha_derivs). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#alpha_derivs). | Same limits as the C argument. |
- **Result:** Three values: alpha, d alpha/dT and d2 alpha/dT2.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `pure_a_derivs`
- **In plain words:** Gives the attraction term of one component with an alpha form, with its first two temperature derivatives.

- **Call:** `ricemath.cubiceos.pure_a_derivs(family, form, f1, f2, f3, comp, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pure_a_derivs). | Same limits as the C argument. |
| `form` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pure_a_derivs). | Same limits as the C argument. |
| `f1` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pure_a_derivs). | Same limits as the C argument. |
| `f2` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pure_a_derivs). | Same limits as the C argument. |
| `f3` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pure_a_derivs). | Same limits as the C argument. |
| `comp` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pure_a_derivs). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pure_a_derivs). | Same limits as the C argument. |
- **Result:** Three values: a, da/dT and d2a/dT2.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `pressure_alpha`
- **In plain words:** Gives the pressure of one component at a temperature and molar volume with an alpha form.

- **Call:** `ricemath.cubiceos.pressure_alpha(family, form, f1, f2, f3, comp, t, v)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
| `form` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
| `f1` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
| `f2` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
| `f3` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
| `comp` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
| `v` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#pressure_alpha). | Same limits as the C argument. |
- **Result:** Pressure in Pa.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `z_alpha`
- **In plain words:** Gives the compressibility factor of one component with an alpha form.

- **Call:** `ricemath.cubiceos.z_alpha(family, form, f1, f2, f3, comp, t, p, phase)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `form` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `f1` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `f2` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `f3` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `comp` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `p` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
| `phase` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#z_alpha). | Same limits as the C argument. |
- **Result:** Compressibility factor Z (1).
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `ln_phi_alpha`
- **In plain words:** Gives the log fugacity coefficient and the compressibility factor of one component with an alpha form.

- **Call:** `ricemath.cubiceos.ln_phi_alpha(family, form, f1, f2, f3, comp, t, p, phase)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `form` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `f1` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `f2` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `f3` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `comp` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `p` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
| `phase` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ln_phi_alpha). | Same limits as the C argument. |
- **Result:** Two values: ln phi and Z.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `mixture_pressure_alpha`
- **In plain words:** Gives the pressure of a mixture when each component has its own alpha form.

- **Call:** `ricemath.cubiceos.mixture_pressure_alpha(mixture, forms, x, t, v)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_pressure_alpha). | Same limits as the C argument. |
| `forms` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_pressure_alpha). | Same limits as the C argument. |
| `x` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_pressure_alpha). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_pressure_alpha). | Same limits as the C argument. |
| `v` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_pressure_alpha). | Same limits as the C argument. |
- **Result:** Pressure in Pa.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `mixture_z_alpha`
- **In plain words:** Gives the compressibility factor of a mixture when each component has its own alpha form.

- **Call:** `ricemath.cubiceos.mixture_z_alpha(mixture, forms, x, t, p, phase)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_z_alpha). | Same limits as the C argument. |
| `forms` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_z_alpha). | Same limits as the C argument. |
| `x` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_z_alpha). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_z_alpha). | Same limits as the C argument. |
| `p` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_z_alpha). | Same limits as the C argument. |
| `phase` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_z_alpha). | Same limits as the C argument. |
- **Result:** Compressibility factor Z (1).
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `mixture_ln_phi_alpha`
- **In plain words:** Gives the log fugacity coefficients of a mixture when each component has its own alpha form.

- **Call:** `ricemath.cubiceos.mixture_ln_phi_alpha(mixture, forms, x, t, p, phase)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_ln_phi_alpha). | Same limits as the C argument. |
| `forms` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_ln_phi_alpha). | Same limits as the C argument. |
| `x` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_ln_phi_alpha). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_ln_phi_alpha). | Same limits as the C argument. |
| `p` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_ln_phi_alpha). | Same limits as the C argument. |
| `phase` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#mixture_ln_phi_alpha). | Same limits as the C argument. |
- **Result:** Log fugacity coefficients, one per component.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `ge_params`
- **In plain words:** Gives the mixture parameters a and b from an excess-Gibbs mixing rule. Method 0 needs no excess energy.

- **Call:** `ricemath.cubiceos.ge_params(method, family, comps, ka, kb, kc, x, t, ge, ln_gamma)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `family` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `comps` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `ka` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `kb` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `kc` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `x` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `ge` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
| `ln_gamma` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_params). | Same limits as the C argument. |
- **Result:** Mixture parameters a and b.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `ge_ln_phi`
- **In plain words:** Gives the log fugacity coefficients of a mixture with an excess-Gibbs mixing rule.

- **Call:** `ricemath.cubiceos.ge_ln_phi(method, family, comps, ka, kb, kc, x, t, p, phase, ge, ln_gamma)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `family` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `comps` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `ka` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `kb` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `kc` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `x` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `p` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `phase` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `ge` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
| `ln_gamma` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#ge_ln_phi). | Same limits as the C argument. |
- **Result:** Log fugacity coefficients, one per component.
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.
### `kij_value`
- **In plain words:** Gives the binary interaction parameter of one pair at a temperature, from kij = A + B t + C / t.

- **Call:** `ricemath.cubiceos.kij_value(ka, kb, kc, t)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ka` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#kij_value). | Same limits as the C argument. |
| `kb` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#kij_value). | Same limits as the C argument. |
| `kc` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#kij_value). | Same limits as the C argument. |
| `t` | see the C page | see the C page | Same meaning as the C argument of this name in [c-api.md](c-api.md#kij_value). | Same limits as the C argument. |
- **Result:** The binary interaction parameter kij (1).
- **Errors:** An input breaks a stated rule or a computed result is not finite. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. Correct the input that the error names. With two outputs, read `err.kind_name` and `err.field`.
- **Example:** No printed result is recorded for this function yet. Use the call form above.
- **Method:** Calls the C function of the same name through the gateway.

## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

This section is optional. The plain calls above do not change. A plain call gives the same result type, result bits, errors and speed as before, and it needs no new argument or dependency.

Use the same function names to give an input a standard deviation. Write the input as a scalar struct with the fields `value` and `std_dev`. You can mix structs and plain numbers in one call, in the plain argument order. A plain number is exact (standard deviation 0). The binding looks at a struct only after the plain path finds an argument that is not a number. The functions with this feature are `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`, `z_roots`, `z_phase`, `alpha_derivs`, `pure_a_derivs`, `pressure_alpha`, `z_alpha`, `ln_phi_alpha`, `ln_phi_shift`, `wilson_k`, `wilson_ln_k`, `wilson_pressure`, `saturation_pressure`, `saturation_z` and `saturation_temperature`. The measured inputs must be scalars. A struct array gives an `invalid_input` error that names the scalar struct. Family, form, phase and the form coefficients `f1`, `f2`, `f3` are exact and cannot carry a deviation.

### Plain and measured calls side by side

```matlab
methane = struct('tc', 190.564, 'pc', 4.5992e6, 'omega', 0.01142);

% Plain call: a number
plain = ricemath.cubiceos.pure_a(2, methane, 250);

% Measured call: same name and argument order. tc and t are structs; pc and omega stay exact.
measured = struct('tc', struct('value', 190.564, 'std_dev', 0.5), ...
                  'pc', 4.5992e6, 'omega', 0.01142);
r = ricemath.cubiceos.pure_a(2, measured, struct('value', 250, 'std_dev', 2));
printf('%.6f +/- %.6f\n', r.value, r.std_dev);
disp(r.gradient);
```

The nominal `value` has the same bits as the plain result. The result struct also has `std_dev` and `gradient`. For a function with more than one output (`z_roots`, `alpha_derivs`, `pure_a_derivs`, `ln_phi_alpha`, `saturation_z`), `value` and `std_dev` are row vectors with one entry for each output, and `gradient` has one row for each output. Each column of `gradient` is one input in the plain argument order (for a component: `tc`, `pc`, `omega`, then the other inputs). The fields `inputs` (the column names), `note` and `unavailable` complete the result.

### Independence

The library treats the inputs as independent. The variance is the sum of the squares of the gradient entries times the deviations. An exact input adds zero. A temperature deviation is a difference in the unit of the input. MATLAB cannot tell a RiceMath `Uncertain` handle that you stored as a plain double from any other number. Such a value is exact here, and the correlations are lost. Use structs.

### Correlated inputs

If the inputs are correlated, use the gradient `g`, the deviations `u` and the full correlation matrix `r`. The variance is the sum over all `i` and `j` of `g(i) * g(j) * u(i) * u(j) * r(i, j)`. With correlation 0.5 between `tc` and `t` (inputs 1 and 4):

```matlab
g = r.gradient;
u = [0.5, 0, 0, 2];
rho = eye(4);
rho(1, 4) = 0.5;
rho(4, 1) = 0.5;
variance = (g .* u) * rho * (g .* u)';
printf('%.6f\n', sqrt(variance));
```

### Limits, corners and jumps

- A negative, infinite or NaN `std_dev` throws the error `ricemath:cubiceos:bad_std_dev`, and the message names `std_dev`.
- A nominal value out of range throws the same error as a plain call.
- If the interval of two standard deviations leaves the range of a valid input, the call gives the full result and issues a warning with the identifier `ricemath:cubiceos:near_limit`. The message names the input.
- Near a formula switch with a small step, the call compares the nearby side combinations. It gives the `near_limit` warning and a larger `std_dev`.
- Near a formula switch with a large step (a jump), the affected output is `NaN` and `unavailable` gives the reason for it. If no output is available, the call throws the error `ricemath:cubiceos:unavailable`.

## Errors
Flash `out` contains `v`, `z_liquid`, `z_vapor`, `phase`, `iterations`. Flash phases are
0 liquid, 1 vapor, 2 two phase, 3 trivial single phase; `v` is NaN for a trivial solution.
`z_roots.z` holds only the `count` valid roots. Saturation and bubble/dew calculations can fail
to converge, particularly near critical conditions. Buffer allocation and C lengths are handled
by the gateway; MATLAB callers do not supply work or output buffers.

One output (`out = ...`) throws on a C error. Two outputs (`[out, err] = ...`) return `out = []`
and an error struct on a C error; on success `err = []`. Errors from malformed shapes, enum codes
or argument types still throw even with two outputs. Missing struct fields follow the host's
field-access error behavior. The numeric functions use identifiers
`ricemath:cubiceos:invalid_input`, `ricemath:cubiceos:no_value`,
`ricemath:cubiceos:no_convergence`, `ricemath:cubiceos:null_pointer`,
`ricemath:cubiceos:panic`, `ricemath:cubiceos:unknown_error`.

The error struct has `status`, `kind_name`, `field`, `reason`, `message`, plus only those optional
numeric detail fields the C set mask marks valid: `expected`, `found`, `index`, `expected_value`,
`found_value`. `status` preserves `kind + 256 * (position + 1)` with a zero-based C argument
position, or kind alone. `field` preserves the core name. Each call owns its error detail;
there is no shared last-error state. C helpers `rm_cubiceos_error_kind` and
`rm_cubiceos_error_kind_name` are used internally; they have no separate MATLAB wrappers.
`version()` and `functions()` are single-output queries.

How to catch an error:

```matlab
try
    ricemath.cubiceos.alpha(2, 0.1, -1);
catch err
    disp(err.identifier);
end
```

## Number types
Each numeric C export shown also has an
`_f32` export; MATLAB uses the same function name for both precisions. Full real numeric inputs
become `double` unless any numeric input (including an unpacked struct field) is `single`, which
selects f32 and converts all numeric inputs to `single`. Complex and sparse arrays are rejected.
Elementwise functions broadcast singleton dimensions. Mixture and vector functions take vectors
and scalar state inputs, and return vector buffers as columns. They support at most 64 components.

`comp` has fields `tc`, `pc`, `omega`. `comps` has those fields as equal-length vectors.
`mixture` has `comps`, `kij`, `family`; `kij` is an empty vector for zero interactions or a flattened
row-major symmetric n by n array with zero diagonal. `params` has `a`, `b`, `da_dt`.
Fractions are normalized by their sum. SI units: `t`, `tc` in K; `p`, `pc` in Pa;
`v`, `c` in m³/mol; `a` in Pa m⁶/mol²; `b` in m³/mol; `da_dt` in a/K.
Reduced `a`, `b` mean dimensionless A, B. `z` means a compressibility factor for residual
and fugacity calls, and feed composition for flash and stability calls. `k` means K ratios.
Family codes: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. Phase codes: 0 liquid, 1 vapor, 2 stable.

## Accuracy
Every result comes from the same Rust core through the C library, also in single precision. The tests compare each result bit for bit with the Rust result for both precisions. The largest difference is zero bits. The printed examples use `%.12g` and do not show every bit. Convert inputs to `single` before the call for single-precision work. Converting a double result later does not give single-precision arithmetic.

### `ph_flash`
- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

- **Call:** `ricemath.cubiceos.ph_flash(mixture, z, coefficients, reference, p, target, t_min, t_max)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct | no unit | Mixture: `comps.tc`, `comps.pc`, `comps.omega`, `kij` and `family`. | a checked Mixture. |
| `z` | real vector | 1 or mol | Feed amounts, n entries. | finite entries >= 0 with a finite sum > 0. |
| `coefficients` | real vector | J/(mol K^(k+1)) | Ideal-gas heat capacity polynomial: the same number of values for each component, row after row. | finite; a multiple of n entries. |
| `reference` | real vector | K, Pa, J/mol, J/(mol K) | Four values for each component: `t_ref`, `p_ref`, `h_ref`, `s_ref`. | 4 * n entries; `t_ref` and `p_ref` greater than 0. |
| `p` | real scalar | Pa | Pressure. | finite and > 0. |
| `target` | real scalar | J/mol | Molar enthalpy to match. | finite. |
| `t_min` | real scalar | K | Lower search limit. | finite and > 0. |
| `t_max` | real scalar | K | Upper search limit. | finite and > t_min. |
- **Result:** A struct with `t` (K), `v`, `z_liquid`, `z_vapor`, `phase`, `iterations` and the composition columns `x` and `y`.
- **It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. With `[result, err]`, `result` is empty and `err` holds the C status and detail.
- **Example:**
  ```matlab
  c = struct('tc', [190.56 425.125], 'pc', [4.5992e6 3.796e6], 'omega', [0.0114 0.201]);
  m = struct('comps', c, 'kij', [], 'family', 2);
  z = [0.4 0.6];
  cp = [30 0.01 1e-5 35 0.01 1e-5];
  ref = [300 1e5 0 0 300 1e5 100 1];
  r = ricemath.cubiceos.ph_flash(m, z, cp, ref, 1e6, -4000, 250, 350);
  fprintf('%.2f %.4f %d\n', r.t, r.v, r.phase);
  ```
  Printed result:
  ```text
  320.29 0.7904 2
  ```
- **Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### `ps_flash`
- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

- **Call:** `ricemath.cubiceos.ps_flash(mixture, z, coefficients, reference, p, target, t_min, t_max)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct | no unit | Mixture: `comps.tc`, `comps.pc`, `comps.omega`, `kij` and `family`. | a checked Mixture. |
| `z` | real vector | 1 or mol | Feed amounts, n entries. | finite entries >= 0 with a finite sum > 0. |
| `coefficients` | real vector | J/(mol K^(k+1)) | Ideal-gas heat capacity polynomial: the same number of values for each component, row after row. | finite; a multiple of n entries. |
| `reference` | real vector | K, Pa, J/mol, J/(mol K) | Four values for each component: `t_ref`, `p_ref`, `h_ref`, `s_ref`. | 4 * n entries; `t_ref` and `p_ref` greater than 0. |
| `p` | real scalar | Pa | Pressure. | finite and > 0. |
| `target` | real scalar | J/(mol K) | Molar entropy to match. | finite. |
| `t_min` | real scalar | K | Lower search limit. | finite and > 0. |
| `t_max` | real scalar | K | Upper search limit. | finite and > t_min. |
- **Result:** A struct with `t` (K), `v`, `z_liquid`, `z_vapor`, `phase`, `iterations` and the composition columns `x` and `y`.
- **It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. With `[result, err]`, `result` is empty and `err` holds the C status and detail.
- **Example:**
  ```matlab
  c = struct('tc', [190.56 425.125], 'pc', [4.5992e6 3.796e6], 'omega', [0.0114 0.201]);
  m = struct('comps', c, 'kij', [], 'family', 2);
  z = [0.4 0.6];
  cp = [30 0.01 1e-5 35 0.01 1e-5];
  ref = [300 1e5 0 0 300 1e5 100 1];
  r = ricemath.cubiceos.ps_flash(m, z, cp, ref, 1e6, -30, 250, 350);
  fprintf('%.2f %.4f %d\n', r.t, r.v, r.phase);
  ```
  Printed result:
  ```text
  315.78 0.7066 2
  ```
- **Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### `critical_point`
- **In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

- **Call:** `ricemath.cubiceos.critical_point(mixture, z)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct | no unit | Mixture: `comps.tc`, `comps.pc`, `comps.omega`, `kij` and `family`. | a checked Mixture. |
| `z` | real vector | 1 or mol | Feed amounts, n entries. | finite entries >= 0 with a finite sum > 0. |
- **Result:** A struct with the critical temperature `t` (K), pressure `p` (Pa) and volume `v` (m^3/mol of feed).
- **It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. With `[result, err]`, `result` is empty and `err` holds the C status and detail.
- **Example:**
  ```matlab
  c = struct('tc', [190.56 425.125], 'pc', [4.5992e6 3.796e6], 'omega', [0.0114 0.201]);
  m = struct('comps', c, 'kij', [], 'family', 2);
  z = [0.4 0.6];
  r = ricemath.cubiceos.critical_point(m, z);
  fprintf('%.2f %.0f\n', r.t, r.p);
  ```
  Printed result:
  ```text
  389.60 8163594
  ```
- **Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

### `critical_point_from`
- **In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

- **Call:** `ricemath.cubiceos.critical_point_from(mixture, z, t_guess, v_guess)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct | no unit | Mixture: `comps.tc`, `comps.pc`, `comps.omega`, `kij` and `family`. | a checked Mixture. |
| `z` | real vector | 1 or mol | Feed amounts, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t_guess` | real scalar | K | Start guess of the critical temperature. | finite and > 0. |
| `v_guess` | real scalar | m^3/mol | Start guess of the critical volume. | finite and > 0. |
- **Result:** A struct with the critical temperature `t` (K), pressure `p` (Pa) and volume `v` (m^3/mol of feed).
- **It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. With `[result, err]`, `result` is empty and `err` holds the C status and detail.
- **Example:**
  ```matlab
  c = struct('tc', [190.56 425.125], 'pc', [4.5992e6 3.796e6], 'omega', [0.0114 0.201]);
  m = struct('comps', c, 'kij', [], 'family', 2);
  z = [0.4 0.6];
  r = ricemath.cubiceos.critical_point_from(m, z, 400, 2e-4);
  fprintf('%.2f %.0f\n', r.t, r.p);
  ```
  Printed result:
  ```text
  389.60 8163593
  ```
- **Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

### `phase_envelope`
- **In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

- **Call:** `ricemath.cubiceos.phase_envelope(mixture, z, t, npoints)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct | no unit | Mixture: `comps.tc`, `comps.pc`, `comps.omega`, `kij` and `family`. | a checked Mixture. |
| `z` | real vector | 1 or mol | Feed amounts, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t` | real scalar | K | Start temperature. | finite and > 0. |
| `npoints` | real scalar | count | Number of points to write. | a whole number from 1 through 100000. |
- **Result:** A struct with `points` (one row for each point: t in K, p in Pa, z_liquid, z_vapor), `incipient` (one row of n amounts for each point), `count`, `max_temperature_index` and `max_pressure_index` (indices start at 1).
- **It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. With `[result, err]`, `result` is empty and `err` holds the C status and detail.
- **Example:**
  ```matlab
  c = struct('tc', [190.56 425.125], 'pc', [4.5992e6 3.796e6], 'omega', [0.0114 0.201]);
  m = struct('comps', c, 'kij', [], 'family', 2);
  z = [0.4 0.6];
  e = ricemath.cubiceos.phase_envelope(m, z, 180, 8);
  fprintf('%d %.2f %.0f\n', e.count, e.points(1, 1), e.points(1, 2));
  ```
  Printed result:
  ```text
  8 180.00 1417739
  ```
- **Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

### `phase_envelope_with_options`
- **In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

- **Call:** `ricemath.cubiceos.phase_envelope_with_options(mixture, z, t, branch, step, npoints)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct | no unit | Mixture: `comps.tc`, `comps.pc`, `comps.omega`, `kij` and `family`. | a checked Mixture. |
| `z` | real vector | 1 or mol | Feed amounts, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t` | real scalar | K | Start temperature. | finite and > 0. |
| `branch` | real scalar | code | 0 for the bubble branch, 1 for the dew branch. | 0 or 1. |
| `step` | real scalar | 1 | Step in the fastest-changing log coordinate. | finite and > 0. |
| `npoints` | real scalar | count | Number of points to write. | a whole number from 1 through 100000. |
- **Result:** A struct with `points` (one row for each point: t in K, p in Pa, z_liquid, z_vapor), `incipient` (one row of n amounts for each point), `count`, `max_temperature_index` and `max_pressure_index` (indices start at 1).
- **It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. With `[result, err]`, `result` is empty and `err` holds the C status and detail.
- **Example:**
  ```matlab
  c = struct('tc', [190.56 425.125], 'pc', [4.5992e6 3.796e6], 'omega', [0.0114 0.201]);
  m = struct('comps', c, 'kij', [], 'family', 2);
  z = [0.4 0.6];
  e = ricemath.cubiceos.phase_envelope_with_options(m, z, 180, 1, 1 / 32, 8);
  fprintf('%d %.2f %.0f\n', e.count, e.points(1, 1), e.points(1, 2));
  ```
  Printed result:
  ```text
  8 180.00 608
  ```
- **Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.

### `full_phase_envelope`
- **In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

- **Call:** `ricemath.cubiceos.full_phase_envelope(mixture, z, t, step, npoints)`
- **Inputs:** real and not sparse. If one input is `single`, the call uses single precision.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mixture` | struct | no unit | Mixture: `comps.tc`, `comps.pc`, `comps.omega`, `kij` and `family`. | a checked Mixture. |
| `z` | real vector | 1 or mol | Feed amounts, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t` | real scalar | K | Start temperature. | finite and > 0. |
| `step` | real scalar | 1 | Step in the fastest-changing log coordinate. | finite and > 0. |
| `npoints` | real scalar | count | Points on each branch; the result has at most 2 * npoints + 1. | a whole number from 1 through 100000. |
- **Result:** A struct with `points`, `incipient` and `count` as for `phase_envelope`, `critical_index` (starts at 1), `critical` (t, p, v), and `max_temperature` and `max_pressure` (t, p, z_liquid, z_vapor).
- **It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written. With one output, the call throws `ricemath:cubiceos:invalid_input` for a bad input. With `[result, err]`, `result` is empty and `err` holds the C status and detail.
- **Example:**
  ```matlab
  c = struct('tc', [190.56 425.125], 'pc', [4.5992e6 3.796e6], 'omega', [0.0114 0.201]);
  m = struct('comps', c, 'kij', [], 'family', 2);
  z = [0.4 0.6];
  f = ricemath.cubiceos.full_phase_envelope(m, z, 250, 1 / 32, 400);
  fprintf('%.2f %.0f\n', f.critical(1), f.critical(2));
  ```
  Printed result:
  ```text
  389.60 8163594
  ```
- **Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

## Release notes
No MATLAB or Octave release exists. The package is in this repository only. Changes of the shared library are in the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.md).

- Unreleased: this page has a section for every function.

## Help
Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cubic-eos/issues).

### pt_flash_stable

`ricemath.cubiceos.pt_flash_stable(mixture, z, t, p)` returns a struct.
Use `[result, err] = ricemath.cubiceos.pt_flash_stable(mixture, z, t, p)`
to receive an error struct instead of an exception.

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A mixture with at most 64 components, nonnegative feed amounts `z`
with positive sum, finite positive temperature `t` in K and pressure `p` in Pa.
Single-precision component or feed arrays select the float calculation.

**Result:** `x` and `y` are normalized composition columns. `out` holds the
dimensionless vapor fraction and roots, phase code and iteration count.
A nonnegative screen returns phase 3 and NaN vapor fraction. The two trials do
not prove global stability. Scratch storage is internal.

**It fails when:** Inputs are invalid, a property is unavailable, or stability
or split iteration fails. One output throws; the two-output form returns an
empty result and the C status and detail. No partial compositions are returned.

**Method:** Stability trials followed by accelerated substitution and safeguarded
Newton steps, with a 500-step split limit.

```matlab
c = struct('tc', 190.6, 'pc', 4.6e6, 'omega', 0.011);
m = struct('comps', c, 'kij', [], 'family', 2);
r = ricemath.cubiceos.pt_flash_stable(m, 1, 300, 1e5);
fprintf('%d %.0f %.0f\n', r.out.phase, r.x, r.y);
```
Printed result:
```text
3 1 1
```

## Technical notes
### Lint and tests
From the repository root:

```sh
python3 -I tools/matlab/gen_mex.py --check
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CUBIC_EOS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
tools/gate.sh
```

The gate also checks the MEX gateway with strict GCC warnings and static analysis, plus
`clang-tidy` and `cppcheck` when available. It checks generated files, broadcasts and shapes,
error forms and the fixture replay. `run_tests` discovers every `matlab/tests/test_*.m`.
`test_docs.m` compares the script and output with this document, reporting a differing output
line. `test_pkg.m` builds, installs, loads, calls and uninstalls the binary package in a temporary
prefix and registry in a child Octave process; `onCleanup` removes its folders. New tests finish
in under one minute. No test requires a MATLAB licence.

Lint exceptions must use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. Generated code is checked by the generator, never hand edited.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
