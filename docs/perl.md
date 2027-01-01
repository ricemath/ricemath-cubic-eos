# Perl user guide for ricemath-cubic-eos

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

## In plain words

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

The Perl module `Math::RiceMath::CubicEos` calls the C library of this project.
You get the same numbers as the Rust crate gives.
Each function has a twin that ends in `_f32`. The twin uses single precision.

## Install

You need Perl 5.10 or later and the module FFI::Platypus 2.00 or later.
The module works on Linux, macOS and Windows.
It is not in a prebuilt Perl archive. You install the Perl module and the C library.

Download the prebuilt C library from [GitHub Releases](https://github.com/ricemath/ricemath-cubic-eos/releases).
Set `RICEMATH_CUBICEOS_LIB` to its full path. You can also install the C library on your system and
use its normal library search path.

Install the Perl package from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::CubicEos):

```sh
cpanm Math::RiceMath::CubicEos
```

To build from source:

1. Build the C library: `cargo build --release -p ricemath-cubic-eos-capi`.
2. Install FFI::Platypus 2.00 or later and, for the tests, Test2::V0.
3. Point the binding to the library with `RICEMATH_CUBICEOS_LIB`, or leave it unset to use
   `target/release/libricemath_cubic_eos_capi.so` (`.dylib` on macOS).
4. Run a script with `perl -I perl/lib script.pl`.

Add this line to your program. Name the functions that you want to use:

```text
use Math::RiceMath::CubicEos qw( omega_a z_roots );
```

The module exports nothing by default.
If the C library is missing, the module throws `Math::RiceMath::CubicEos::Error::LibraryNotFound`.

## Quick start

Run `perl -I perl/lib perl/examples/example.pl` after setup.
The program makes five calls. They cover pure parameters, roots, Wilson estimates, phase splitting
and volume translation. A last call shows an error.

The script `perl/examples/example.pl`:

```perl
package main;

use strict;
use warnings;

use English      qw( -no_match_vars );
use Scalar::Util qw( blessed );

use Math::RiceMath::CubicEos qw( omega_a z_roots wilson_k rachford_rice translated_volume alpha );

printf "omega_a PR: %.4f\n", omega_a(2);
my $roots = z_roots( 2, 0.1, 0.01 );
printf "PR root count: %d\n", $roots->{count};
printf "Wilson K: %.4f\n",    wilson_k( { tc => 190.0, pc => 4.0e6, omega => 0.1 }, 250.0, 1.0e6 );
printf "rachford_rice: %.4f\n",     rachford_rice( [ 0.5, 0.5 ], [ 2.0, 0.5 ] );
printf "translated volume: %.3e\n", translated_volume( [ 0.5, 0.5 ], [ 1.0e-6, 2.0e-6 ], 1.0e-3 );

# A negative reduced temperature is not valid input.
my $error;
if ( !eval { alpha( 2, 0.1, -1.0 ); 1 } ) {
    $error = $EVAL_ERROR;
}
if ( blessed $error && $error->isa('Math::RiceMath::CubicEos::Error') ) {
    printf "caught %s: %s, field %s\n", ref $error, $error->kind_name, $error->field;
}
else {
    print "no error\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
omega_a PR: 0.4572
PR root count: 3
Wilson K: 16.5232
rachford_rice: 0.5000
translated volume: 9.985e-04
caught Math::RiceMath::CubicEos::Error::InvalidInput: invalid_input, field tr
```

To catch an error, wrap the call in `eval`. Test the error object with `isa`:

```perl
use strict;
use warnings;
use Scalar::Util qw( blessed );
use Math::RiceMath::CubicEos qw( alpha );

# A negative reduced temperature is not valid input.
my $ok = eval { alpha( 2, 0.1, -1.0 ); 1 };
my $error = $@;
if ( !$ok && blessed $error && $error->isa('Math::RiceMath::CubicEos::Error') ) {
    print ref $error, "\n";
}
```

```text
Math::RiceMath::CubicEos::Error::InvalidInput
```

## Functions

Arguments use SI units: temperatures in K, pressures in Pa and molar volumes in m^3/mol.
A family is 0 (van der Waals), 1 (SRK), 2 (PR) or 3 (PR78).
A component is a hash ref `{ tc, pc, omega }`.
A mixture is a hash ref `{ family, comps, kij }`. `kij` is a flat row-major array ref or `undef`.
A vector is an array ref.
An output array ref is filled in place, and only when the call succeeds.
The examples use these sample values: methane (`tc` 190.56 K, `pc` 4.599e6 Pa, `omega` 0.011)
and ethane (`tc` 305.32 K, `pc` 4.872e6 Pa, `omega` 0.099).
Each example prints numbers with six significant digits.

| Function | What it does |
| --- | --- |
| [`omega_a`](#omega_a) | Gives the fixed scale for attraction in your chosen model. |
| [`omega_b`](#omega_b) | Gives the fixed scale for co-volume in your chosen model. |
| [`m_factor`](#m_factor) | Tells you how strongly the model changes attraction with temperature for this substance. |
| [`alpha`](#alpha) | Tells you how much to change attraction at a chosen temperature. |
| [`pure_a`](#pure_a) | Finds how strongly one substance attracts itself at a temperature. |
| [`pure_da_dt`](#pure_da_dt) | Finds how fast attraction changes as you heat one substance. |
| [`pure_b`](#pure_b) | Finds the model space taken by particles of one substance. |
| [`mixture_params`](#mixture_params) | Combines the substances into one set of model values at your chosen temperature. |
| [`mixture_d2a_dt2`](#mixture_d2a_dt2) | Finds how the temperature rate of attraction itself changes. |
| [`rachford_rice`](#rachford_rice) | Finds the share of a feed that becomes vapor for K values you already know. |
| [`phase_compositions`](#phase_compositions) | Finds what is in the liquid and vapor when their relative amounts are known. |
| [`residual_enthalpy`](#residual_enthalpy) | Finds the energy correction to an ideal-gas heat calculation. |
| [`residual_entropy`](#residual_entropy) | Finds the entropy correction to an ideal-gas calculation. |
| [`residual_gibbs`](#residual_gibbs) | Finds the energy correction used to compare phase states. |
| [`z_roots`](#z_roots) | Finds the possible volume states in the chosen model. |
| [`z_phase`](#z_phase) | Finds the volume state for liquid, vapor or the lowest-energy root. |
| [`pressure`](#pressure) | Finds the pressure of a mixture when you know its temperature and the space per mole. |
| [`translated_volume`](#translated_volume) | Adjusts the model volume with shifts that you supply. |
| [`ln_phi_shift`](#ln_phi_shift) | Finds the change to a component fugacity coefficient caused by a volume shift. |
| [`wilson_k`](#wilson_k) | Estimates how much a substance favors vapor over liquid. |
| [`wilson_ln_k`](#wilson_ln_k) | Estimates the vapor-to-liquid ratio on a logarithmic scale. |
| [`wilson_pressure`](#wilson_pressure) | Estimates the pressure where a pure substance can change between liquid and vapor. |
| [`wilson_bubble_pressure`](#wilson_bubble_pressure) | Estimates the pressure where the first vapor forms from a liquid. |
| [`wilson_dew_pressure`](#wilson_dew_pressure) | Estimates the pressure where the first liquid forms from a vapor. |
| [`wilson_bubble_temperature`](#wilson_bubble_temperature) | Estimates the temperature where the first vapor forms from a liquid. |
| [`wilson_dew_temperature`](#wilson_dew_temperature) | Estimates the temperature where the first liquid forms from a vapor. |
| [`wilson_vapor_fraction`](#wilson_vapor_fraction) | Estimates the vapor share from temperature, pressure and substance data. |
| [`wilson_flash`](#wilson_flash) | Estimates the vapor share and the contents of both phases. |
| [`ln_phi`](#ln_phi) | Finds how each substance departs from ideal-gas behavior in one phase. |
| [`tangent_plane_distance`](#tangent_plane_distance) | Tests whether a proposed composition has an energy advantage over the feed. |
| [`stability_test`](#stability_test) | Checks two trial splits for evidence that the feed can separate. |
| [`saturation_pressure`](#saturation_pressure) | Finds the pressure where a pure substance has liquid and vapor together. |
| [`saturation_z`](#saturation_z) | Finds the liquid and vapor volume factors where a pure substance boils. |
| [`saturation_temperature`](#saturation_temperature) | Finds the boiling temperature of a pure substance at a pressure. |
| [`bubble_pressure`](#bubble_pressure) | Finds the pressure where the first vapor forms from a liquid mixture. |
| [`dew_pressure`](#dew_pressure) | Finds the pressure where the first liquid forms from a vapor mixture. |
| [`pt_flash`](#pt_flash) | Finds how a feed divides into liquid and vapor at a set pressure and temperature. |
| [`alpha_derivs`](#alpha_derivs) | Finds the alpha factor and its first two temperature derivatives for a chosen alpha form. |
| [`pure_a_derivs`](#pure_a_derivs) | Finds the attraction parameter a(T) of a pure substance and its first two temperature derivatives with a chosen alpha form. |
| [`pressure_alpha`](#pressure_alpha) | Finds the pressure of a pure substance at a molar volume with a chosen alpha form. |
| [`z_alpha`](#z_alpha) | Finds the compressibility factor of a pure substance at a pressure with a chosen alpha form. |
| [`ln_phi_alpha`](#ln_phi_alpha) | Finds the log fugacity coefficient and the compressibility factor of a pure substance with a chosen alpha form. |
| [`mixture_pressure_alpha`](#mixture_pressure_alpha) | Finds the pressure of a mixture at a molar volume with one alpha form for each component. |
| [`mixture_z_alpha`](#mixture_z_alpha) | Finds the compressibility factor of a mixture with one alpha form for each component. |
| [`mixture_ln_phi_alpha`](#mixture_ln_phi_alpha) | Finds the log fugacity coefficients of the components of a mixture, and its compressibility factor, with one alpha form for each component. |
| [`pt_flash_stable`](#pt_flash_stable) | Finds how a feed divides into liquid and vapor at a set pressure and temperature, after a stability test that rejects a false split. |
| [`ph_flash`](#ph_flash) | Finds the temperature and the liquid and vapor amounts from a pressure and a molar enthalpy. |
| [`ps_flash`](#ps_flash) | Finds the temperature and the liquid and vapor amounts from a pressure and a molar entropy. |
| [`critical_point`](#critical_point) | Finds the critical temperature, pressure and volume of a mixture. |
| [`critical_point_from`](#critical_point_from) | Finds the critical point of a mixture from a start temperature and volume. |
| [`phase_envelope`](#phase_envelope) | Traces the bubble branch of the phase envelope of a mixture. |
| [`phase_envelope_with_options`](#phase_envelope_with_options) | Traces one branch of the phase envelope with a chosen step. |
| [`full_phase_envelope`](#full_phase_envelope) | Joins both branches of the phase envelope at the critical point. |

Not in this language: abs acos alpha_batch cbrt components cos count deltas exp family force_scalar_kernel from_f64 is_finite kij ln ln_1p ln_phi_shift_batch ln_z_minus_b log_term m_factor_batch mul_add new reduced sqrt to_f64 

### `omega_a`

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Call:** `omega_a($family)`. Use `omega_a_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |

**Result:** A number. The dimensionless attraction constant.

**Errors:** The Rust function has no error return. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( omega_a );

my $result = omega_a( 2 );
printf "result: %.6g\n", $result;
```

```text
result: 0.457236
```

**Method:** Selects the family constant and rounds it to the chosen precision.

### `omega_b`

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Call:** `omega_b($family)`. Use `omega_b_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |

**Result:** A number. The dimensionless co-volume constant.

**Errors:** The Rust function has no error return. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( omega_b );

my $result = omega_b( 2 );
printf "result: %.6g\n", $result;
```

```text
result: 0.0777961
```

**Method:** Selects the family constant and rounds it to the chosen precision.

### `m_factor`

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Call:** `m_factor($family, $omega)`. Use `m_factor_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `omega` | number | 1 | Acentric factor. | finite acentric factor in [-1, 3]. |

**Result:** A number. The dimensionless factor m.

**Errors:** Omega is nonfinite or outside [-1, 3]. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( m_factor );

my $result = m_factor( 2, 0.011 );
printf "result: %.6g\n", $result;
```

```text
result: 0.391572
```

**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### `alpha`

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Call:** `alpha($family, $omega, $tr)`. Use `alpha_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `omega` | number | 1 | Acentric factor. | finite acentric factor in [-1, 3]. |
| `tr` | number | 1 | Reduced temperature, T divided by Tc. | finite temperature ratio T/Tc > 0; its root factor must be positive. |

**Result:** A number. The dimensionless attraction multiplier.

**Errors:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( alpha );

my $result = alpha( 2, 0.011, 0.8 );
printf "result: %.6g\n", $result;
```

```text
result: 1.08439
```

**Method:** Squares the temperature root factor.

### `pure_a`

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Call:** `pure_a($family, $comp, $t)`. Use `pure_a_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | number | K | Temperature. | finite temperature > 0. The root factor must be positive. |

**Result:** A number. Attraction a in Pa m⁶/mol².

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pure_a );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = pure_a( 2, $methane, 150.0 );
printf "result: %.6g\n", $result;
```

```text
result: 0.27211
```

**Method:** Scales the critical attraction parameter by alpha.

### `pure_da_dt`

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Call:** `pure_da_dt($family, $comp, $t)`. Use `pure_da_dt_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | number | K | Temperature. | finite temperature > 0. The root factor must be positive. |

**Result:** A number. The derivative da/dT in Pa m⁶/(mol² K).

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pure_da_dt );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = pure_da_dt( 2, $methane, 150.0 );
printf "result: %.6g\n", $result;
```

```text
result: -0.000603569
```

**Method:** Differentiates the attraction rule analytically.

### `pure_b`

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Call:** `pure_b($family, $comp)`. Use `pure_b_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |

**Result:** A number. Co-volume b in m³/mol.

**Errors:** A component field breaks a stated rule or the result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pure_b );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = pure_b( 2, $methane );
printf "result: %.6g\n", $result;
```

```text
result: 2.68016e-05
```

**Method:** Scales the critical molar volume by the family constant.

### `mixture_params`

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Call:** `mixture_params($mix, $x, $t, $work)`. Use `mixture_params_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. |

**Result:** A hash ref with the keys `a`, `b` and `da_dt`. MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( mixture_params );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $result = mixture_params( $mix, [ 0.5, 0.5 ], 250.0, $work );
printf "a: %.6g b: %.6g da_dt: %.6g\n", @{$result}{qw( a b da_dt )};
```

```text
a: 0.414502 b: 3.36687e-05 da_dt: -0.00076394
```

**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### `mixture_d2a_dt2`

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Call:** `mixture_d2a_dt2($mix, $x, $t, $work)`. Use `mixture_d2a_dt2_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. |

**Result:** A number. The second derivative of a in Pa m⁶/(mol² K²).

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( mixture_d2a_dt2 );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $result = mixture_d2a_dt2( $mix, [ 0.5, 0.5 ], 250.0, $work );
printf "result: %.6g\n", $result;
```

```text
result: 2.23186e-06
```

**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### `rachford_rice`

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Call:** `rachford_rice($z, $k)`. Use `rachford_rice_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `z` | number or array ref | 1 or mol | Feed composition or compressibility factor. | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | array ref | 1 | K values. | exactly one finite K value > 0 per feed entry. |

**Result:** A number. A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( rachford_rice );

my $result = rachford_rice( [ 0.5, 0.5 ], [ 2.0, 0.5 ] );
printf "result: %.6g\n", $result;
```

```text
result: 0.5
```

**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### `phase_compositions`

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Call:** `phase_compositions($z, $k, $v, $x, $y)`. Use `phase_compositions_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `z` | number or array ref | 1 or mol | Feed composition or compressibility factor. | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | array ref | 1 | K values. | exactly one finite K value > 0 per feed entry. |
| `v` | number or array ref | 1 | Molar volume or vapor fraction. | finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. |
| `x` | array ref | 1 | Composition or amounts. | writable liquid and vapor outputs, each with at least one slot per feed entry. |
| `y` | array ref | 1 | Vapor composition or output. | writable liquid and vapor outputs, each with at least one slot per feed entry. |

**Result:** A hash ref with the keys `x` and `y` (array refs). Writes liquid x and vapor y; with a balance root, each phase sums to one.

**Errors:** An input breaks a stated rule or an output value is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( phase_compositions );

my $x = [ 0, 0 ];
my $y = [ 0, 0 ];
my $result = phase_compositions( [ 0.5, 0.5 ], [ 2.0, 0.5 ], 0.5, $x, $y );
printf "x: %.6g %.6g y: %.6g %.6g\n", @{ $result->{x} }, @{ $result->{y} };
```

```text
x: 0.333333 0.666667 y: 0.666667 0.333333
```

**Method:** Uses the component amount balance and multiplies liquid fractions by K.

### `residual_enthalpy`

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Call:** `residual_enthalpy($mix, $x, $t, $p, $z, $work)`. Use `residual_enthalpy_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. - |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `z` | number or array ref | 1 | Feed composition or compressibility factor. | finite compressibility factor > 0 and > B at this state. - |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 3 * n entries (MIX_WORK * n). |

**Result:** A number. Residual enthalpy in J/mol.

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( residual_enthalpy );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $result = residual_enthalpy( $mix, [ 0.5, 0.5 ], 250.0, 1000000.0, 0.9, $work );
printf "result: %.6g\n", $result;
```

```text
result: -525.865
```

**Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_entropy`

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Call:** `residual_entropy($mix, $x, $t, $p, $z, $work)`. Use `residual_entropy_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. - |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `z` | number or array ref | 1 | Feed composition or compressibility factor. | finite compressibility factor > 0 and > B at this state. - |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 3 * n entries (MIX_WORK * n). |

**Result:** A number. Residual entropy in J/(mol K).

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( residual_entropy );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $result = residual_entropy( $mix, [ 0.5, 0.5 ], 250.0, 1000000.0, 0.9, $work );
printf "result: %.6g\n", $result;
```

```text
result: -1.42824
```

**Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_gibbs`

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Call:** `residual_gibbs($mix, $x, $t, $p, $z, $work)`. Use `residual_gibbs_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. - |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `z` | number or array ref | 1 | Feed composition or compressibility factor. | finite compressibility factor > 0 and > B at this state. - |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 3 * n entries (MIX_WORK * n). |

**Result:** A number. Residual Gibbs energy in J/mol.

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( residual_gibbs );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $result = residual_gibbs( $mix, [ 0.5, 0.5 ], 250.0, 1000000.0, 0.9, $work );
printf "result: %.6g\n", $result;
```

```text
result: -168.805
```

**Method:** Combines the cubic residual-property terms with stable logarithms.

### `z_roots`

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Call:** `z_roots($family, $a, $b)`. Use `z_roots_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `a` | number | 1 | Reduced attraction parameter A. | finite reduced attraction A >= 0. |
| `b` | number | 1 | Reduced size parameter B. | finite reduced co-volume B > 0. |

**Result:** A hash ref with the keys `count` and `z` (an array ref of the roots). Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**Errors:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( z_roots );

my $result = z_roots( 2, 0.1, 0.01 );
printf "count: %d first: %.6g\n", $result->{count}, $result->{z}[0];
```

```text
count: 3 first: 0.013519
```

**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `z_phase`

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Call:** `z_phase($family, $a, $b, $phase)`. Use `z_phase_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `a` | number | 1 | Reduced attraction parameter A. | finite reduced attraction A >= 0. |
| `b` | number | 1 | Reduced size parameter B. | finite reduced co-volume B > 0. |
| `phase` | integer | no unit | Phase choice: 0 liquid, 1 vapor, 2 stable. | Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie. |

**Result:** A number. One dimensionless compressibility factor Z > B.

**Errors:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( z_phase );

my $result = z_phase( 2, 0.1, 0.01, 2 );
printf "result: %.6g\n", $result;
```

```text
result: 0.013519
```

**Method:** Selects from z_roots by size or residual Gibbs energy.

### `pressure`

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Call:** `pressure($mix, $x, $t, $v, $work)`. Use `pressure_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `v` | number or array ref | m³/mol | Molar volume or vapor fraction. | finite volume > 0 and > the computed co-volume b. |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 3 * n entries (MIX_WORK * n). |

**Result:** A number. Pressure in Pa; the returned finite value can be negative.

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pressure );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $result = pressure( $mix, [ 0.5, 0.5 ], 250.0, 0.002, $work );
printf "result: %.6g\n", $result;
```

```text
result: 956826
```

**Method:** Evaluates the chosen cubic pressure model without volume translation.

### `translated_volume`

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Call:** `translated_volume($x, $c, $v)`. Use `translated_volume_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | array ref | 1 or mol | Composition or amounts. | finite amounts >= 0, with a finite sum > 0. |
| `c` | number or array ref | m³/mol | Volume shift value or values. | one finite shift per entry of x; either sign. |
| `v` | number or array ref | m³/mol | Molar volume or vapor fraction. | finite unshifted volume; either sign. |

**Result:** A number. The shifted molar volume in m³/mol; it can be zero or negative.

**Errors:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( translated_volume );

my $result = translated_volume( [ 0.5, 0.5 ], [ 1e-6, 2e-6 ], 0.001 );
printf "result: %.6g\n", $result;
```

```text
result: 0.0009985
```

**Method:** Subtracts the composition-weighted shift from v.

### `ln_phi_shift`

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Call:** `ln_phi_shift($c, $t, $p)`. Use `ln_phi_shift_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | number or array ref | m³/mol | Volume shift value or values. | finite component shift; either sign. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |

**Result:** A number. An additive dimensionless correction to ln phi.

**Errors:** An input breaks a stated rule or the result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( ln_phi_shift );

my $result = ln_phi_shift( 1e-6, 250.0, 1000000.0 );
printf "result: %.6g\n", $result;
```

```text
result: -0.000481089
```

**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### `wilson_k`

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Call:** `wilson_k($comp, $t, $p)`. Use `wilson_k_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |

**Result:** A number. A dimensionless K estimate.

**Errors:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_k );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = wilson_k( $methane, 150.0, 1000000.0 );
printf "result: %.6g\n", $result;
```

```text
result: 1.05865
```

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_ln_k`

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Call:** `wilson_ln_k($comp, $t, $p)`. Use `wilson_ln_k_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |

**Result:** A number. The dimensionless natural logarithm of the K estimate.

**Errors:** A component or state input breaks a stated rule or the result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_ln_k );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = wilson_ln_k( $methane, 150.0, 1000000.0 );
printf "result: %.6g\n", $result;
```

```text
result: 0.0569982
```

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_pressure`

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Call:** `wilson_pressure($comp, $t)`. Use `wilson_pressure_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | number | K | Temperature. | finite temperature > 0. |

**Result:** A number. An estimated vapor pressure in Pa.

**Errors:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_pressure );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = wilson_pressure( $methane, 150.0 );
printf "result: %.6g\n", $result;
```

```text
result: 1.05865e+06
```

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_bubble_pressure`

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `wilson_bubble_pressure($comps, $x, $t)`. Use `wilson_bubble_pressure_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | array ref of hash refs | components | List of substances, each a hash ref with tc, pc and omega. | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |

**Result:** A number. The estimated bubble pressure in Pa.

**Errors:** An input breaks a stated rule, no finite result exists. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_bubble_pressure );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $result = wilson_bubble_pressure( $comps, [ 0.5, 0.5 ], 200.0 );
printf "result: %.6g\n", $result;
```

```text
result: 3.08026e+06
```

**Method:** Combines pure Wilson pressures with composition weights.

### `wilson_dew_pressure`

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `wilson_dew_pressure($comps, $y, $t)`. Use `wilson_dew_pressure_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | array ref of hash refs | components | List of substances, each a hash ref with tc, pc and omega. | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `y` | array ref | 1 or mol | Vapor composition or output. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |

**Result:** A number. The estimated dew pressure in Pa.

**Errors:** An input breaks a stated rule, no finite result exists. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_dew_pressure );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $result = wilson_dew_pressure( $comps, [ 0.5, 0.5 ], 200.0 );
printf "result: %.6g\n", $result;
```

```text
result: 419451
```

**Method:** Combines pure Wilson pressures with composition weights.

### `wilson_bubble_temperature`

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `wilson_bubble_temperature($comps, $x, $p)`. Use `wilson_bubble_temperature_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | array ref of hash refs | components | List of substances, each a hash ref with tc, pc and omega. | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |

**Result:** A number. The estimated bubble temperature in K.

**Errors:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_bubble_temperature );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $result = wilson_bubble_temperature( $comps, [ 0.5, 0.5 ], 1000000.0 );
printf "result: %.6g\n", $result;
```

```text
result: 164.811
```

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_dew_temperature`

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Call:** `wilson_dew_temperature($comps, $y, $p)`. Use `wilson_dew_temperature_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | array ref of hash refs | components | List of substances, each a hash ref with tc, pc and omega. | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `y` | array ref | 1 or mol | Vapor composition or output. | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |

**Result:** A number. The estimated dew temperature in K.

**Errors:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_dew_temperature );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $result = wilson_dew_temperature( $comps, [ 0.5, 0.5 ], 1000000.0 );
printf "result: %.6g\n", $result;
```

```text
result: 221.768
```

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_vapor_fraction`

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Call:** `wilson_vapor_fraction($comps, $z, $t, $p, $k)`. Use `wilson_vapor_fraction_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | array ref of hash refs | components | List of substances, each a hash ref with tc, pc and omega. | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `z` | number or array ref | 1 or mol | Feed composition or compressibility factor. | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |
| `k` | array ref | 1 | K values. | writable K output with at least n entries. |

**Result:** A number. A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_vapor_fraction );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $k = [ 0, 0 ];
my $result = wilson_vapor_fraction( $comps, [ 0.5, 0.5 ], 200.0, 1000000.0, $k );
printf "result: %.6g\n", $result;
```

```text
result: 0.537743
```

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### `wilson_flash`

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Call:** `wilson_flash($comps, $z, $t, $p, $k, $x, $y)`. Use `wilson_flash_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `comps` | array ref of hash refs | components | List of substances, each a hash ref with tc, pc and omega. | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. - |
| `z` | number or array ref | 1 or mol | Feed composition or compressibility factor. | feed composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `k` | array ref | 1 | K values. | writable K output with at least n entries. - |
| `x` | array ref | 1 | Composition or amounts. | writable liquid and vapor outputs, each with at least n entries. |
| `y` | array ref | 1 | Vapor composition or output. | writable liquid and vapor outputs, each with at least n entries. |

**Result:** A number. A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**Errors:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( wilson_flash );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $k = [ 0, 0 ];
my $x = [ 0, 0 ];
my $y = [ 0, 0 ];
my $result = wilson_flash( $comps, [ 0.5, 0.5 ], 200.0, 1000000.0, $k, $x, $y );
printf "result: %.6g\n", $result;
```

```text
result: 0.537743
```

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### `ln_phi`

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Call:** `ln_phi($mix, $x, $t, $p, $z, $work, $out)`. Use `ln_phi_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. - |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `z` | number or array ref | 1 | Feed composition or compressibility factor. | finite compressibility factor > 0 and > B at this state. - |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 3 * n entries (MIX_WORK * n). - |
| `out` | array ref | 1 | Output array ref, filled in place. | writable output with at least n entries. |

**Result:** The array ref that you gave as `out`, filled in place. Writes n dimensionless natural logarithms of fugacity coefficients.

**Errors:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( ln_phi );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $out = [ 0, 0 ];
my $result = ln_phi( $mix, [ 0.5, 0.5 ], 250.0, 1000000.0, 0.9, $work, $out );
printf "result: %.6g %.6g\n", @{$result};
```

```text
result: -0.0137322 -0.117881
```

**Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### `tangent_plane_distance`

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Call:** `tangent_plane_distance($mix, $z, $w, $t, $p, $work)`. Use `tangent_plane_distance_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. - |
| `z` | number or array ref | 1 or mol | Feed composition or compressibility factor. | feed composition with n finite entries >= 0 and a finite sum > 0. - |
| `w` | array ref | 1 or mol | Trial composition. | trial composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 5 * n entries. |

**Result:** A number. A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**Errors:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( tangent_plane_distance );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $result = tangent_plane_distance( $mix, [ 0.5, 0.5 ], [ 0.4, 0.6 ], 250.0, 1000000.0, $work );
printf "result: %.6g\n", $result;
```

```text
result: 0.019784
```

**Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### `stability_test`

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Call:** `stability_test($mix, $z, $t, $p, $work, $out)`. Use `stability_test_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. - |
| `z` | number or array ref | 1 or mol | Feed composition or compressibility factor. | feed composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 6 * n entries. - |
| `out` | array ref | 1 | Output array ref, filled in place. | writable trial-composition output with at least n entries. |

**Result:** A number (the trial-phase measure). The `out` array ref is also filled in place. The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**Errors:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( stability_test );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $out = [ 0, 0 ];
my $result = stability_test( $mix, [ 0.5, 0.5 ], 250.0, 1000000.0, $work, $out );
printf "tm: %.6g\n", $result;
printf "tangent values: %.6g %.6g\n", @{$out};
```

```text
tm: 0
tangent values: 0.5 0.5
```

**Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### `saturation_pressure`

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Call:** `saturation_pressure($family, $comp, $t)`. Use `saturation_pressure_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | number | K | Temperature. | finite temperature > 0 and < tc. |

**Result:** A number. Saturation pressure in Pa.

**Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( saturation_pressure );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = saturation_pressure( 2, $methane, 150.0 );
printf "result: %.6g\n", $result;
```

```text
result: 1.04767e+06
```

**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### `saturation_z`

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Call:** `saturation_z($family, $comp, $t)`. Use `saturation_z_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | number | K | Temperature. | finite temperature > 0 and < tc. |

**Result:** An array ref `[ z_liquid, z_vapor ]`. Two dimensionless Z values in liquid, vapor order.

**Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( saturation_z );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = saturation_z( 2, $methane, 150.0 );
printf "liquid: %.6g vapor: %.6g\n", @{$result};
```

```text
liquid: 0.0346827 vapor: 0.815184
```

**Method:** Solves saturation pressure, then selects the smallest and largest roots.

### `saturation_temperature`

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Call:** `saturation_temperature($family, $comp, $p)`. Use `saturation_temperature_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | no unit | Model choice: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | any Family choice. |
| `comp` | hash ref | component | One substance: hash ref with tc, pc and omega. | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `p` | number | Pa | Pressure. | finite pressure > 0 and < pc. |

**Result:** A number. Saturation temperature in K.

**Errors:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( saturation_temperature );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $result = saturation_temperature( 2, $methane, 1000000.0 );
printf "result: %.6g\n", $result;
```

```text
result: 148.979
```

**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### `bubble_pressure`

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Call:** `bubble_pressure($mix, $x, $t, $work, $y)`. Use `bubble_pressure_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. |
| `x` | array ref | 1 or mol | Composition or amounts. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least SATURATION_WORK * n entries, which is 6 * n. |
| `y` | array ref | 1 | Vapor composition or output. | writable new-phase composition with at least n entries. |

**Result:** A number. Pressure in Pa and the normalized new-phase composition in y.

**Errors:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( bubble_pressure );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $y = [ 0, 0 ];
my $result = bubble_pressure( $mix, [ 0.5, 0.5 ], 200.0, $work, $y );
printf "result: %.6g\n", $result;
```

```text
result: 2.64034e+06
```

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `dew_pressure`

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Call:** `dew_pressure($mix, $y, $t, $work, $x)`. Use `dew_pressure_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. |
| `y` | array ref | 1 or mol | Vapor composition or output. | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least SATURATION_WORK * n entries, which is 6 * n. |
| `x` | array ref | 1 | Composition or amounts. | writable new-phase composition with at least n entries. |

**Result:** A number. Pressure in Pa and the normalized new-phase composition in x.

**Errors:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( dew_pressure );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $x = [ 0, 0 ];
my $result = dew_pressure( $mix, [ 0.5, 0.5 ], 200.0, $work, $x );
printf "result: %.6g\n", $result;
```

```text
result: 439987
```

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `pt_flash`

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Call:** `pt_flash($mix, $z, $t, $p, $work, $x, $y)`. Use `pt_flash_f32` for single precision. The argument `work` is accepted and ignored.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture, made with new. - |
| `z` | number or array ref | 1 or mol | Feed composition or compressibility factor. | feed composition with n finite entries >= 0 and a finite sum > 0. - |
| `t` | number | K | Temperature. | finite temperature > 0. - |
| `p` | number | Pa | Pressure. | finite pressure > 0. - |
| `work` | array ref | temporary values | Work space, 3 entries per component. | at least 6 * n entries (FLASH_WORK * n). - |
| `x` | array ref | 1 | Composition or amounts. | writable liquid and vapor outputs, each with at least n entries. |
| `y` | array ref | 1 | Vapor composition or output. | writable liquid and vapor outputs, each with at least n entries. |

**Result:** A hash ref with the keys `v`, `z_liquid`, `z_vapor`, `phase` and `iterations`. Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**Errors:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. The C boundary can also reject a bad argument. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pt_flash );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $comps   = [ $methane, $ethane ];
my $mix     = { family => 2, comps => $comps, kij => undef };
my $work    = [ (0) x 6 ];
my $x = [ 0, 0 ];
my $y = [ 0, 0 ];
my $result = pt_flash( $mix, [ 0.5, 0.5 ], 200.0, 2000000.0, $work, $x, $y );
printf "phase: %d v: %.6g iterations: %d\n", @{$result}{qw( phase v iterations )};
```

```text
phase: 2 v: 0.25024 iterations: 16
```

**Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### `alpha_derivs`

**In plain words:** Finds the alpha factor and its first two temperature derivatives for a chosen alpha form.

**Call:** `alpha_derivs($form, $f1, $f2, $f3, $tc, $t, $out)`. Use `alpha_derivs_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `form` | integer | code | Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman. | 0, 1 or 2. |
| `f1, f2, f3` | number | no unit | Form parameters: L, M, N for Twu; c1, c2, c3 for Mathias-Copeman; ignored for form 0. | finite. |
| `tc` | number | K | Critical temperature. | finite and > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `out` | array ref | 1, 1/K, 1/K^2 | Output array for alpha, d alpha/dT and d2 alpha/dT2. | at least 3 entries. |

**Result:** The `out` array ref, filled with the three values (alpha, d alpha/dT, d2 alpha/dT2) in this order.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( alpha_derivs );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };

my $d = alpha_derivs( 1, 0.3, 0.9, 2.0, 190.56, 150.0, [ 0, 0, 0 ] );
printf "alpha: %.6g d1: %.6g d2: %.6g\n", @{$d};
```

```text
alpha: 1.16517 d1: -0.00428003 d2: 1.15378e-05
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `pure_a_derivs`

**In plain words:** Finds the attraction parameter a(T) of a pure substance and its first two temperature derivatives with a chosen alpha form.

**Call:** `pure_a_derivs($family, $form, $f1, $f2, $f3, $comp, $t, $out)`. Use `pure_a_derivs_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | code | Family: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | 0 to 3. |
| `form` | integer | code | Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman. | 0, 1 or 2. |
| `f1, f2, f3` | number | no unit | Form parameters (see alpha_derivs). | finite. |
| `comp` | hash ref | no unit | Component with `tc`, `pc` and `omega`. | tc, pc finite and > 0; omega in [-1, 3]. |
| `t` | number | K | Temperature. | finite and > 0. |
| `out` | array ref | Pa m^6/mol^2 and its derivatives | Output array for a, da/dT and d2a/dT2. | at least 3 entries. |

**Result:** The `out` array ref, filled with a, da/dT and d2a/dT2 in this order.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pure_a_derivs );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };

my $d = pure_a_derivs( 2, 0, 0, 0, 0, $methane, 150.0, [ 0, 0, 0 ] );
printf "a: %.6g da/dT: %.6g d2a/dT2: %.6g\n", @{$d};
```

```text
a: 0.281306 da/dT: -0.000937686 d2a/dT2: 9.37686e-06
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `pressure_alpha`

**In plain words:** Finds the pressure of a pure substance at a molar volume with a chosen alpha form.

**Call:** `pressure_alpha($family, $form, $f1, $f2, $f3, $comp, $t, $v)`. Use `pressure_alpha_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | code | Family: 0 to 3. | 0 to 3. |
| `form` | integer | code | Alpha form code. | 0, 1 or 2. |
| `f1, f2, f3` | number | no unit | Form parameters. | finite. |
| `comp` | hash ref | no unit | Component with `tc`, `pc` and `omega`. | tc, pc finite and > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `v` | number | m^3/mol | Molar volume. | finite and > 0. |

**Result:** A number: the pressure in Pa.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pressure_alpha );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };

my $p = pressure_alpha( 2, 0, 0, 0, 0, $methane, 150.0, 2.0e-4 );
printf "pressure: %.6g Pa\n", $p;
```

```text
pressure: 1.57496e+06 Pa
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `z_alpha`

**In plain words:** Finds the compressibility factor of a pure substance at a pressure with a chosen alpha form.

**Call:** `z_alpha($family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase)`. Use `z_alpha_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | code | Family: 0 to 3. | 0 to 3. |
| `form` | integer | code | Alpha form code. | 0, 1 or 2. |
| `f1, f2, f3` | number | no unit | Form parameters. | finite. |
| `comp` | hash ref | no unit | Component with `tc`, `pc` and `omega`. | tc, pc finite and > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `p` | number | Pa | Pressure. | finite and > 0. |
| `phase` | integer | code | 0 liquid, 1 vapor. | 0 or 1. |

**Result:** A number: the compressibility factor Z, dimensionless.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( z_alpha );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };

my $z = z_alpha( 2, 0, 0, 0, 0, $methane, 150.0, 1.0e5, 1 );
printf "z: %.6g\n", $z;
```

```text
z: 0.983887
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `ln_phi_alpha`

**In plain words:** Finds the log fugacity coefficient and the compressibility factor of a pure substance with a chosen alpha form.

**Call:** `ln_phi_alpha($family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase, $out)`. Use `ln_phi_alpha_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | integer | code | Family: 0 to 3. | 0 to 3. |
| `form` | integer | code | Alpha form code. | 0, 1 or 2. |
| `f1, f2, f3` | number | no unit | Form parameters. | finite. |
| `comp` | hash ref | no unit | Component with `tc`, `pc` and `omega`. | tc, pc finite and > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `p` | number | Pa | Pressure. | finite and > 0. |
| `phase` | integer | code | 0 liquid, 1 vapor. | 0 or 1. |
| `out` | array ref | 1 | Output array for ln phi and Z. | at least 2 entries. |

**Result:** The `out` array ref, filled with ln phi and Z in this order.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( ln_phi_alpha );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };

my $r = ln_phi_alpha( 2, 0, 0, 0, 0, $methane, 150.0, 1.0e5, 1, [ 0, 0 ] );
printf "ln_phi: %.6g z: %.6g\n", @{$r};
```

```text
ln_phi: -0.0160238 z: 0.983887
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `mixture_pressure_alpha`

**In plain words:** Finds the pressure of a mixture at a molar volume with one alpha form for each component.

**Call:** `mixture_pressure_alpha($mix, $forms, $x, $t, $v)`. Use `mixture_pressure_alpha_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture with family, comps and kij. | a checked mixture. |
| `forms` | array ref | no unit | Four numbers for each component: form code, f1, f2, f3. | 4 * n entries. |
| `x` | array ref | 1 | Composition. | n entries >= 0 with a finite sum > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `v` | number | m^3/mol | Molar volume. | finite and > 0. |

**Result:** A number: the pressure in Pa.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( mixture_pressure_alpha );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $forms = [ 0, 0, 0, 0, 0, 0, 0, 0 ];
my $p = mixture_pressure_alpha( $mix, $forms, [ 0.5, 0.5 ], 250.0, 1.0e-3 );
printf "pressure: %.6g Pa\n", $p;
```

```text
pressure: 1.76426e+06 Pa
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `mixture_z_alpha`

**In plain words:** Finds the compressibility factor of a mixture with one alpha form for each component.

**Call:** `mixture_z_alpha($mix, $forms, $x, $t, $p, $phase)`. Use `mixture_z_alpha_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture with family, comps and kij. | a checked mixture. |
| `forms` | array ref | no unit | Four numbers for each component: form code, f1, f2, f3. | 4 * n entries. |
| `x` | array ref | 1 | Composition. | n entries >= 0 with a finite sum > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `p` | number | Pa | Pressure. | finite and > 0. |
| `phase` | integer | code | 0 liquid, 1 vapor. | 0 or 1. |

**Result:** A number: the compressibility factor Z, dimensionless.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( mixture_z_alpha );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $forms = [ 0, 0, 0, 0, 0, 0, 0, 0 ];
my $z = mixture_z_alpha( $mix, $forms, [ 0.5, 0.5 ], 250.0, 1.0e5, 1 );
printf "z: %.6g\n", $z;
```

```text
z: 0.992046
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `mixture_ln_phi_alpha`

**In plain words:** Finds the log fugacity coefficients of the components of a mixture, and its compressibility factor, with one alpha form for each component.

**Call:** `mixture_ln_phi_alpha($mix, $forms, $x, $t, $p, $phase, $out)`. Use `mixture_ln_phi_alpha_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture with family, comps and kij. | a checked mixture. |
| `forms` | array ref | no unit | Four numbers for each component: form code, f1, f2, f3. | 4 * n entries. |
| `x` | array ref | 1 | Composition. | n entries >= 0 with a finite sum > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `p` | number | Pa | Pressure. | finite and > 0. |
| `phase` | integer | code | 0 liquid, 1 vapor. | 0 or 1. |
| `out` | array ref | 1 | Output array: n log fugacity coefficients, then Z. | at least n + 1 entries. |

**Result:** The `out` array ref, filled with n values of ln phi and then Z.

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( mixture_ln_phi_alpha );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $forms = [ 0, 0, 0, 0, 0, 0, 0, 0 ];
my $r = mixture_ln_phi_alpha( $mix, $forms, [ 0.5, 0.5 ], 250.0, 1.0e5, 1, [ 0, 0, 0 ] );
printf "ln_phi: %.6g %.6g z: %.6g\n", @{$r};
```

```text
ln_phi: -0.00302985 -0.0128489 z: 0.992046
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `pt_flash_stable`

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature, after a stability test that rejects a false split.

**Call:** `pt_flash_stable($mix, $z, $t, $p, $x, $y)`. Use `pt_flash_stable_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture with family, comps and kij. | a checked mixture. |
| `z` | array ref | 1 | Feed composition. | n entries >= 0 with a finite sum > 0. |
| `t` | number | K | Temperature. | finite and > 0. |
| `p` | number | Pa | Pressure. | finite and > 0. |
| `x` | array ref | 1 | Output liquid composition. | at least n + 1 entries. |
| `y` | array ref | 1 | Output vapor composition. | at least n + 1 entries. |

**Result:** A hash ref with the keys `v`, `z_liquid`, `z_vapor`, `phase` and `iterations`; it also fills `x` and `y`. Phase is 0 (liquid), 1 (vapor), 2 (two-phase) or 3 (single).

**Errors:** An input breaks a stated rule, or the state has no value. The function throws `Math::RiceMath::CubicEos::Error::InvalidInput` when an input breaks a limit, and `NoValue` or `NoConvergence` when no result exists. An output array changes only when the call succeeds. Check the input against the Limits column and call again. Catch the error with `eval`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( pt_flash_stable );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };

my $x = [ 0, 0, 0 ];
my $y = [ 0, 0, 0 ];
my $r = pt_flash_stable( $mix, [ 0.5, 0.5 ], 200.0, 2000000.0, $x, $y );
printf "phase: %d v: %.6g iterations: %d\n", @{$r}{qw( phase v iterations )};
```

```text
phase: 2 v: 0.25024 iterations: 7
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `ph_flash`

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Call:** `ph_flash($mix, $z, $coefficients, $reference, $p, $target, $t_min, $t_max)`. Use `ph_flash_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture. |
| `z` | array ref | 1 or mol | Feed composition, n entries. | finite entries >= 0 with a finite sum > 0. |
| `coefficients` | array ref | J/mol/K, J/mol/K^2, J/mol/K^3 | Ideal-gas heat capacity values, 3 for each component. | 3 * n finite entries. |
| `reference` | array ref | K, Pa, J/mol, J/mol/K | Reference state, 4 values for each component. | 4 * n finite entries. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |
| `target` | number | J/mol | Molar enthalpy to match. | finite. |
| `t_min` | number | K | Lower search limit. | finite and > 0. |
| `t_max` | number | K | Upper search limit. | finite and > t_min. |

**Result:** A hash ref with the keys `t`, `v`, `z_liquid`, `z_vapor`, `phase`, `iterations`, `x` and `y` (array refs of n entries).

**Errors:** An input breaks a stated rule: the function throws `Math::RiceMath::CubicEos::Error::InvalidInput`. A target outside the search limits throws `NoValue` or `NoConvergence`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( ph_flash );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $z       = [ 0.5, 0.5 ];
my $coef = [ 30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001 ];
my $ref  = [ 300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0 ];
my $r = ph_flash( $mix, $z, $coef, $ref, 1e6, 5000.0, 150.0, 450.0 );
printf "t: %.6g\n", $r->{t};
```

```text
t: 436.869
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `ps_flash`

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**Call:** `ps_flash($mix, $z, $coefficients, $reference, $p, $target, $t_min, $t_max)`. Use `ps_flash_f32` for single precision. The arguments are those of `ph_flash`; `target` is the entropy in J/mol/K.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture. |
| `z` | array ref | 1 or mol | Feed composition, n entries. | finite entries >= 0 with a finite sum > 0. |
| `coefficients` | array ref | J/mol/K, J/mol/K^2, J/mol/K^3 | Ideal-gas heat capacity values, 3 for each component. | 3 * n finite entries. |
| `reference` | array ref | K, Pa, J/mol, J/mol/K | Reference state, 4 values for each component. | 4 * n finite entries. |
| `p` | number | Pa | Pressure. | finite pressure > 0. |
| `target` | number | J/mol/K | Molar entropy to match. | finite. |
| `t_min` | number | K | Lower search limit. | finite and > 0. |
| `t_max` | number | K | Upper search limit. | finite and > t_min. |

**Result:** A hash ref with the keys `t`, `v`, `z_liquid`, `z_vapor`, `phase`, `iterations`, `x` and `y` (array refs of n entries).

**Errors:** An input breaks a stated rule: the function throws `Math::RiceMath::CubicEos::Error::InvalidInput`. A target outside the search limits throws `NoValue` or `NoConvergence`.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( ps_flash );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $z       = [ 0.5, 0.5 ];
my $coef = [ 30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001 ];
my $ref  = [ 300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0 ];
my $r = ps_flash( $mix, $z, $coef, $ref, 1e6, 0.0, 150.0, 450.0 );
printf "t: %.6g\n", $r->{t};
```

```text
t: 427.224
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `critical_point`

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**Call:** `critical_point($mix, $z)`. Use `critical_point_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture. |
| `z` | array ref | 1 or mol | Feed composition, n entries. | finite entries >= 0 with a finite sum > 0. |

**Result:** A hash ref with `t` (K), `p` (Pa) and `v` (m^3/mol, for one mole of feed).

**Errors:** The function throws `InvalidInput` for a bad feed or guess, and `NoConvergence` when no critical point is found.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( critical_point );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $z       = [ 0.5, 0.5 ];
my $c = critical_point( $mix, $z );
printf "t: %.6g\n", $c->{t};
```

```text
t: 265.725
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `critical_point_from`

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**Call:** `critical_point_from($mix, $z, $t_guess, $v_guess)`. Use `critical_point_from_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture. |
| `z` | array ref | 1 or mol | Feed composition, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t_guess` | number | K | Temperature estimate. | finite temperature > 0. |
| `v_guess` | number | m^3/mol | Volume estimate. | finite volume > 0. |

**Result:** A hash ref with `t` (K), `p` (Pa) and `v` (m^3/mol, for one mole of feed).

**Errors:** The function throws `InvalidInput` for a bad feed or guess, and `NoConvergence` when no critical point is found.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( critical_point_from );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $z       = [ 0.5, 0.5 ];
my $c = critical_point_from( $mix, $z, 268.0, 0.000117 );
printf "t: %.6g\n", $c->{t};
```

```text
t: 265.725
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `phase_envelope`

**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

**Call:** `phase_envelope($mix, $z, $t, $points)`. Use `phase_envelope_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture. |
| `z` | array ref | 1 or mol | Feed composition, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `points` | integer | 1 | Number of points. | at least 1. |

**Result:** A hash ref with `points` (array ref of hash refs with `t`, `p`, `z_liquid` and `z_vapor`) and `incipient` (n fractions for each point, in one flat array ref), `max_temperature_index` and `max_pressure_index`.

**Errors:** The function throws `InvalidInput` for a bad feed, a zero point count or a step outside the limits.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( phase_envelope );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $z       = [ 0.5, 0.5 ];
my $e = phase_envelope( $mix, $z, 180.0, 8 );
printf "points: %d\n", scalar @{ $e->{points} };
```

```text
points: 8
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `phase_envelope_with_options`

**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

**Call:** `phase_envelope_with_options($mix, $z, $t, $branch, $step, $points)`. Use `phase_envelope_with_options_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture. |
| `z` | array ref | 1 or mol | Feed composition, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `branch` | integer | 1 | Bubble or dew branch. | 0 or 1 as in the C header. |
| `step` | number | 1 | Step size of the continuation. | finite and > 0. |
| `points` | integer | 1 | Number of points. | at least 1. |

**Result:** A hash ref with `points` (array ref of hash refs with `t`, `p`, `z_liquid` and `z_vapor`) and `incipient` (n fractions for each point, in one flat array ref), `max_temperature_index` and `max_pressure_index`.

**Errors:** The function throws `InvalidInput` for a bad feed, a zero point count or a step outside the limits.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( phase_envelope_with_options );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $z       = [ 0.5, 0.5 ];
my $e = phase_envelope_with_options( $mix, $z, 180.0, 0, 1.0 / 32.0, 8 );
printf "points: %d\n", scalar @{ $e->{points} };
```

```text
points: 8
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

### `full_phase_envelope`

**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

**Call:** `full_phase_envelope($mix, $z, $t, $step, $npoints)`. Use `full_phase_envelope_f32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mix` | hash ref | no unit | Mixture: hash ref with family, comps and kij. | a checked Mixture. |
| `z` | array ref | 1 or mol | Feed composition, n entries. | finite entries >= 0 with a finite sum > 0. |
| `t` | number | K | Temperature. | finite temperature > 0. |
| `step` | number | 1 | Step size of the continuation. | finite and > 0. |
| `npoints` | integer | 1 | Largest number of points. | at least 1. |

**Result:** A hash ref with `points` (array ref of hash refs with `t`, `p`, `z_liquid` and `z_vapor`) and `incipient` (n fractions for each point, in one flat array ref), `critical_index`, `critical` (`t`, `p`, `v`), `max_temperature` and `max_pressure`.

**Errors:** The function throws `InvalidInput` for a bad feed, a zero point count or a step outside the limits.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::CubicEos qw( full_phase_envelope );

my $methane = { tc => 190.56, pc => 4.599e6, omega => 0.011 };
my $ethane  = { tc => 305.32, pc => 4.872e6, omega => 0.099 };
my $mix     = { family => 2, comps => [ $methane, $ethane ], kij => undef };
my $z       = [ 0.5, 0.5 ];
my $e = full_phase_envelope( $mix, $z, 150.0, 1.0 / 32.0, 400 );
printf "critical t: %.6g\n", $e->{critical}{t};
```

```text
critical t: 265.725
```

**Method:** Calls the same Rust function as the other languages and returns its result unchanged.

## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

This section is optional. The plain calls above do not change. A plain call gives the same result bits, the same errors and the same types as before.

Use the same function names to give an input a standard deviation. Write the input as a `{ value => ..., std_dev => ... }` hash reference. You can mix records and plain numbers in one call, in the plain argument order. A plain number is exact (standard deviation 0). The binding looks at a record only when an argument is not a number. The functions with this feature are `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`, `z_roots`, `z_phase`, `ln_phi_shift`, `wilson_k`, `wilson_ln_k`, `wilson_pressure`, `saturation_pressure`, `saturation_z` and `saturation_temperature`, and their `_f32` twins.

### Plain and measured calls side by side

```perl
use Math::RiceMath::CubicEos qw( pure_a );

my $methane = { tc => 190.564, pc => 4.5992e6, omega => 0.01142 };

# Plain call: a number
my $plain = pure_a( 2, $methane, 250 );

# Measured call: same name and argument order. tc and t are records; pc and omega stay exact.
my $r = pure_a(
    2,
    { tc => { value => 190.564, std_dev => 0.5 }, pc => 4.5992e6, omega => 0.01142 },
    { value => 250, std_dev => 2 }
);
printf "%.6f +/- %.6f\n", $r->{value}, $r->{std_dev};
print "gradient: @{ $r->{gradient} }\n";
```

The nominal `value` has the same bits as the plain result. The result also has `std_dev` and `gradient`, one entry for each measured input in plain argument order (for a component: `tc`, `pc`, `omega`, then the other inputs). `z_roots` and `saturation_z` give a `z` list with one such record for each output. The result also has `warnings` and `unavailable`.

### Independence

The library treats the inputs as independent. The variance is the sum of the squares of the gradient entries times the deviations. An exact input adds zero. A temperature deviation is a difference in the unit of the input. The library does not accept a RiceMath `Uncertain` object, because the conversion would lose the correlations. Use records.

### Correlated inputs

If two inputs are correlated, use the gradient of the result. With correlation `$rho` between `tc` and `t`:

```perl
my ( $g_tc, undef, undef, $g_t ) = @{ $r->{gradient} };
my $rho      = 0.5;
my $variance = ( $g_tc * 0.5 )**2 + ( $g_t * 2 )**2 + 2 * $rho * $g_tc * 0.5 * $g_t * 2;
printf "%.6f\n", sqrt $variance;
```

### Limits, corners and jumps

- A negative, infinite or NaN `std_dev` throws `InvalidInput` with the kind name `bad_std_dev` and the field `std_dev`.
- A `RiceMath::Uncertain` object throws `InvalidInput` that names the loss of correlations.
- A nominal value out of range throws the same error as a plain call.
- If the interval of two standard deviations leaves the range of a valid input, the call gives the full result. `warnings` names the input in a `near_limit` entry, and `carp` prints the same text.
- Near a formula switch with a small step, the call compares the nearby side combinations. The result has a `near_limit` warning and a larger `std_dev`.
- Near a formula switch with a large step (a jump), the affected output is `undef` and `unavailable` gives the reason. If no output is available, the call throws an error with the kind name `unavailable`.

## Errors

A non-zero code of the C library throws an object of a subclass of `Math::RiceMath::CubicEos::Error`.
The subclasses are `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` and `UnknownError`.

| Class | Cause | How to fix it |
| --- | --- | --- |
| `InvalidInput` | An input breaks a limit in the Inputs table. | Change the input to fit the limit. |
| `NoValue` | The inputs are valid but the result does not exist. | Change the state, for example the temperature. |
| `NoConvergence` | The solver did not finish in its step limit. | Change the inputs or use a different start state. |
| `NullPointer` | The binding passed a null pointer. | Report a bug. |
| `Panic` | The C library stopped on an internal fault. | Report a bug. |
| `UnknownError` | The C library gave a code that the binding does not know. | Update the module and the library. |

The object has the accessors `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `set`
and the number fields `expected`, `found`, `index`, `expected_value` and `found_value`.
Use `field` to find the input that broke a limit.
A wrong number of arguments is a Perl `croak`, not an error object.

## Number types

All numbers in and out are Perl numbers. The normal functions use double precision (binary64).
The `_f32` functions convert to single precision (binary32), calculate in single precision,
and return a Perl number.

## Accuracy

The functions call the same code as the Rust crate. Perl callers get the same bits, codes and detail
fields as Rust callers. Single-precision results have fewer correct digits than double-precision
results.

### `mixture_check`

**In plain words:** No value on success.

**Call:** `mixture_check($mix)`.

**Inputs:** A mixture hash reference with family, comps and optional kij. Matrices are row-major arrays; empty matrices mean zero.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| mix | Perl numbers, arrays and hashes | SI | A mixture hash reference with family, comps and optional kij. | finite values; positive temperature and pressure; fractions nonnegative with positive sum |

**Result:** No value on success.

**Errors:** Invalid input throws `InvalidInput`; unavailable states throw `NoValue`.

**Example:** `mixture_check($mix)`.

**Method:** Checks the mixture inputs through the C library.

### `kij_value`

**In plain words:** The dimensionless interaction value.

**Call:** `kij_value($n, $kij, $i, $j, $t)`.

**Inputs:** Component count, matrices a/b/c, zero-based pair indices and temperature in K. Matrices are row-major arrays; empty matrices mean zero.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n, kij, i, j, t | Perl numbers, arrays and hashes | SI | Component count, matrices a/b/c, zero-based pair indices and temperature in K. | finite values; positive temperature and pressure; fractions nonnegative with positive sum |

**Result:** The dimensionless interaction value.

**Errors:** Invalid input throws `InvalidInput`; unavailable states throw `NoValue`.

**Example:** `kij_value($n, $kij, $i, $j, $t)`.

**Method:** Evaluates a + b*t + c/t.

### `ge_params`

**In plain words:** An array reference [a, b] in Pa m^6/mol^2 and m^3/mol.

**Call:** `ge_params($method, $family, $comps, $kij, $x, $t, $ge, $ln_gamma)`.

**Inputs:** Rule 0/1/2, model, component array, matrices a/b/c, fractions, K, J/mol and log activity coefficients. Matrices are row-major arrays; empty matrices mean zero.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| method, family, comps, kij, x, t, ge, ln_gamma | Perl numbers, arrays and hashes | SI | Rule 0/1/2, model, component array, matrices a/b/c, fractions, K, J/mol and log activity coefficients. | finite values; positive temperature and pressure; fractions nonnegative with positive sum |

**Result:** An array reference [a, b] in Pa m^6/mol^2 and m^3/mol.

**Errors:** Invalid input throws `InvalidInput`; unavailable states throw `NoValue`.

**Example:** `ge_params($method, $family, $comps, $kij, $x, $t, $ge, $ln_gamma)`.

**Method:** Applies the selected van der Waals, Huron-Vidal or Wong-Sandler rule.

### `ge_ln_phi`

**In plain words:** The output array reference: n log fugacity coefficients followed by Z.

**Call:** `ge_ln_phi($method, $family, $comps, $kij, $x, $t, $p, $phase, $ge, $ln_gamma, $out)`.

**Inputs:** The ge_params inputs plus pressure in Pa, phase 0/1/2 and n+1 output slots. Matrices are row-major arrays; empty matrices mean zero.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| method, family, comps, kij, x, t, p, phase, ge, ln_gamma, out | Perl numbers, arrays and hashes | SI | The ge_params inputs plus pressure in Pa, phase 0/1/2 and n+1 output slots. | finite values; positive temperature and pressure; fractions nonnegative with positive sum |

**Result:** The output array reference: n log fugacity coefficients followed by Z.

**Errors:** Invalid input throws `InvalidInput`; unavailable states throw `NoValue`.

**Example:** `ge_ln_phi($method, $family, $comps, $kij, $x, $t, $p, $phase, $ge, $ln_gamma, $out)`.

**Method:** Uses partial molar derivatives of the selected mixing rule.

The envelope wrappers allocate their own C buffers and return Perl records.

## Release notes

Version v0.1.1 gives a strict CPAN version string. It finds the native library on Linux, macOS and
Windows. It adds CPAN metadata, a README, a licence file and standalone tarball tests.

## Help

Ask for help or report a fault in the [issue tracker](https://github.com/ricemath/ricemath-cubic-eos/issues).
Read the [MetaCPAN page](https://metacpan.org/pod/Math::RiceMath::CubicEos) for the module manual.

## Technical notes

The binding uses FFI::Platypus 2.x to call the C library, see [c-api.md](c-api.md).
It does not reimplement the equations in Perl.
`work` needs 3 entries per component. The residual and pressure functions accept it and ignore it.

The gate runs these steps for every `.pm`, `.t`, `.pl` file and `Makefile.PL` under `perl/`:

- `perl -c` and `podchecker`;
- `perlcritic --profile perl/.perlcriticrc` (severity 3);
- `perltidy --profile=perl/.perltidyrc -st` with no change;
- `prove -I perl/lib -r perl/t`, which runs the example, checks this page and checks the dist.

When FFI::Platypus 2.00 is unavailable, the gate skips compilation of files that import it and skips
`prove`. Check that the interpreter can load the dependencies:

```sh
perl -MFFI::Platypus=2.00 -MFFI::Platypus::Buffer -MTest2::V0 -e1
```

For a local installation in `$HOME/perl5`, set `PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
