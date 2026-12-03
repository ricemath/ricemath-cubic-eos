# C library

`capi/` is a thin layer over the Rust crate: it has no formula of its own.
Each result is that of the Rust function, and each float has the same bits.
It uses stack arrays, no allocation and no state. It is not published.
The generated [header](../capi/include/ricemath_cubiceos.h) gives all parameter lists;
`python3 -I tools/gen_capi.py` generates it from `capi/src/lib.rs`.

## Build and link

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-cubic-eos-capi
```

On Linux, compile and link your `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm
./a.out
```

Or use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cubic_eos_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

For firmware, install the target first, then build a no_std static library as in the gate:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-cubic-eos-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

This library has its own panic handler that loops. Firmware links one Rust static library only.

## Names, inputs and storage

`rm_cubiceos_<function>` uses f64 (`double`); its `_f32` form uses f32 (`float`).
Slices are a pointer and a length (`size_t`). Counts and indexes use `size_t`.
Mixtures point to caller arrays, have at most `RM_CUBICEOS_MAX_COMPONENTS` (64)
components, and are checked in each call. A null `kij` with `kij_len` 0 means no interactions.
Otherwise `kij` is a row-major symmetric n by n array with zero diagonal and entries less than 1.
Feed fractions are used as `x_i / sum(x)`; inputs must be finite, fractions nonnegative
with positive sum, and temperatures, pressures and critical constants positive.
The core input rules apply, including omega in [-1, 3] and a positive alpha root factor.

Both precisions have these structs (append `_f32` for float fields):

| Struct, prefixed `rm_cubiceos_` | Fields and meaning |
|---|---|
| `component` | `tc` (K), `pc` (Pa), `omega` (dimensionless) |
| `mixture` | `comps`, `comps_len`, `kij`, `kij_len`, `family` (int32_t) |
| `mix_params` | `a` (Pa m^6/mol^2), `b` (m^3/mol), `da_dt` (Pa m^6/(mol^2 K)) |
| `reduced_values` | `a`, `b`: dimensionless A and B |
| `roots` | `count` (size_t), `z[3]`: real roots greater than B, ascending; unused entries zero |
| `flash` | `v`, `z_liquid`, `z_vapor`, `phase` (int32_t), `iterations` (uint32_t) |

The common `rm_cubiceos_error_detail` has the fields described below.
Flash `v` is the vapor fraction (NaN for a trivial solution); the roots are compressibility
factors, or the stable feed root for a single phase.

| Code family | Values (header macros have prefix `RM_CUBICEOS_`) |
|---|---|
| `FAMILY_` | 0 `VAN_DER_WAALS`, 1 `SRK`, 2 `PR`, 3 `PR78` |
| `PHASE_` | 0 `LIQUID`, 1 `VAPOR`, 2 `STABLE` |
| `FLASH_` | 0 `LIQUID`, 1 `VAPOR`, 2 `TWO_PHASE`, 3 `SINGLE` (trivial), -1 `UNKNOWN` |

## Functions and results

Each name below has the `rm_cubiceos_` prefix and an `_f32` form.
The 38 named functions include two stability functions exposed in the Rust `fugacity` module.
Use the generated header for parameter lists.

| Core module | Functions and result units |
|---|---|
| `eos` | `omega_a`, `omega_b`, `m_factor`, `alpha`: dimensionless; `pure_a`: Pa m^6/mol^2; `pure_da_dt`: Pa m^6/(mol^2 K); `pure_b`: m^3/mol |
| `mixing` | `mixture_check` (`Mixture::new`): validation only; `mixture_params`: a, b, da/dT in the units above; `mixture_d2a_dt2`: d2a/dT2 in Pa m^6/(mol^2 K^2); `reduced` (`MixParams::reduced`): dimensionless A, B |
| `roots` | `z_roots`, `z_phase`: dimensionless compressibility factors |
| `wilson` | `wilson_k`, `wilson_ln_k`: dimensionless; `wilson_pressure`: Pa; `wilson_bubble_pressure`, `wilson_dew_pressure`: Pa; `wilson_bubble_temperature`, `wilson_dew_temperature`: K; `wilson_vapor_fraction`, `wilson_flash`: dimensionless vapor fraction, with the K values (and x, y for the flash) in caller arrays; the component array is `comps` with `comps_len` |
| `volume` | `pressure`: Pa; `translated_volume`: m^3/mol; `ln_phi_shift`: dimensionless |
| `fugacity` | `ln_phi`: dimensionless array; `tangent_plane_distance`: dimensionless; `stability_test`: dimensionless distance and trial composition; `saturation_pressure`, `bubble_pressure`, `dew_pressure`: Pa (the last two also write the incipient composition); `saturation_temperature`: K; `saturation_z`: two dimensionless roots, liquid then vapor, written to `out` (valid for two values) |
| `residual` | `residual_enthalpy`, `residual_gibbs`: J/mol; `residual_entropy`: J/(mol K) |
| `rachford_rice` | `rachford_rice`: dimensionless vapor fraction; `phase_compositions`: dimensionless x and y arrays |
| `flash` | `pt_flash`: flash struct and dimensionless x and y arrays |

`stability_test` gives the distance in `tm` (negative means unstable) and the trial
composition in `out`. Fixture replay covers the named functions except
`tangent_plane_distance` and `stability_test`; separate Rust and C checks cover stability.
Only `rm_cubiceos_mixture_params` and `rm_cubiceos_mixture_d2a_dt2` (and their `_f32` forms) take caller `work`:
provide at least `RM_CUBICEOS_MIX_WORK * comps_len` entries (3 per component).
Other adapters keep scratch arrays on the stack, with the same 64-component limit.
Rust methods such as `Reduced::log_term`, `Reduced::ln_z_minus_b` and `Mixture::count`
are not exported: they are helpers or available from the C fields. Construction and
reduction are covered by `mixture_check` and `reduced`; this interface adds no formulas.

## Errors and ownership

Return code: 0, `kind + 256 * (position + 1)` (zero-based position), or kind alone.
For example, `pure_a` with `t = -1` returns 769 = 1 + 256 * (2 + 1).
`rm_cubiceos_error_kind(code)` extracts the kind; `rm_cubiceos_error_kind_name(code)`
returns its name even for a full positional code. Unknown kinds give `unknown`.
`rm_cubiceos_version()` returns the crate version. Returned strings are static and must not be freed.

| Kind | Name |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `no_value` |
| 3 | `no_convergence` |
| 4 | `null_pointer` |
| 5 | `panic` |
| 6 | `unknown_error` |

Look up the core error name in the C parameters first; otherwise tc, pc, omega
belong to comp or mixture, and comps, kij, family belong to mixture.
Inner-step z or x in pt_flash, tangent_plane_distance or stability_test also
selects the parameter of that name, when present.

| Core name | C parameter lookup |
|---|---|
| A name present in the C parameters | That parameter first |
| `tc`, `pc`, `omega` | `comp` or `mixture` |
| `comps`, `kij`, `family` | `mixture` (unless already a parameter) |
| Inner-step `z`, `x` in the three functions above | The parameter of that name, when present |
| No matching parameter | Kind alone |

### Caller-owned error details

`rm_cubiceos_error_detail` is size 208: `code`, `set`, `expected`, `found`, `index`,
`expected_value`, `found_value`, `field[32]`, `reason[128]` at offsets 0, 4, 8, 16, 24, 32, 40, 48, 80.
Numeric detail fields are valid only for set mask bits: `RM_CUBICEOS_DETAIL_EXPECTED` (1),
`FOUND` (2), `INDEX` (4), `EXPECTED_VALUE` (8), `FOUND_VALUE` (16), all with that prefix.
No core error of this version sets one. `field` is the core name (such as `tc`);
the code gives the C argument position (such as `comp`). `field` and `reason` are null-terminated UTF-8.
Outputs are written only on code 0, except detail: this caller-owned struct
may be null (never null_pointer); otherwise it is written once on every
outcome, all zero on success. Each call in progress owns one struct, with no overlap
with another argument.

Other pointers must be non-null even for length 0; the first null parameter wins.
A null `kij` with `kij_len` 0 means no interactions. Callers provide valid, aligned storage
for the stated lengths, and separate input, output and work arrays without overlap.
Failed calls preserve output markers (including work); std builds catch unwinding panics
and return kind 5. The no_std firmware handler loops instead.
No state: calls with separate outputs can run at the same time on any thread.
The only unsafe code is at the C boundary; the Rust core forbids unsafe code.

## Example

Build and run [capi/examples/example.c](../capi/examples/example.c) using the commands above
with that path in place of `prog.c`. The gate compares static and shared output with this block.

<!-- expected output of capi/examples/example.c -->
```text
pure_a 0.221928064710088
wilson_k 5.5803778528541
mixture_params 1.08182423974054 5.41847727488763e-05 -0.00195562777348593
pt_flash 2 0.216015949467019 14 0.241156093641489 0.976490251838746
pt_flash_f32 0.216029
pure_a(t=-1) 769 1 invalid_input 2 t
```
