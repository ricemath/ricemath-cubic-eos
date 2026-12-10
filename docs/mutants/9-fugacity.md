Mutants not caught before this row: 43; killed by this row: 30; listed as equivalent: 13 (8 by a code fact; 5 are boundary cases with no known input, not proven equal).

# Mutants of `src/fugacity.rs`, row 9

The killing tests are in `tests/mutants_9_fugacity.rs` and in the test module of `src/fugacity.rs`.
The kills were checked with cargo-mutants 27.1.0 on the listed lines, running only those tests.

## Equivalent by a code fact

| Location | Mutation | Reason |
|---|---|---|
| 147 `feed_potential` | col 21 `>` to `>=` | A `d` entry for `zi == 0` is read only under a `zi > 0` guard or after the `zi <= 0` error. |
| 240 `stability_trial` | col 27 `>` to `>=` | When `change == delta`, the assignment leaves `delta` as it was. |
| 411 `saturation_pressure` | col 24 `>` to `>=` | With one root `zv` is `zl`, so `zv > zl` is false. |
| 411 `saturation_pressure` | col 28 `&&` to `\|\|` | `zv > zl` can hold only when `count > 1`, because one root gives `zv == zl`. |
| 419 `saturation_pressure` | col 18 `>` to `>=` | `g == 0` gives `step == 0`, which returns at the stop test before this line. |
| 542 `saturation_temperature` | col 21 `>` to `>=` | `residual == 0` gives `step == 0` (`zv > zl` after a pressure solve), which returns at the stop test before this line. |
| 674 `mix_pressure` | col 42 `>` to `>=` | When the two are equal, `residual` is set to the value it has. |
| 677 `mix_pressure` | col 22 `>` to `>=` | When the two are equal, `change` is set to the value it has. |

## Boundary cases with no known input (not proven equal)

A test could tell these from the real code at an exact floating-point equality. A search over pure
and binary states in `f32` and `f64` found no state that changes the result.

| Location | Mutation | Reason |
|---|---|---|
| 334 `stability_test` | col 15 `<` to `<=` | It differs only if both trials give the same `tm` bits and different compositions. |
| 411 `saturation_pressure` | col 34 `>` to `>=` | It differs only if `z_roots` counts two or more roots whose first and last are equal. |
| 434 `saturation_pressure` | col 25 `>` to `>=` | It differs only if a single root gives `zl / B` equal to `xc` bit for bit. |
| 547 `saturation_temperature` | col 21 `>` to `>=` | It differs only if a Newton step lands exactly on the older lower bracket. |
| 680 `mix_pressure` | col 34 `<` to `<=` | It differs only if `\|ln K\|` equals the value of `1e-4` bit for bit. |

## Notes on the real code (not changed in this row)

- `saturation_temperature` (stop test, line 539) returns `NoConvergence` for some valid pressures
  near `pc`, where a changed start estimate converges (example: van der Waals, `tc` 190.6 K,
  `pc` 4.6 MPa, `omega` -0.5, `p = 0.99999 pc`, `f64`).
- `mix_pressure` (stop test, line 690) returns `NoConvergence` for some dilute states where a
  looser test returns a pressure (example: SRK, methane 0.001 with hexane, 100 K, `f64`).
- The tests `mixture_pressure_requires_every_residual` and `saturation_temperature_stays_below_tc`
  expect `NoConvergence`. A later change that makes those states converge must replace them.
- Several killing states depend on the rounding path of the iteration. A change of the solver's
  order of operations can make such a test stop killing its mutant.
