# Math::RiceMath::CubicEos

This module calculates cubic equations of state: Soave-Redlich-Kwong,
Peng-Robinson and related families. It gives alpha functions, mixture
parameters, compressibility roots, residual properties, fugacity,
saturation, stability and flash results.

The module calls a native C library through FFI::Platypus.
Prebuilt C archives are at <https://github.com/ricemath/ricemath-cubic-eos/releases>.

## Install

    cpanm Math::RiceMath::CubicEos

Set `RICEMATH_CUBICEOS_LIB` to the full path of the native library.
The file is `libricemath_cubic_eos_capi.so` on Linux,
`libricemath_cubic_eos_capi.dylib` on macOS and
`ricemath_cubic_eos_capi.dll` on Windows.

## Example

    use strict;
    use warnings;
    use Math::RiceMath::CubicEos qw( omega_a );

    printf "omega_a PR: %.4f\n", omega_a(2);

Run it with `RICEMATH_CUBICEOS_LIB` set.

## Mixing functions

- `mixture_check($mix)` validates a mixture hash and returns no value on success.
- `kij_value($n, $kij, $i, $j, $t)` evaluates an asymmetric interaction pair at temperature in K.
- `ge_params($method, $family, $comps, $kij, $x, $t, $ge, $ln_gamma)` returns `[a, b]` for mixing rule 0, 1 or 2.
- `ge_ln_phi($method, $family, $comps, $kij, $x, $t, $p, $phase, $ge, $ln_gamma, $out)` fills the n+1 output slots with log fugacity coefficients and Z.

`$kij` has optional row-major `a`, `b` and `c` arrays for `a + b*t + c/t`.
Each array is empty or has the same length as the others. These four functions
use double precision. Invalid inputs throw an error object.
Envelope wrappers allocate their own buffers and return Perl records.

## More

See [docs/perl.md](https://github.com/ricemath/ricemath-cubic-eos/blob/HEAD/docs/perl.md).
Licence: MIT OR Apache-2.0.
