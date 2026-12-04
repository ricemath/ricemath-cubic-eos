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
| `rm_cubiceos_saturation_z` | `saturation_z(family, comp, t)` | `z_liquid`, `z_vapor` (1) |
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
