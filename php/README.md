# cubiceos, for PHP
**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

## In plain words

This package lets a PHP program calculate how gases and liquids behave. You give it the critical temperature, the critical pressure and the acentric factor of each substance. It gives back volumes, fugacities, saturation points and phase splits. The package is a thin layer over the C library of this project, which it calls with the FFI extension of PHP, so the numbers are the same as in the other languages.

## Install

You need PHP 8.2 or later with the `ffi` extension. The package is not on a package index. Copy the `php/` folder of this repository into your project, build the C library with cargo, and add the folder to Composer as a path repository.

```text
cargo build --release -p ricemath-cubic-eos-capi
mkdir -p php/lib
cp target/release/libricemath_cubic_eos_capi.so php/lib/
```

On macOS the library file is `libricemath_cubic_eos_capi.dylib`. On Windows it is `ricemath_cubic_eos_capi.dll`.

Add this to the `composer.json` of your project. The `url` is the path of the `php/` folder, and `ricemath/cubic-eos` is the name of the package in `php/composer.json`:

```json
{
    "repositories": [{"type": "path", "url": "path/to/php"}],
    "require": {"ricemath/cubic-eos": "*"}
}
```

Then run Composer. Without Composer, use `require 'php/src/autoload.php';`.

The package looks for the C library in this order:

1. The file that the environment variable `RICEMATH_CUBIC_EOS_LIB` names.
2. The folder `php/lib/`.
3. The system search path of your operating system.

When no file opens, the exception tells you each place that the package tried.

### ffi.enable and a web server

The command-line PHP allows FFI by default. On a web server, the setting `ffi.enable` is `preload` by default: FFI works only in a script that PHP preloads. You have two choices:

- Set `ffi.enable=1` in `php.ini` for the pool that runs your code. This is the simple choice for a private server.
- Keep `ffi.enable=preload` and preload one file with `opcache.preload`. The file must load the package classes, for example with `require_once 'php/src/autoload.php';` and a call of `RiceMath\CubicEos\Library::ffi()`. PHP then keeps the C library loaded for all requests.

## Example

This program flashes a mixture of methane and ethane at 250 K and 2 MPa, reads one pure-substance value, reads the same value with a standard deviation, and then shows a rejected input. Run it from the repository root with `php -d ffi.enable=1`, and set `RICEMATH_CUBIC_EOS_LIB` when the library is not in `php/lib/`.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\CubicEos\Component;
use RiceMath\CubicEos\Cubiceos;
use RiceMath\CubicEos\CubicEosException;
use RiceMath\CubicEos\Measured;
use RiceMath\CubicEos\MeasuredComponent;
use RiceMath\CubicEos\Mixture;

$methane = new Component(tc: 190.56, pc: 4.599e6, omega: 0.011);
$ethane = new Component(tc: 305.32, pc: 4.872e6, omega: 0.099);
$mix = new Mixture(Cubiceos::FAMILY_PR, [$methane, $ethane]);
$flash = Cubiceos::ptFlash($mix, [0.5, 0.5], 250.0, 2.0e6);
printf("phase %d, vapor fraction %.4f\n", $flash->get('phase'), $flash->get('v'));
printf("liquid x = %s\n", implode(' ', array_map(fn (float $v): string => sprintf('%.4f', $v), $flash->get('x'))));
printf("vapor  y = %s\n", implode(' ', array_map(fn (float $v): string => sprintf('%.4f', $v), $flash->get('y'))));
printf("pure a of methane at 250 K: %.5f Pa m^6/mol^2\n", Cubiceos::pureA(Cubiceos::FAMILY_PR, $methane, 250.0));
$a = Cubiceos::pureAMeasured(
    Cubiceos::FAMILY_PR,
    new MeasuredComponent(new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3), new Measured(0.011, 0.002)),
    new Measured(250.0, 0.1),
);
printf("measured a: %.5f +- %.5f, note %d (%s)\n", $a->value, $a->stdDev, $a->note, $a->noteText);
try {
    Cubiceos::pureB(Cubiceos::FAMILY_PR, new Component(tc: -1.0, pc: 4.599e6, omega: 0.011));
} catch (CubicEosException $error) {
    printf("kind %s, argument %d, field %s\n", $error->kind->name, $error->argumentPosition, $error->field);
    printf("reason: %s\n", $error->reason);
}
```

<!-- expected output of the PHP example -->
```text
phase 1, vapor fraction 1.0000
liquid x = 0.5000 0.5000
vapor  y = 0.5000 0.5000
pure a of methane at 250 K: 0.22197 Pa m^6/mol^2
measured a: 0.22197 +- 0.00035, note 0 (normal: no warning)
kind InvalidInput, argument 1, field tc
reason: must be finite and greater than 0
```

## Errors

A call that the library rejects throws `RiceMath\CubicEos\CubicEosException`. Read these parts of it:

- `kind` is an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation` or `Unavailable`. Two more kinds come from PHP itself: `LibraryNotFound` and `BadArgument`.
- `field` is the name of the input that broke a rule, and `reason` says why in plain words.
- `argumentPosition` is the zero-based position of that input in the C call, or -1.
- `expected`, `found`, `index`, `expectedValue` and `foundValue` hold the numbers of the C error detail. Each is null when the library did not set it.

The process does not stop: catch the exception and go on. The example above shows `kind`, `argumentPosition`, `field` and `reason` of one error.

## How to call

- Each function is a static method of `RiceMath\CubicEos\Cubiceos`. The name is the C name without `rm_cubiceos_`, in lowerCamelCase: `ln_phi` is `lnPhi`. The `float` form ends in `F32` (`lnPhiF32`). The form with a standard deviation ends in `Measured` (`pureAMeasured`). The propagate form ends in `Propagate` (`pureAPropagate`).
- Numbers are PHP `float` and `int`. A list of numbers is a PHP array. The functions are strict: a wrong type throws `BadArgument`.
- The class has constants for the family codes (`FAMILY_PR`, `FAMILY_SRK`, `FAMILY_VAN_DER_WAALS`, `FAMILY_PR78`), the phase codes (`PHASE_LIQUID`, `PHASE_VAPOR`, `PHASE_STABLE`) and the limits of the library.
- `new Component(tc, pc, omega)` makes a substance. `new Mixture($family, $components, $kij)` makes a mixture; `$kij` is a row-major n by n list, or null for no interaction.
- Output buffers are made for you. A result with one number is a `float`. A result with a list of numbers is an array. A result with several named parts is a `Result`: read a part with `get('name')`, for example `$flash->get('zLiquid')`.
- Every call uses its own memory and keeps none after it. The functions keep no state.
- Units: K, Pa, m^3/mol, Pa m^6/mol^2, J/mol, J/(mol K).

The functions of the C library that this package does not have are listed with the reason in the file `php/not-in-this-package.tsv`. The wrapper class is written by a tool from the C headers; do not edit it.

## Uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

Plain calls do not change. A second form of a scoped function takes `Measured` inputs, each a value with a standard deviation (`new Measured($value, $stdDev)`), and a `MeasuredComponent` for a substance. It returns an `UncertainResult`, or an array of them when the function has several results. Read the result like this:

- `value` is the number.
- `stdDev` is the standard deviation of the result.
- `note` is a number and `noteText` says what it means. A result near a corner or an input limit carries a `near_limit` note. Note 0 means that the library has no note. A result that is not available has the value NaN.

Each scoped function also has a `Propagate` form. It takes a list of values, a list of standard deviations and an optional correlation matrix (a list of rows, or null). It returns a `Propagated` with `values`, `stdDevs`, `gradient` (the slope of each result for each input), `note` and `noteText`.

## Functions

The table has one line for each function. The `float` and uncertain forms share the line of the function. Below the table, the signature of each function is shown above its text.

<!-- php-function-table:begin -->
| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `alpha` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive. | The dimensionless attraction multiplier. |
| `alphaDerivs` | double, float, uncertain, propagate | `form`: `AlphaForm::Rk1949`, `Twu { l, m, n }`, or `MathiasCopeman { c1, c2, c3 }`, with finite dimensionless parameters; finite positive `tc` and `t` in K. | `AlphaDerivs` with dimensionless `value`, `d1` in 1/K and `d2` in 1/K². |
| `alphaDerivsI64` | not in this package | see the function section | see the function section |
| `alphaDerivsRatio` | not in this package | see the function section | see the function section |
| `alphaI64` | not in this package | see the function section | see the function section |
| `alphaRatio` | not in this package | see the function section | see the function section |
| `bubblePressure` | double, float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries. | Pressure in Pa and the normalized new-phase composition in y. |
| `criticalPoint` | double, float | A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally. | A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol. |
| `criticalPointFrom` | double, float | A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries. | Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon. |
| `dewPressure` | double, float | `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries. | Pressure in Pa and the normalized new-phase composition in x. |
| `errorKind` | not in this package | see the function section | see the function section |
| `errorKindName` | not in this package | see the function section | see the function section |
| `fullPhaseEnvelope` | not in this package | A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point. | Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa. |
| `geLnPhi` | double, float | see the function section | see the function section |
| `geParams` | not in this package | see the function section | see the function section |
| `kijValue` | double, float | see the function section | see the function section |
| `lnPhi` | double, float | see the function section | Writes n dimensionless natural logarithms of fugacity coefficients. |
| `lnPhiAlpha` | double, float, uncertain, propagate | The same family, form, component, temperature in K, pressure in Pa and phase as `z_alpha`. | A pair `(ln_phi, z)` of dimensionless values. |
| `lnPhiShift` | double, float, uncertain, propagate | `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | An additive dimensionless correction to ln phi. |
| `lnPhiShiftI64` | not in this package | see the function section | see the function section |
| `lnPhiShiftRatio` | not in this package | see the function section | see the function section |
| `mFactor` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. | The dimensionless factor m. |
| `mFactorI64` | not in this package | see the function section | see the function section |
| `mFactorRatio` | not in this package | see the function section | see the function section |
| `mixtureCheck` | double, float | see the function section | see the function section |
| `mixtureD2aDt2` | double, float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. | The second derivative of a in Pa m⁶/(mol² K²). |
| `mixtureLnPhiAlpha` | double, float | The mixture, forms, amounts, conditions and scratch of `mixture_z_alpha`, plus `out` with at least n entries. | Returns dimensionless Z and writes dimensionless ln phi for each component into `out`. |
| `mixtureParams` | double, float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component. | MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K). |
| `mixturePressureAlpha` | double, float | A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, finite positive `t` in K, finite positive `v` in m³/mol greater than mixture b, and at least `ALPHA_WORK * n` scratch entries. | Mixture pressure in Pa; a finite negative model pressure can be returned. |
| `mixtureZAlpha` | double, float | A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, `Conditions` with finite positive temperature in K and pressure in Pa and a phase choice, and at least `ALPHA_WORK * n` scratch entries. | The dimensionless mixture compressibility factor Z for the chosen phase. |
| `noteText` | double | see the function section | see the function section |
| `omegaA` | double, float | `family` (no unit): any Family choice. | The dimensionless attraction constant. |
| `omegaB` | double, float | `family` (no unit): any Family choice. | The dimensionless co-volume constant. |
| `phFlash` | not in this package | Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices. | Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions. |
| `phaseCompositions` | double, float | `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry. | Writes liquid x and vapor y; with a balance root, each phase sums to one. |
| `phaseEnvelope` | not in this package | A mixture, feed amounts, seed temperature in K, scratch with `(n+2)^2+8*(n+2)+7*n` entries, a point buffer, and a flat composition buffer. Feed amounts must be finite, nonnegative, with positive finite sum. Temperature must be finite and positive. | Bubble points with temperature in K, pressure in Pa, dimensionless phase roots, and normalized vapor compositions. The summary marks the highest temperature and pressure among returned samples only. It does not locate a critical point or the global extrema of an envelope. |
| `phaseEnvelopeSize` | not in this package | see the function section | see the function section |
| `phaseEnvelopeWithOptions` | not in this package | The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer. | A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified. |
| `pressure` | double, float | `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). | Pressure in Pa; the returned finite value can be negative. |
| `pressureAlpha` | double, float, uncertain, propagate | `family`, `form`, valid component data, finite positive `t` in K, and finite positive molar volume `v` in m³/mol greater than the co-volume b. | Pressure in Pa; a finite negative model pressure can be returned. |
| `psFlash` | not in this package | Caller heat-capacity polynomials and references, pressure in Pa, entropy in J/(mol K), positive temperature bounds in K, feed amounts and caller scratch/output slices. | Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions. |
| `ptFlash` | double, float | see the function section | Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction. |
| `ptFlashStable` | double, float | A mixture, nonnegative feed amounts, temperature in K, pressure in Pa, caller scratch with `n*n + 12*n` entries, and two output slices with `n` entries each. Temperature and pressure must be finite and positive. | Normalized liquid and vapor compositions, dimensionless roots and vapor fraction. A nonnegative stability screen returns `Single` with NaN vapor fraction and the normalized feed in both outputs. The screen uses two trial compositions and cannot prove global stability. |
| `pureA` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive. | Attraction a in Pa m⁶/mol². |
| `pureADerivs` | double, float, uncertain, propagate | `family`, `form`, a component with finite positive `tc` in K and `pc` in Pa and finite `omega` in [-1, 3], and finite positive `t` in K. | `AlphaDerivs` with attraction in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K), and its second derivative in Pa m⁶/(mol² K²). |
| `pureB` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. | Co-volume b in m³/mol. |
| `pureDaDt` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive. | The derivative da/dT in Pa m⁶/(mol² K). |
| `rachfordRice` | double, float | `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. | A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash. |
| `reduced` | double, float | `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | Reduced with dimensionless A and B. |
| `residualEnthalpy` | double, float | see the function section | Residual enthalpy in J/mol. |
| `residualEntropy` | double, float | see the function section | Residual entropy in J/(mol K). |
| `residualGibbs` | double, float | see the function section | Residual Gibbs energy in J/mol. |
| `saturationPressure` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc. | Saturation pressure in Pa. |
| `saturationTemperature` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc. | Saturation temperature in K. |
| `saturationZ` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc. | Two dimensionless Z values in liquid, vapor order. |
| `stabilityTest` | double, float | see the function section | The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof. |
| `tangentPlaneDistance` | double, float | see the function section | A dimensionless tangent-plane distance. Zero trial fractions contribute zero. |
| `translatedVolume` | double, float | `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign. | The shifted molar volume in m³/mol; it can be zero or negative. |
| `version` | double | see the function section | see the function section |
| `wilsonBubblePressure` | double, float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. | The estimated bubble pressure in Pa. |
| `wilsonBubbleTemperature` | double, float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0. | The estimated bubble temperature in K. |
| `wilsonDewPressure` | double, float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. | The estimated dew pressure in Pa. |
| `wilsonDewTemperature` | double, float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0. | The estimated dew temperature in K. |
| `wilsonFlash` | double, float | see the function section | A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1]. |
| `wilsonK` | double, float, uncertain, propagate | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | A dimensionless K estimate. |
| `wilsonLnK` | double, float, uncertain, propagate | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. | The dimensionless natural logarithm of the K estimate. |
| `wilsonPressure` | double, float, uncertain, propagate | `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. | An estimated vapor pressure in Pa. |
| `wilsonVaporFraction` | double, float | `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries. | A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1]. |
| `zAlpha` | double, float, uncertain, propagate | `family`, `form`, valid component data, finite positive `t` in K and `p` in Pa, and `phase` (`Liquid`, `Vapor`, or `Stable`). | The dimensionless compressibility factor Z for the selected phase. |
| `zPhase` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie. | One dimensionless compressibility factor Z > B. |
| `zRoots` | double, float, uncertain, propagate | `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. | Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots. |
| `zRootsI64` | not in this package | see the function section | see the function section |
| `zRootsRatio` | not in this package | see the function section | see the function section |
<!-- php-function-table:end -->

<!-- php-function-sections:begin -->
### omega_a

**PHP:** `Cubiceos::omegaA(int $family): float`

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### omega_b

**PHP:** `Cubiceos::omegaB(int $family): float`

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

### m_factor

**PHP:** `Cubiceos::mFactor(int $family, float $omega): float`

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3].

**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### alpha

**PHP:** `Cubiceos::alpha(int $family, float $omega, float $tr): float`

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.

**Method:** Squares the temperature root factor.

### pure_a

**PHP:** `Cubiceos::pureA(int $family, Component $comp, float $t): float`

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Scales the critical attraction parameter by alpha.

### pure_da_dt

**PHP:** `Cubiceos::pureDaDt(int $family, Component $comp, float $t): float`

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the attraction rule analytically.

### pure_b

**PHP:** `Cubiceos::pureB(int $family, Component $comp): float`

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite.

**Method:** Scales the critical molar volume by the family constant.

### mixture_params

**PHP:** `Cubiceos::mixtureParams(Mixture $mixture, array $x, float $t): Result`

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### mixture_d2a_dt2

**PHP:** `Cubiceos::mixtureD2aDt2(Mixture $mixture, array $x, float $t): float`

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### reduced

**PHP:** `Cubiceos::reduced(Result $params, float $t, float $p): Result`

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.

**Method:** Scales a and b with temperature, pressure and the gas constant.

### z_roots

**PHP:** `Cubiceos::zRoots(int $family, float $a, float $b): Result`

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### z_phase

**PHP:** `Cubiceos::zPhase(int $family, float $a, float $b, int $phase): float`

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Selects from z_roots by size or residual Gibbs energy.

### pressure

**PHP:** `Cubiceos::pressure(Mixture $mixture, array $x, float $t, float $v): float`

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Evaluates the chosen cubic pressure model without volume translation.

### translated_volume

**PHP:** `Cubiceos::translatedVolume(array $x, array $c, float $v): float`

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.

**Method:** Subtracts the composition-weighted shift from v.

### ln_phi_shift

**PHP:** `Cubiceos::lnPhiShift(float $c, float $t, float $p): float`

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite.

**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### ln_phi

**PHP:** `Cubiceos::lnPhi(Mixture $mixture, array $x, float $t, float $p, float $z): array`

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Inputs:** 

**Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### residual_enthalpy

**PHP:** `Cubiceos::residualEnthalpy(Mixture $mixture, array $x, float $t, float $p, float $z): float`

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Inputs:** 

**Result:** Residual enthalpy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### residual_entropy

**PHP:** `Cubiceos::residualEntropy(Mixture $mixture, array $x, float $t, float $p, float $z): float`

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Inputs:** 

**Result:** Residual entropy in J/(mol K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### residual_gibbs

**PHP:** `Cubiceos::residualGibbs(Mixture $mixture, array $x, float $t, float $p, float $z): float`

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Inputs:** 

**Result:** Residual Gibbs energy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

### rachford_rice

**PHP:** `Cubiceos::rachfordRice(array $z, array $k): float`

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.

**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### phase_compositions

**PHP:** `Cubiceos::phaseCompositions(array $z, array $k, float $v): Result`

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite.

**Method:** Uses the component amount balance and multiplies liquid fractions by K.

### wilson_k

**PHP:** `Cubiceos::wilsonK(Component $comp, float $t, float $p): float`

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_ln_k

**PHP:** `Cubiceos::wilsonLnK(Component $comp, float $t, float $p): float`

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_pressure

**PHP:** `Cubiceos::wilsonPressure(Component $comp, float $t): float`

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

### wilson_bubble_pressure

**PHP:** `Cubiceos::wilsonBubblePressure(array $comps, array $x, float $t): float`

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_bubble_temperature

**PHP:** `Cubiceos::wilsonBubbleTemperature(array $comps, array $x, float $p): float`

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_dew_pressure

**PHP:** `Cubiceos::wilsonDewPressure(array $comps, array $y, float $t): float`

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

### wilson_dew_temperature

**PHP:** `Cubiceos::wilsonDewTemperature(array $comps, array $y, float $p): float`

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### wilson_vapor_fraction

**PHP:** `Cubiceos::wilsonVaporFraction(array $comps, array $z, float $t, float $p): Result`

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### wilson_flash

**PHP:** `Cubiceos::wilsonFlash(array $comps, array $z, float $t, float $p): Result`

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Inputs:** 

**Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### pt_flash

**PHP:** `Cubiceos::ptFlash(Mixture $mixture, array $z, float $t, float $p): Result`

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Inputs:** 

**Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**It fails when:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point.

**Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### tangent_plane_distance

**PHP:** `Cubiceos::tangentPlaneDistance(Mixture $mixture, array $z, array $w, float $t, float $p): float`

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Inputs:** 

**Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**It fails when:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite.

**Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### stability_test

**PHP:** `Cubiceos::stabilityTest(Mixture $mixture, array $z, float $t, float $p): Result`

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Inputs:** 

**Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**It fails when:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps.

**Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### saturation_pressure

**PHP:** `Cubiceos::saturationPressure(int $family, Component $comp, float $t): float`

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### saturation_z

**PHP:** `Cubiceos::saturationZ(int $family, Component $comp, float $t): array`

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves saturation pressure, then selects the smallest and largest roots.

### saturation_temperature

**PHP:** `Cubiceos::saturationTemperature(int $family, Component $comp, float $p): float`

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### bubble_pressure

**PHP:** `Cubiceos::bubblePressure(Mixture $mixture, array $x, float $t): Result`

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### dew_pressure

**PHP:** `Cubiceos::dewPressure(Mixture $mixture, array $y, float $t): Result`

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### pt_flash_stable

**PHP:** `Cubiceos::ptFlashStable(Mixture $mixture, array $z, float $t, float $p): Result`

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A mixture, nonnegative feed amounts, temperature in K, pressure in Pa, caller scratch with `n*n + 12*n` entries, and two output slices with `n` entries each. Temperature and pressure must be finite and positive.

**Result:** Normalized liquid and vapor compositions, dimensionless roots and vapor fraction. A nonnegative stability screen returns `Single` with NaN vapor fraction and the normalized feed in both outputs. The screen uses two trial compositions and cannot prove global stability.

**It fails when:** An input or buffer length is invalid, the component alpha factor is invalid, arithmetic is nonfinite, a root is missing, stability iteration fails, or the split cannot converge within 500 iterations.

**Method:** Stability screening, followed by successive substitution with safeguarded dominant-eigenvalue acceleration and Newton steps near convergence. The original `pt_flash` remains available.

### critical_point

**PHP:** `Cubiceos::criticalPoint(Mixture $mixture, array $z): array`

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

### critical_point_from

**PHP:** `Cubiceos::criticalPointFrom(Mixture $mixture, array $z, float $tGuess, float $vGuess): array`

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

### alpha_derivs

**PHP:** `Cubiceos::alphaDerivs(int $form, float $f1, float $f2, float $f3, float $tc, float $t): array`

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form`: `AlphaForm::Rk1949`, `Twu { l, m, n }`, or `MathiasCopeman { c1, c2, c3 }`, with finite dimensionless parameters; finite positive `tc` and `t` in K.

**Result:** `AlphaDerivs` with dimensionless `value`, `d1` in 1/K and `d2` in 1/K².

**It fails when:** Temperature or a parameter is invalid, the Mathias-Copeman root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Evaluates the chosen alpha definition and its analytic first and second temperature derivatives.

### pure_a_derivs

**PHP:** `Cubiceos::pureADerivs(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t): array`

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family`, `form`, a component with finite positive `tc` in K and `pc` in Pa and finite `omega` in [-1, 3], and finite positive `t` in K.

**Result:** `AlphaDerivs` with attraction in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K), and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** Component data, temperature or form parameters are invalid, the root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Scales `alpha_derivs` by the critical attraction constant of the selected family.

### pressure_alpha

**PHP:** `Cubiceos::pressureAlpha(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $v): float`

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K, and finite positive molar volume `v` in m³/mol greater than the co-volume b.

**Result:** Pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** Component data, temperature, form parameters or volume are invalid, or arithmetic is nonfinite.

**Method:** Uses the attraction from `pure_a_derivs` in the cubic pressure equation.

### z_alpha

**PHP:** `Cubiceos::zAlpha(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $p, int $phase): float`

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K and `p` in Pa, and `phase` (`Liquid`, `Vapor`, or `Stable`).

**Result:** The dimensionless compressibility factor Z for the selected phase.

**It fails when:** Inputs or the root factor are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Builds reduced attraction and co-volume, then selects a cubic root with `z_phase`.

### ln_phi_alpha

**PHP:** `Cubiceos::lnPhiAlpha(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $p, int $phase): array`

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same family, form, component, temperature in K, pressure in Pa and phase as `z_alpha`.

**Result:** A pair `(ln_phi, z)` of dimensionless values.

**It fails when:** The inputs are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Selects the phase root and evaluates the residual Helmholtz derivative for that root.

### mixture_pressure_alpha

**PHP:** `Cubiceos::mixturePressureAlpha(Mixture $mixture, array $forms, array $x, float $t, float $v): float`

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, finite positive `t` in K, finite positive `v` in m³/mol greater than mixture b, and at least `ALPHA_WORK * n` scratch entries.

**Result:** Mixture pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** An amount, temperature, form parameter, volume or buffer length is invalid, or arithmetic is nonfinite.

**Method:** Normalizes amounts and mixes attraction by geometric means with the supplied kij and co-volume by mole fractions before evaluating pressure.

### mixture_z_alpha

**PHP:** `Cubiceos::mixtureZAlpha(Mixture $mixture, array $forms, array $x, float $t, float $p, int $phase): float`

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, `Conditions` with finite positive temperature in K and pressure in Pa and a phase choice, and at least `ALPHA_WORK * n` scratch entries.

**Result:** The dimensionless mixture compressibility factor Z for the chosen phase.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Mixes attraction and co-volume, builds reduced parameters, and selects the phase root.

### mixture_ln_phi_alpha

**PHP:** `Cubiceos::mixtureLnPhiAlpha(Mixture $mixture, array $forms, array $x, float $t, float $p, int $phase): array`

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, forms, amounts, conditions and scratch of `mixture_z_alpha`, plus `out` with at least n entries.

**Result:** Returns dimensionless Z and writes dimensionless ln phi for each component into `out`.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available. Output and scratch can be partly written on failure.

**Method:** Uses geometric-mean mixture attraction and the residual Helmholtz composition derivative at the selected phase root.

Not in this language: deltas, new, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite, ph_flash, ps_flash, phase_envelope, phase_envelope_with_options, critical_work_size, full_envelope_work_size, full_phase_envelope, value, vdw_asym_params, huron_vidal_params, wong_sandler_params, ln_phi_ge, exact, std_dev, m_factor_u, m_factor_propagate, alpha_u, alpha_propagate, pure_a_u, pure_a_propagate, pure_da_dt_u, pure_da_dt_propagate, pure_b_u, pure_b_propagate, z_roots_u, z_roots_propagate, z_phase_u, z_phase_propagate, saturation_pressure_u, saturation_pressure_propagate, saturation_z_u, saturation_z_propagate, saturation_temperature_u, saturation_temperature_propagate, alpha_derivs_u, alpha_derivs_propagate, pure_a_derivs_u, pure_a_derivs_propagate, pressure_alpha_u, pressure_alpha_propagate, z_alpha_u, z_alpha_propagate, ln_phi_alpha_u, ln_phi_alpha_propagate, ln_phi_shift_u, pressure_u, residual_enthalpy_u, residual_entropy_u, residual_gibbs_u, mixture_d2a_dt2_u, wilson_bubble_pressure_u, wilson_dew_pressure_u, wilson_bubble_temperature_u, wilson_dew_temperature_u, bubble_pressure_u, dew_pressure_u, ln_phi_shift_propagate, wilson_k_u, wilson_k_propagate, wilson_ln_k_u, wilson_ln_k_propagate, wilson_pressure_u, wilson_pressure_propagate.
<!-- php-function-sections:end -->

## Release notes

This is the first version of the PHP package. It has no release on a package index yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
