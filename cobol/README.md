# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

COBOL calls the C library directly with `CALL`. There is no wrapper layer: the copybooks in `copy/` give the status
codes and the record layouts, and the C header `capi/include/ricemath_cubiceos.h` gives the arguments.
Use `BY VALUE` for numbers, `BY REFERENCE` for records and tables. All numbers are `COMP-2` (f64).
Every call returns a status in `RETURNING`. A status other than 0 is an error: the result is not written, and
`RM-ERROR-DETAIL` names the field. A COBOL program goes on after an error; no error crosses the call.

## Alpha, mixing-rule, kij and stable-flash functions

| C name | Inputs | Result | Errors |
|---|---|---|---|
| `rm_cubiceos_alpha_derivs` | form (0 RK, 1 Twu, 2 Mathias-Copeman), f1, f2, f3, Tc (K), T (K), `OUT(3)` | alpha, d alpha/dT, d2 alpha/dT2 | form not 0 to 2, T or Tc not above 0 |
| `rm_cubiceos_pure_a_derivs` | family, form, f1, f2, f3, `RM-COMPONENT`, T (K), `OUT(3)` | a(T), da/dT, d2a/dT2 in Pa m6/mol2 | T not above 0, bad family or form |
| `rm_cubiceos_pressure_alpha` | family, form, f1, f2, f3, component, T (K), V (m3/mol) | P (Pa) | V not above the covolume |
| `rm_cubiceos_z_alpha` | family, form, f1, f2, f3, component, T (K), P (Pa), phase | Z | P not above 0, bad phase |
| `rm_cubiceos_ln_phi_alpha` | as `z_alpha` | ln phi | as `z_alpha` |
| `rm_cubiceos_mixture_pressure_alpha` | `RM-MIXTURE`, forms (4 numbers per component: form, f1, f2, f3), x, T, V | P (Pa) | forms table too short, x not summing to 1 |
| `rm_cubiceos_mixture_z_alpha` | mixture, forms, x, T, P, phase | Z | as above |
| `rm_cubiceos_mixture_ln_phi_alpha` | mixture, forms, x, T, P, phase, `OUT(n + 1)` | ln phi of each component, then Z | as above, output table too short |
| `rm_cubiceos_ge_params` | method (0 vdW, 1 Huron-Vidal, 2 Wong-Sandler), family, components, kA, kB, kC (n x n tables), x, T, gE, ln gamma | mixture a and b | bad method, length mismatch |
| `rm_cubiceos_ge_ln_phi` | as `ge_params`, with P and phase | ln phi of each component | as `ge_params` |
| `rm_cubiceos_kij_value` | n, kA, kB, kC, table length, i, j (0-based), T | kA + kB T + kC / T | index outside the table |
| `rm_cubiceos_pt_flash_stable` | mixture, z, T, P, x, y | `RM-FLASH` record, x and y | T or P not above 0, bad z |

The row `ln_phi_ge` of the fixture gives the value of `ge_ln_phi`, and `vdw_asym_params` and its kin give `ge_params`.

## Mixture, saturation, stability and Wilson functions

These 16 functions have no wrapper: call the C export by name, as for the functions above. Pass `RM-MIXTURE` (built
as in `examples/example.cob`) or a table of `RM-COMPONENT` entries `BY REFERENCE`, lengths `BY VALUE` as
`BINARY-C-LONG UNSIGNED`, and the other numbers `BY VALUE` as `COMP-2`. Units: T in K, P in Pa, V in m3/mol,
Z and compositions without a unit, enthalpy in J/mol, entropy in J/(mol K), Gibbs energy in J/mol. Every call returns
a status; a status other than 0 is an error and no result is written (kind 1 is invalid input and its status is
`kind + 256 * (position + 1)`, kind 2 is no value).

| C name (after `rm_cubiceos_`) | Inputs | Result | Errors |
|---|---|---|---|
| `mixture_params` | mixture, x, n, T, work (6n), work length, `RM-MIX-PARAMS` | a (Pa m6/mol2), b (m3/mol), da/dT | T not above 0, bad x, short work |
| `mixture_d2a_dt2` | mixture, x, n, T, work (6n), work length, result | d2a/dT2 | as `mixture_params` |
| `residual_enthalpy`, `residual_entropy`, `residual_gibbs` | mixture, x, n, T, P, Z, result | the residual property | T, P or Z not above 0, bad x |
| `phase_compositions` | z, n, K, n, vapor fraction, x, y, n | liquid x and vapor y | K or z of another length, bad fraction |
| `tangent_plane_distance` | mixture, z, n, trial w, n, T, P, result | the distance (no unit) | bad z or w, T or P not above 0 |
| `stability_test` | mixture, z, n, T, P, trial table, n, tm | tm and the trial composition | as above, short table |
| `bubble_pressure`, `dew_pressure` | mixture, feed, n, T, other phase, n, result | P (Pa) and the other phase | bad feed or T, no value |
| `wilson_bubble_pressure`, `wilson_dew_pressure` | components, n, feed, n, T, result | P (Pa) | bad feed or T |
| `wilson_bubble_temperature`, `wilson_dew_temperature` | components, n, feed, n, P, result | T (K) | bad feed or P, no value |
| `wilson_flash` | components, n, z, n, T, P, K, x, y, n, result | vapor fraction, K, x and y | no two-phase root, bad T or P |
| `wilson_vapor_fraction` | components, n, z, n, T, P, K, n, result | vapor fraction and K | as `wilson_flash` |

`examples/saturation.cob` calls `wilson_bubble_pressure` and `wilson_vapor_fraction` for methane and n-butane and
sends T = 0; its output is:

```text
status +0000000000 bubble pressure (Pa) 06721246.6365
status +0000000000 vapor fraction 00000000.2745
status +0000001281 for T = 0 (invalid input)
```

`tests/functions.cob` (with `tests/rmfn.c`) replays all rows of these functions in `tests/data/` and
`tests/fixtures/values.tsv` at the bounds of the Rust tests, with the rows of invalid input; its output is
`FUNCTIONS OK`. `tools/gate.sh` runs `tests/run.sh`, and it fails when `cobc` (GnuCOBOL 3 or later) is missing.

## Measured inputs (-U calls)

The plain calls above do not change. For inputs that carry a standard deviation, copy `RMUNCERT.cpy` in
WORKING-STORAGE and `RMUNCERTP.cpy` in the PROCEDURE DIVISION (after your last paragraph). `RMUNCERTP.cpy` has one
paragraph per function with a C `_propagate` form, named `RM-<NAME>-U` (for example `RM-WILSON-K-U`). Each paragraph
calls `rm_cubiceos_<name>_propagate` with the arrays passed `BY REFERENCE`.

1. Fill `RMU-VALUE(1..n)` and `RMU-SD(1..n)` in plain input order (a component is Tc, Pc, omega, then the other
   inputs). Standard deviations are in the units of the input. An exact input has deviation 0.
2. Fill the exact arguments `RMU-FAMILY`, `RMU-FORM`, `RMU-F1` to `RMU-F3` and `RMU-PHASE` when the plain call has them.
3. For linked inputs fill `RMU-CORR` (row-major n x n) and set `RMU-CORR-ON` to 1. Without it the correlation is the identity.
4. `PERFORM RM-<NAME>-U`. `RMU-STAT` is 0 on success. A status other than 0 is `kind + 256 * (input position + 1)`:
   kind 7 is a negative, infinite or NaN deviation (`RM-ED-FIELD` names `std_dev`), 9 means no output is available,
   and the other kinds are the plain error kinds with the plain reason.
5. Read `RMU-OUT-VALUE`, `RMU-OUT-SD` and the gradient `RMU-GRAD` (row-major, outputs x inputs). `RMU-NOTE(k)` is the
   note of output k: 0 is normal; otherwise kind 1 (`near_limit`) or 2 (`unavailable`) and the 1-based input position
   that caused it. `MOVE` it to `RMU-NOTE-IN` and `PERFORM RM-NOTE-TEXT-U` to get the text in `RMU-NOTE-LINE`.

A `near_limit` note is a success: the results are complete. The nominal values are the same bits as the plain call.
Compile with `cobc -x -free -static`. `examples/uncertain.cob` shows paired plain and -U calls, notes, errors and a
jump. The copybooks are written by `python3 tools/gen_cobol_uncertain.py`.

## Tests

`tests/reference.cob` replays every row of `tests/data/alpha.tsv` and `tests/data/mixing_ge.tsv` (read in place) at the
tolerance of the Rust tests (1e-9 relative), checks `kij_value` against A + B T + C / T, checks that `pt_flash_stable`
and `pt_flash` agree on a two-phase state, and sends one invalid input to each of the 12 functions.
`tests/rmref.c` reads the files for it. Run `tests/run.sh <results.tsv> <libricemath_cubic_eos_capi.a>`; the folder of
the data files can be set with `RICEMATH_CUBIC_EOS_DATA`.

The example output of these calls is the output of that test: `REFERENCE OK`.
