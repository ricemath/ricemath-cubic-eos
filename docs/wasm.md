# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
|---|---|---|
| 1 | The module `wasm/` (crate `ricemath-cubic-eos-wasm`, not published): plain C ABI, 37 calls | done |
| 2 | The JavaScript wrapper | open |
| 3 | The gate step: types check and fixture replay | open |
| 4 | The document and the example | open |

## Module ABI

The module has no import and no `wasm-bindgen`. All numbers are f64. The f32 call rounds each
argument to f32 first and gives the f32 result as f64. An address is a `u32` offset in the linear
memory of the module. A function number is the index in the table below.

Call order: `rm_cubiceos_wasm_args(count)` gives the address of `count` f64 values (the argument
list, set to zero); write the arguments there; call `rm_cubiceos_wasm_call(function)` or
`rm_cubiceos_wasm_call_f32(function)`; on status 0 read `rm_cubiceos_wasm_result_len()` f64 values
at `rm_cubiceos_wasm_result_ptr()`. Any call of `args` or `call` can move the memory: read the
addresses again after each call.

| Export | Meaning |
|---|---|
| `rm_cubiceos_wasm_args(count) -> u32` | sets the argument list; 0 above 16777216 values |
| `rm_cubiceos_wasm_call(function) -> i32` | f64 call, status |
| `rm_cubiceos_wasm_call_f32(function) -> i32` | f32 call, status |
| `rm_cubiceos_wasm_result_ptr() -> u32`, `rm_cubiceos_wasm_result_len() -> u32` | the result list (empty after a fault) |
| `rm_cubiceos_wasm_error_ptr() -> u32` | the `RmCubiceosErrorDetail` struct of the C library (`docs/c-api.md`) of the last call |
| `rm_cubiceos_wasm_function_count() -> u32` | 37 |
| `rm_cubiceos_wasm_function_name(function) -> u32` | null-terminated name, or 0 |
| `rm_cubiceos_wasm_status_name(status) -> u32` | null-terminated status name |
| `rm_cubiceos_wasm_version() -> u32` | null-terminated version |

Status: 0 is no error. A core error gives the C code of `capi/` (`kind + 256 * (position + 1)`,
kind 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`; the position is that of the argument in
the table of parameter names of the function, with `mixture` for the mixture block). 100 is
`bad_call` (`RM_CUBICEOS_WASM_BAD_CALL`): a wrong count of values, an unknown function number, a
code that is no whole number or no valid code, or a list above 16777216 values. After a status
other than 0 the result list is empty. The error detail struct is the one of the C library (field
`code`, null-terminated `field` and `reason`).

Record layout of the argument list (a value is one f64):

- `family`: the code 0 to 3 (`capi/`). `phase`: 0 liquid, 1 vapor, 2 stable.
- `comp`: `tc, pc, omega`. `comps`: `n`, then `n` comps.
- `mix`: `family`, `n`, `n` comps, `m`, `m` kij values (`m` is 0 or `n * n`). Then `x`, `y`, `z`, `w`
  have `n` values, taken from the mixture. The `work` and output slices are inside the module.
- Where two slices meet (functions 9, 10, 17) a length `n` comes first and both have `n` values.

Function numbers, arguments and results:

| No | Function | Arguments | Result |
|---|---|---|---|
| 0 | `omega_a` | family | value |
| 1 | `omega_b` | family | value |
| 2 | `m_factor` | family, omega | value |
| 3 | `alpha` | family, omega, tr | value |
| 4 | `pure_a` | family, comp, t | value |
| 5 | `pure_da_dt` | family, comp, t | value |
| 6 | `pure_b` | family, comp | value |
| 7 | `mixture_params` | mix, x, t | a, b, da_dt |
| 8 | `mixture_d2a_dt2` | mix, x, t | value |
| 9 | `rachford_rice` | n, z, k | value |
| 10 | `phase_compositions` | n, z, k, v | x, y |
| 11 | `residual_enthalpy` | mix, x, t, p, z | value |
| 12 | `residual_entropy` | mix, x, t, p, z | value |
| 13 | `residual_gibbs` | mix, x, t, p, z | value |
| 14 | `z_roots` | family, a, b | count, z0, z1, z2 |
| 15 | `z_phase` | family, a, b, phase | value |
| 16 | `pressure` | mix, x, t, v | value |
| 17 | `translated_volume` | n, x, c, v | value |
| 18 | `ln_phi_shift` | c, t, p | value |
| 19 | `wilson_k` | comp, t, p | value |
| 20 | `wilson_ln_k` | comp, t, p | value |
| 21 | `wilson_pressure` | comp, t | value |
| 22 | `wilson_bubble_pressure` | comps, x, t | value |
| 23 | `wilson_dew_pressure` | comps, y, t | value |
| 24 | `wilson_bubble_temperature` | comps, x, p | value |
| 25 | `wilson_dew_temperature` | comps, y, p | value |
| 26 | `wilson_vapor_fraction` | comps, z, t, p | value |
| 27 | `wilson_flash` | comps, z, t, p | v, x, y |
| 28 | `ln_phi` | mix, x, t, p, z | ln phi (n values) |
| 29 | `tangent_plane_distance` | mix, z, w, t, p | value |
| 30 | `stability_test` | mix, z, t, p | tm, then n values |
| 31 | `saturation_pressure` | family, comp, t | value |
| 32 | `saturation_z` | family, comp, t | z liquid, z vapor |
| 33 | `saturation_temperature` | family, comp, p | value |
| 34 | `bubble_pressure` | mix, x, t | p, y |
| 35 | `dew_pressure` | mix, y, t | p, x |
| 36 | `pt_flash` | mix, z, t, p | phase code, v, z_liquid, z_vapor, iterations, x, y |

The order of the table is the order of the rows of the chain. The C library has exports for 27 of
these functions; the numbers follow the table, not the order of its export lines.
