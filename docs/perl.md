# Perl binding

## Status

The distribution `Math::RiceMath::CubicEos` is in `perl/`. It is not on CPAN and is not published.
It calls the C library `capi/` and gives the results of the Rust crate.

## Why this route

The binding uses FFI::Platypus 2.x to call the C library, see [c-api.md](c-api.md). It does not
reimplement the equations in Perl, so Perl callers get the same bits, codes and detail fields as the
Rust core. Each function has an `_f32` twin that uses single precision.

## Install

Download the prebuilt C library from [GitHub Releases](https://github.com/ricemath/ricemath-cubic-eos/releases).
Set `RICEMATH_CUBICEOS_LIB` to its full path. You can also install the C library on your system and
use its normal library search path.

Install the Perl package from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::CubicEos):

```sh
cpanm Math::RiceMath::CubicEos
```

### Build from source

1. Build the C library: `cargo build --release -p ricemath-cubic-eos-capi`.
2. Install FFI::Platypus 2.00 or later and, for the tests, Test2::V0.
3. Point the binding to the library with `RICEMATH_CUBICEOS_LIB`, or leave it unset to use
   `target/release/libricemath_cubic_eos_capi.so` (`.dylib` on macOS).
4. Run a script with `perl -I perl/lib script.pl`.

Check that the Perl interpreter can load the dependencies before running the example or gate:

```sh
perl -MFFI::Platypus=2.00 -MFFI::Platypus::Buffer -MTest2::V0 -e1
```

If this reports `Can't locate FFI/Platypus/Buffer.pm`, check the module search path for that
interpreter. For a local installation in `$HOME/perl5`, set
`PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"`; the gate sets this path itself.
FFI::Platypus::Buffer is part of FFI::Platypus; no separate runtime dependency is needed.

A missing library throws `Math::RiceMath::CubicEos::Error::LibraryNotFound`.

## API

Arguments use SI units: temperatures in K, pressures in Pa and molar volumes in m^3/mol.
For `z_roots` and `z_phase`, `a` and `b` are the dimensionless reduced parameters A and B.
The phase selector is 0 (liquid), 1 (vapor) or 2 (stable).

A family is 0 (van der Waals), 1 (SRK), 2 (PR) or 3 (PR78). A component is a hash ref
`{ tc, pc, omega }`. A mixture is a hash ref `{ family, comps, kij }` with `kij` a flat row-major
array ref or undef. A vector is an array ref. `work` needs 3 entries per component and is accepted
by the residual and pressure functions, which ignore it. Output array refs are filled in place and
only on success.

| Function | Arguments | Result |
| --- | --- | --- |
| `omega_a`, `omega_a_f32` | `family` | number |
| `omega_b`, `omega_b_f32` | `family` | number |
| `m_factor`, `m_factor_f32` | `family omega` | number |
| `alpha`, `alpha_f32` | `family omega tr` | number |
| `pure_a`, `pure_a_f32` | `family comp t` | number |
| `pure_da_dt`, `pure_da_dt_f32` | `family comp t` | number |
| `pure_b`, `pure_b_f32` | `family comp` | number |
| `mixture_params`, `mixture_params_f32` | `mix x t work` | hash ref `{ a, b, da_dt }` |
| `mixture_d2a_dt2`, `mixture_d2a_dt2_f32` | `mix x t work` | number |
| `rachford_rice`, `rachford_rice_f32` | `z k` | number |
| `phase_compositions`, `phase_compositions_f32` | `z k v x y` | hash ref `{ x, y }` |
| `residual_enthalpy`, `residual_enthalpy_f32` | `mix x t p z work` | number |
| `residual_entropy`, `residual_entropy_f32` | `mix x t p z work` | number |
| `residual_gibbs`, `residual_gibbs_f32` | `mix x t p z work` | number |
| `z_roots`, `z_roots_f32` | `family a b` | hash ref `{ count, z }` |
| `z_phase`, `z_phase_f32` | `family a b phase` | number |
| `pressure`, `pressure_f32` | `mix x t v work` | number |
| `translated_volume`, `translated_volume_f32` | `x c v` | number |
| `ln_phi_shift`, `ln_phi_shift_f32` | `c t p` | number |
| `wilson_k`, `wilson_k_f32` | `comp t p` | number |
| `wilson_ln_k`, `wilson_ln_k_f32` | `comp t p` | number |
| `wilson_pressure`, `wilson_pressure_f32` | `comp t` | number |
| `wilson_bubble_pressure`, `wilson_bubble_pressure_f32` | `comps x t` | number |
| `wilson_dew_pressure`, `wilson_dew_pressure_f32` | `comps y t` | number |
| `wilson_bubble_temperature`, `wilson_bubble_temperature_f32` | `comps x p` | number |
| `wilson_dew_temperature`, `wilson_dew_temperature_f32` | `comps y p` | number |
| `wilson_vapor_fraction`, `wilson_vapor_fraction_f32` | `comps z t p k` | number |
| `wilson_flash`, `wilson_flash_f32` | `comps z t p k x y` | number |
| `ln_phi`, `ln_phi_f32` | `mix x t p z work out` | array ref (the `out` argument) |
| `tangent_plane_distance`, `tangent_plane_distance_f32` | `mix z w t p work` | number |
| `stability_test`, `stability_test_f32` | `mix z t p work out` | number |
| `saturation_pressure`, `saturation_pressure_f32` | `family comp t` | number |
| `saturation_z`, `saturation_z_f32` | `family comp t` | array ref `[ z_liquid, z_vapor ]` |
| `saturation_temperature`, `saturation_temperature_f32` | `family comp p` | number |
| `bubble_pressure`, `bubble_pressure_f32` | `mix x t work y` | number |
| `dew_pressure`, `dew_pressure_f32` | `mix y t work x` | number |
| `pt_flash`, `pt_flash_f32` | `mix z t p work x y` | hash ref `{ v, z_liquid, z_vapor, phase, iterations }` |

## Errors

A non-zero code of the C library throws an object of a subclass of
`Math::RiceMath::CubicEos::Error`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`
or `UnknownError`. The object has the accessors `status`, `kind`, `kind_name`, `field`, `reason`,
`position`, `set` and the number fields `expected`, `found`, `index`, `expected_value` and
`found_value`. Catch it with `eval` and test it with `->isa`, as the example does.

## Lint and tests

The gate runs these steps for every `.pm`, `.t`, `.pl` file and `Makefile.PL` under `perl/`:

- `perl -c` and `podchecker`;
- `perlcritic --profile perl/.perlcriticrc` (severity 3);
- `perltidy --profile=perl/.perltidyrc -st` with no change;
- `prove -I perl/lib -r perl/t`, which replays the fixtures, runs the example and checks the dist.

When FFI::Platypus 2.00 is unavailable, the gate skips compilation of files that import it,
directly or through the binding or fixture replay helper, and skips `prove`. Compilation of
independent files and POD checks still run. Test files also need Test2::V0 for compilation.
Missing optional lint tools are reported as skipped.

A lint exception needs a named policy and a reason, on one line:

```text
## no critic (Policy::Name) -- reason
```

## Example

Run `perl -I perl/lib perl/examples/example.pl` after setup. The five calls cover pure parameters,
roots, Wilson estimates, phase splitting and volume translation. A final call demonstrates an error.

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
