# ricemath-cubic-eos for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

## In plain words

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
You must supply the properties of each substance. The library has no table of substance properties.

The Fortran module `ricemath_cubiceos` calls the C library through `iso_c_binding`.
The source is in the [fortran folder](https://github.com/ricemath/ricemath-cubic-eos/tree/main/fortran).

## Install

You need gfortran, [fpm](https://fpm.fortran-lang.org) and Rust (to build the C library).

```sh
git clone https://github.com/ricemath/ricemath-cubic-eos
cd ricemath-cubic-eos
cargo build --release -p ricemath-cubic-eos-capi
cd fortran
export LD_LIBRARY_PATH="$PWD/../target/release"
fpm run --example example --link-flag "-L$PWD/../target/release"
```

To use the module in your fpm project, add this to your `fpm.toml`. Use the path of your copy.
Then give the same `--link-flag` when you build.

```toml
[dependencies]
ricemath-cubic-eos = { path = "../ricemath-cubic-eos/fortran" }
```

## Example

This program splits a mixture of methane and n-butane into liquid and gas.

```fortran
!> Flash of a methane and n-butane mixture at 250 K and 3 MPa with the Peng-Robinson equation.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_cubiceos
  implicit none

  type(rm_cubiceos_component), target :: comps(2)
  type(rm_cubiceos_mixture) :: mixture
  type(rm_cubiceos_flash) :: flash
  type(rm_cubiceos_error_detail) :: detail
  real(c_double) :: z(2), x(2), y(2), k
  integer(c_int32_t) :: stat

  comps(1) = rm_cubiceos_component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double)
  comps(2) = rm_cubiceos_component(425.125_c_double, 3.796e6_c_double, 0.201_c_double)
  mixture = cubiceos_mixture_of(comps, CUBICEOS_FAMILY_PR)
  z = [0.4_c_double, 0.6_c_double]

  stat = cubiceos_pt_flash(mixture, z, 250.0_c_double, 3.0e6_c_double, x, y, flash)
  if (stat /= CUBICEOS_OK) stop 1
  print "(a, f8.5)", "vapor fraction ", flash%v
  print "(a, f8.5)", "methane in the liquid ", x(1)
  print "(a, f8.5)", "methane in the gas ", y(1)

  ! A negative temperature is rejected. The program continues.
  stat = cubiceos_wilson_k(comps(1), -1.0_c_double, 3.0e6_c_double, k, detail)
  print "(a, a, a, a)", "error: ", cubiceos_error_kind_name(stat), ", input ", &
    cubiceos_text(detail%field)
end program example
```

It prints:

<!-- expected output of fortran/example/example.f90 -->
```text
vapor fraction  0.21602
methane in the liquid  0.24116
methane in the gas  0.97649
error: invalid_input, input t
```

## Errors

No function stops your program. Each calculation returns a status of type `integer(c_int32_t)`.

- `CUBICEOS_OK` (0) means success.
- `cubiceos_error_kind(status)` gives the kind, for example `CUBICEOS_INVALID_INPUT`,
  `CUBICEOS_NO_VALUE` or `CUBICEOS_NO_CONVERGENCE`.
- `cubiceos_error_kind_name(status)` gives the kind as text.
- Give the last argument, `detail`, to learn which input was wrong. It is a
  `type(rm_cubiceos_error_detail)`. Read `cubiceos_text(detail%field)` and
  `cubiceos_text(detail%reason)`.

When the status is not 0, your output variables keep their old values.

## How to call

- Every function name starts with `cubiceos_`. The single precision form ends in `_f32`
  and takes `real(c_float)` values and the `_f32` types.
- Numbers are `real(c_double)`. Codes and statuses are `integer(c_int32_t)`.
- Arrays carry their own length. Do not pass a count.
- Make a component with `rm_cubiceos_component(tc, pc, omega)`.
- Make a mixture with `cubiceos_mixture_of`. It points to your arrays, so declare them
  with `target` and keep them while you use the mixture. A mixture holds at most 64 components.
- Every calculation has a last argument `detail` that you may leave out.
- A `work` array is scratch space. For `mixture_params` and `mixture_d2a_dt2`, give it
  `CUBICEOS_MIX_WORK` times the number of components.
- `cubiceos_version()` gives the version of the C library.

## Model choices and pure substances

### omega_a

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Call:** `cubiceos_omega_a(family, out)`

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return.

### omega_b

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Call:** `cubiceos_omega_b(family, out)`

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return.

### m_factor

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Call:** `cubiceos_m_factor(family, omega, out)`

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3].

### alpha

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Call:** `cubiceos_alpha(family, omega, tr, out)`

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.

### pure_a

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Call:** `cubiceos_pure_a(family, comp, t, out)`

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### pure_da_dt

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Call:** `cubiceos_pure_da_dt(family, comp, t, out)`

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### pure_b

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Call:** `cubiceos_pure_b(family, comp, out)`

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite.

## Mixtures and scaled parameters

### new

**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

**Call:** `cubiceos_mixture_of(comps, family, kij)` (gives the mixture), then `cubiceos_mixture_check(mixture)`

**Inputs:** `comps` (component array): tc in K, pc in Pa, omega without unit. `family` (no unit): one `CUBICEOS_FAMILY_` value. `kij` (no unit, may be left out): n times n values, row by row.

**Result:** A mixture that points to your arrays, and a status from the check.

**It fails when:** The check rejects the number of components, a component value, `kij` or the family.

### mixture_params

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Call:** `cubiceos_mixture_params(mixture, x, t, work, out)`

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### mixture_d2a_dt2

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Call:** `cubiceos_mixture_d2a_dt2(mixture, x, t, work, out)`

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### reduced

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Call:** `cubiceos_reduced(params, t, p, out)`

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.

## Volumes and phase roots

### z_roots

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Call:** `cubiceos_z_roots(family, a, b, out)`

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

### z_phase

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Call:** `cubiceos_z_phase(family, a, b, phase, out)`

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

### pressure

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Call:** `cubiceos_pressure(mixture, x, t, v, out)`

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### translated_volume

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Call:** `cubiceos_translated_volume(x, c, v, out)`

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.

### ln_phi_shift

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Call:** `cubiceos_ln_phi_shift(c, t, p, out)`

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite.

## Fugacity and residual properties

### ln_phi

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Call:** `cubiceos_ln_phi(mixture, x, t, p, z, out)`

**Inputs:** - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n). - `out` (1): writable output with at least n entries.

**Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### residual_enthalpy

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Call:** `cubiceos_residual_enthalpy(mixture, x, t, p, z, out)`

**Inputs:** - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual enthalpy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### residual_entropy

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Call:** `cubiceos_residual_entropy(mixture, x, t, p, z, out)`

**Inputs:** - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual entropy in J/(mol K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

### residual_gibbs

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Call:** `cubiceos_residual_gibbs(mixture, x, t, p, z, out)`

**Inputs:** - `mix` (no unit): a checked Mixture, made with new. - `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `z` (1): finite compressibility factor > 0 and > B at this state. - `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual Gibbs energy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

## Phase amounts from supplied ratios

### rachford_rice

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Call:** `cubiceos_rachford_rice(z, k, out)`

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.

### phase_compositions

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Call:** `cubiceos_phase_compositions(z, k, v, x, y)`

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite.

## Wilson estimates

### wilson_k

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Call:** `cubiceos_wilson_k(comp, t, p, out)`

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

### wilson_ln_k

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Call:** `cubiceos_wilson_ln_k(comp, t, p, out)`

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite.

### wilson_pressure

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Call:** `cubiceos_wilson_pressure(comp, t, out)`

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

### wilson_bubble_pressure

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `cubiceos_wilson_bubble_pressure(comps, x, t, out)`

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

### wilson_bubble_temperature

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `cubiceos_wilson_bubble_temperature(comps, x, p, out)`

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

### wilson_dew_pressure

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `cubiceos_wilson_dew_pressure(comps, y, t, out)`

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

### wilson_dew_temperature

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `cubiceos_wilson_dew_temperature(comps, y, p, out)`

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

### wilson_vapor_fraction

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Call:** `cubiceos_wilson_vapor_fraction(comps, z, t, p, k, out)`

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

### wilson_flash

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Call:** `cubiceos_wilson_flash(comps, z, t, p, k, x, y, out)`

**Inputs:** - `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `k` (1): writable K output with at least n entries. - `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

**Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

## Equilibrium flash and stability

### pt_flash

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Call:** `cubiceos_pt_flash(mixture, z, t, p, x, y, out)`

**Inputs:** - `mix` (no unit): a checked Mixture, made with new. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `work` (temporary values): at least 6 * n entries (FLASH_WORK * n). - `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

**Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**It fails when:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point.

### tangent_plane_distance

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Call:** `cubiceos_tangent_plane_distance(mixture, z, w, t, p, out)`

**Inputs:** - `mix` (no unit): a checked Mixture, made with new. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `w` (1 or mol): trial composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `work` (temporary values): at least 5 * n entries.

**Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**It fails when:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite.

### stability_test

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Call:** `cubiceos_stability_test(mixture, z, t, p, out, tm)`

**Inputs:** - `mix` (no unit): a checked Mixture, made with new. - `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. - `t` (K): finite temperature > 0. - `p` (Pa): finite pressure > 0. - `work` (temporary values): at least 6 * n entries. - `out` (1): writable trial-composition output with at least n entries.

**Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**It fails when:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps.

## Saturation and first drops or bubbles

### saturation_pressure

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Call:** `cubiceos_saturation_pressure(family, comp, t, out)`

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

### saturation_z

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Call:** `cubiceos_saturation_z(family, comp, t, out)`

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order. Fortran: `out(1)` is the liquid value and `out(2)` is the vapor value.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

### saturation_temperature

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Call:** `cubiceos_saturation_temperature(family, comp, p, out)`

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

### bubble_pressure

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Call:** `cubiceos_bubble_pressure(mixture, x, t, y, out)`

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

### dew_pressure

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Call:** `cubiceos_dew_pressure(mixture, y, t, x, out)`

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

### pt_flash_stable

**Call:** `cubiceos_pt_flash_stable(mixture, z, t, p, x, y, out, detail)`

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A valid mixture; the feed amounts `z` (finite, not negative, with a sum above 0); `t` (K) and `p` (Pa), both finite and above 0.

**Result:** The vapor fraction, the roots and the iteration count, the phase code, and the liquid and vapor compositions. A feed that the stability check finds stable gives a single phase, a vapor fraction that is not a number, and the feed as both compositions.

**It fails when:** An input is not valid, a property is not available, or the stability check or the split does not converge within 500 steps. The call returns a status other than 0, and the optional `detail` names the input.

### alpha_derivs

**Call:** `cubiceos_alpha_derivs(form, f1, f2, f3, tc, t, out, detail)`

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

**Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

**It fails when:** The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite. The call returns a status other than 0, and the optional `detail` names the input.

### pure_a_derivs

**Call:** `cubiceos_pure_a_derivs(family, form, f1, f2, f3, comp, t, out, detail)`

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

**Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite. The call returns a status other than 0, and the optional `detail` names the input.

### pressure_alpha

**Call:** `cubiceos_pressure_alpha(family, form, f1, f2, f3, comp, t, v, out, detail)`

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

**Result:** The pressure in Pa. A finite negative model pressure can be returned.

**It fails when:** The component, the temperature, a form parameter or the volume is not valid, or a result is not finite. The call returns a status other than 0, and the optional `detail` names the input.

### z_alpha

**Call:** `cubiceos_z_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, detail)`

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the chosen phase, without unit.

**It fails when:** An input or the root factor is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0, and the optional `detail` names the input.

### ln_phi_alpha

**Call:** `cubiceos_ln_phi_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, detail)`

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

**It fails when:** An input is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0, and the optional `detail` names the input.

### mixture_pressure_alpha

**Call:** `cubiceos_mixture_pressure_alpha(mixture, forms, x, t, v, out, detail)`

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

**Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

**It fails when:** An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite. The call returns a status other than 0, and the optional `detail` names the input.

### mixture_z_alpha

**Call:** `cubiceos_mixture_z_alpha(mixture, forms, x, t, p, phase, out, detail)`

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0, and the optional `detail` names the input.

### mixture_ln_phi_alpha

**Call:** `cubiceos_mixture_ln_phi_alpha(mixture, forms, x, t, p, phase, out, detail)`

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0, and the optional `detail` names the input.

### ph_flash

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Call:** `cubiceos_ph_flash(mixture, z, coefficients, reference, p, target, t_min, t_max, x, y, t_out, out, detail)`

**Inputs:** A mixture made with `cubiceos_mixture_of`; the feed amounts `z`; `coefficients`, the heat-capacity polynomial of each component (3 values for each component, row after row); `reference`, 4 values for each component (`t_ref` K, `p_ref` Pa, `h_ref` J/mol, `s_ref` J/(mol K)); `p` (Pa); `target`, the molar enthalpy (J/mol); `t_min` and `t_max` (K), the search limits.

**Result:** `t_out` (K) and `out` (`v`, `z_liquid`, `z_vapor`, `phase`, `iterations`); `x` and `y` get the liquid and vapor amounts, at least n entries each. The `_f32` form takes single precision.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. The call returns a status other than 0, and the optional `detail` names the input.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### ps_flash

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**Call:** `cubiceos_ps_flash(mixture, z, coefficients, reference, p, target, t_min, t_max, x, y, t_out, out, detail)`

**Inputs:** A mixture made with `cubiceos_mixture_of`; the feed amounts `z`; `coefficients`, the heat-capacity polynomial of each component (3 values for each component, row after row); `reference`, 4 values for each component (`t_ref` K, `p_ref` Pa, `h_ref` J/mol, `s_ref` J/(mol K)); `p` (Pa); `target`, the molar entropy (J/(mol K)); `t_min` and `t_max` (K), the search limits.

**Result:** `t_out` (K) and `out` (`v`, `z_liquid`, `z_vapor`, `phase`, `iterations`); `x` and `y` get the liquid and vapor amounts, at least n entries each. The `_f32` form takes single precision.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. The call returns a status other than 0, and the optional `detail` names the input.

**Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### critical_point

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**Call:** `cubiceos_critical_point(mixture, z, out, detail)`

**Inputs:** A mixture made with `cubiceos_mixture_of` and the feed amounts `z` (finite, not negative, with a sum above 0).

**Result:** `out(1:3)` gets the critical temperature (K), pressure (Pa) and volume (m^3/mol of feed).

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge. The call returns a status other than 0, and the optional `detail` names the input.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

### critical_point_from

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**Call:** `cubiceos_critical_point_from(mixture, z, t_guess, v_guess, out, detail)`

**Inputs:** A mixture made with `cubiceos_mixture_of`; the feed amounts `z`; `t_guess` (K) and `v_guess` (m^3/mol), both finite and above 0.

**Result:** `out(1:3)` gets the critical temperature (K), pressure (Pa) and volume (m^3/mol of feed).

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge. The call returns a status other than 0, and the optional `detail` names the input.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

### phase_envelope

**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

**Call:** `cubiceos_phase_envelope(mixture, z, t, points, incipient, sizes, detail)`

**Inputs:** A mixture made with `cubiceos_mixture_of`; the feed amounts `z`; the start temperature `t` (K); `npoints`, a whole number from 1 through 100000.

**Result:** `points` gets 4 values for each point (t in K, p in Pa, z_liquid, z_vapor); `incipient` gets n amounts for each point; `sizes(1:3)` gets the number of points, the index of the highest temperature and the index of the highest pressure (indices start at 0).

**It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written. The call returns a status other than 0, and the optional `detail` names the input.

**Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

### phase_envelope_with_options

**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

**Call:** `cubiceos_phase_envelope_with_options(mixture, z, t, branch, step, npoints, points, incipient, sizes, detail)`

**Inputs:** A mixture made with `cubiceos_mixture_of`; the feed amounts `z`; the start temperature `t` (K); `branch` (0 bubble, 1 dew); `step`, above 0; `npoints`, a whole number from 1 through 100000.

**Result:** `points` gets 4 values for each point (t in K, p in Pa, z_liquid, z_vapor); `incipient` gets n amounts for each point; `sizes(1:3)` gets the number of points, the index of the highest temperature and the index of the highest pressure (indices start at 0).

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples. The call returns a status other than 0, and the optional `detail` names the input.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.

### full_phase_envelope

**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

**Call:** `cubiceos_full_phase_envelope(mixture, z, t, step, npoints, points, incipient, sizes, values, detail)`

**Inputs:** A mixture made with `cubiceos_mixture_of`; the feed amounts `z`; the start temperature `t` (K); `step`, above 0; `npoints`, the number of points on each branch (1 through 100000).

**Result:** `points` and `incipient` as for `phase_envelope`; `sizes(1:2)` gets the number of points and the index of the critical point (starts at 0); `values(1:11)` gets the critical t, p and v, then t, p, z_liquid and z_vapor of the highest temperature and of the highest pressure.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written. The call returns a status other than 0, and the optional `detail` names the input.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

Not in this language: deltas, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite

## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

Every call above has a paired call with the same name. It takes one measured number for each real
input, in the same order, and gives a value, a standard deviation and a gradient. The plain calls do
not change.

A measured number is `rm_cubiceos_measured(value, std_dev)`. The standard deviation is in the unit of
the input. For a temperature it is a difference in K. A component is
`rm_cubiceos_component_u(tc, pc, omega)` with three measured numbers. `cubiceos_exact(x)` gives a
number with a standard deviation of 0. Each result is an `rm_cubiceos_measured_out` with `value`,
`std_dev`, `gradient` (one entry for each input) and `note`. A function with several results takes
an array of them. The single-precision names end in `_f32`.

```fortran
type(rm_cubiceos_component_u) :: comp
type(rm_cubiceos_measured_out) :: k
stat = cubiceos_wilson_k(comp, rm_cubiceos_measured(150.0_c_double, 0.5_c_double), &
    cubiceos_exact(1.0e5_c_double), k, detail)
if (cubiceos_note_kind(k%note) == CUBICEOS_NOTE_NEAR_LIMIT) print *, cubiceos_note_text(k%note)
```

The optional last argument `corr` is a square matrix of correlations for the inputs. Leave it out
for independent inputs. A negative, infinite or NaN standard deviation gives the status
`CUBICEOS_BAD_STD_DEV` and the detail field `std_dev`. An error of the plain call keeps its status.

A call that works can carry a note. Read `note` of each result: `cubiceos_note_kind(note)` is
`CUBICEOS_NOTE_NEAR_LIMIT` when an interval of two standard deviations leaves the range of an input,
or `CUBICEOS_NOTE_UNAVAILABLE` when that result has no value. `cubiceos_note_input(note)` is the
position of the input, and `cubiceos_note_text(note)` is a sentence. The plain calls do not change.

## Release notes

Version 0.1.1 is the first Fortran release. It calls every function of the C library,
in double and single precision.

## Licence

You can use the library under the MIT licence or the Apache Licence 2.0, at your option.

## Help

Ask for help or report a fault in the [issue tracker](https://github.com/ricemath/ricemath-cubic-eos/issues).

## Validation and buffer helpers

Call `cubiceos_phase_envelope_size(n, points, lengths, detail)` with `integer(c_size_t)` counts and a two-entry lengths array. On status 0, lengths contains the point and incipient real buffer lengths. Invalid counts, overflow and capacity violations return an error status without writing lengths.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
