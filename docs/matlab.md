# MATLAB and Octave functions

## Status

`ricemath.cubiceos` is not published on File Exchange or as an Octave package. It calls the
[C library](c-api.md) through one MEX gateway. The package contains no component database.
All component constants and interaction parameters are caller inputs.

## Build with Octave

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

`build_pkg(out_dir, mex_file)` returns the absolute archive path
`ricemath-cubiceos-0.1.0.tar.gz`. Its staging directory and archive stay under `out_dir`, which
must be outside the checkout. It removes staging on return or error. It copies the wrapper
functions, generated namespace, prebuilt MEX, DESCRIPTION, generated INDEX and both licences.
Python 3 is needed to query the generator's `--list` when building the archive. Installation needs
only Octave; no C or Rust compiler is needed then. The archive is specific to the OS,
architecture and Octave ABI of the supplied MEX. Rebuild for a different platform.
Use `pkg('uninstall', '-local', 'ricemath-cubiceos')` to remove the installed package.

## Build with MATLAB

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

## API

Prefix each call in the table with `ricemath.cubiceos.`. Each numeric C export shown also has an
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

| C export | MATLAB call and arguments | Result or result fields |
|---|---|---|
| `rm_cubiceos_alpha` | `alpha(family, omega, tr)` | Multiplier (1) |
| `rm_cubiceos_bubble_pressure` | `bubble_pressure(mixture, x, t)` | `y` vapor fractions, `out` pressure (Pa) |
| `rm_cubiceos_dew_pressure` | `dew_pressure(mixture, y, t)` | `x` liquid fractions, `out` pressure (Pa) |
| Gateway query (no C export) | `functions()` | Cell array of gateway names |
| `rm_cubiceos_ln_phi` | `ln_phi(mixture, x, t, p, z)` | ln φ vector (1) |
| `rm_cubiceos_ln_phi_shift` | `ln_phi_shift(c, t, p)` | ln φ correction (1) |
| `rm_cubiceos_m_factor` | `m_factor(family, omega)` | Factor (1) |
| `rm_cubiceos_mixture_check` | `mixture_check(mixture)` | Empty array on success |
| `rm_cubiceos_mixture_d2a_dt2` | `mixture_d2a_dt2(mixture, x, t)` | d²a/dT² (a/K²) |
| `rm_cubiceos_mixture_params` | `mixture_params(mixture, x, t)` | `a`, `b`, `da_dt` |
| `rm_cubiceos_omega_a` | `omega_a(family)` | Constant (1) |
| `rm_cubiceos_omega_b` | `omega_b(family)` | Constant (1) |
| `rm_cubiceos_phase_compositions` | `phase_compositions(z, k, v)` | `x`, `y` liquid/vapor fractions |
| `rm_cubiceos_pressure` | `pressure(mixture, x, t, v)` | Pressure (Pa) |
| `rm_cubiceos_pt_flash` | `pt_flash(mixture, z, t, p)` | `x`, `y`, `out` flash struct |
| `rm_cubiceos_pure_a` | `pure_a(family, comp, t)` | a |
| `rm_cubiceos_pure_b` | `pure_b(family, comp)` | b |
| `rm_cubiceos_pure_da_dt` | `pure_da_dt(family, comp, t)` | da/dT |
| `rm_cubiceos_rachford_rice` | `rachford_rice(z, k)` | Unconstrained vapor fraction (1) |
| `rm_cubiceos_reduced` | `reduced(params, t, p)` | `a`, `b` (dimensionless A, B) |
| `rm_cubiceos_residual_enthalpy` | `residual_enthalpy(mixture, x, t, p, z)` | Enthalpy (J/mol) |
| `rm_cubiceos_residual_entropy` | `residual_entropy(mixture, x, t, p, z)` | Entropy (J/(mol K)) |
| `rm_cubiceos_residual_gibbs` | `residual_gibbs(mixture, x, t, p, z)` | Gibbs energy (J/mol) |
| `rm_cubiceos_saturation_pressure` | `saturation_pressure(family, comp, t)` | Pressure (Pa) |
| `rm_cubiceos_saturation_temperature` | `saturation_temperature(family, comp, p)` | Temperature (K) |
| `rm_cubiceos_saturation_z` | `saturation_z(family, comp, t)` | Row vector `[z_liquid, z_vapor]` (1) |
| `rm_cubiceos_stability_test` | `stability_test(mixture, z, t, p)` | `out` trial fractions, `tm` distance (1) |
| `rm_cubiceos_tangent_plane_distance` | `tangent_plane_distance(mixture, z, w, t, p)` | Distance (1) |
| `rm_cubiceos_translated_volume` | `translated_volume(x, c, v)` | Shifted volume (m³/mol) |
| `rm_cubiceos_version` | `version()` | Version string |
| `rm_cubiceos_wilson_bubble_pressure` | `wilson_bubble_pressure(comps, x, t)` | Pressure (Pa) |
| `rm_cubiceos_wilson_bubble_temperature` | `wilson_bubble_temperature(comps, x, p)` | Temperature (K) |
| `rm_cubiceos_wilson_dew_pressure` | `wilson_dew_pressure(comps, y, t)` | Pressure (Pa) |
| `rm_cubiceos_wilson_dew_temperature` | `wilson_dew_temperature(comps, y, p)` | Temperature (K) |
| `rm_cubiceos_wilson_flash` | `wilson_flash(comps, z, t, p)` | `k`, `x`, `y`, `out` vapor fraction |
| `rm_cubiceos_wilson_k` | `wilson_k(comp, t, p)` | K ratio (1) |
| `rm_cubiceos_wilson_ln_k` | `wilson_ln_k(comp, t, p)` | ln K (1) |
| `rm_cubiceos_wilson_pressure` | `wilson_pressure(comp, t)` | Pressure (Pa) |
| `rm_cubiceos_wilson_vapor_fraction` | `wilson_vapor_fraction(comps, z, t, p)` | `k` ratios, `out` vapor fraction |
| `rm_cubiceos_z_phase` | `z_phase(family, a, b, phase)` | Selected Z (1) |
| `rm_cubiceos_z_roots` | `z_roots(family, a, b)` | `count`, `z` (ascending roots > B) |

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

## Bits

Every numeric result comes from the same Rust core through the C library, including f32.
Transcendental math uses `libm`; the wrappers add no equations. Replay compares result bits,
error codes and detail fields with the Rust results for both precisions. Convert inputs to
`single` before the call for f32 computation; converting a double result afterwards does not
reproduce f32 arithmetic. Printed decimal output below uses `%.12g` and does not show every bit.

## Lint and tests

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

## Example

The component constants are example inputs, not a property table. This is the complete
[script](../matlab/examples/example.m):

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

<!-- expected output of matlab/examples/example.m -->
```text
pure_a 0.202204636153
z_phase 0.807807927684
wilson_k 33.3902626872
rachford_rice 0.5
ln_phi_shift (single) -4.00907847506e-05
alpha error 769 invalid_input tr
```
