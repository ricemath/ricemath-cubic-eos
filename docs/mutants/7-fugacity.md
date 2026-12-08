Mutants not caught before this row: 62; killed by this row: 2 (checked); listed as equivalent: 19; expected killed but not run: 9; not yet classified: 32.

# Mutants of `src/fugacity.rs`, row 7

The tests are in `tests/mutants_7_fugacity.rs`. This session could not run `cargo mutants`: the
command needs an approval that the session did not have. A mutant is "killed" here only when it was
made by hand and a row test failed, or when a test checks its value directly. Lines are those of the
row list (base commit); find each place by its function and operator.

## Killed

| Location | Mutation | Test that fails |
|---|---|---|
| 415 `saturation_pressure`, `let next = lp - step` | `-` to `+` | `pure_saturation_tight_against_fixture` (made by hand: worst `t` error 4.5 eps, limit 4; real code 3.5) |
| 559 `SATURATION_WORK = MIX_WORK + 3` | `+` to `*` | `saturation_work_is_mix_work_plus_three` (`MIX_WORK * 3 == MIX_WORK + 3` only for `MIX_WORK = 1.5`) |

## Expected killed, not run

| Location | Mutation | Test meant to kill it |
|---|---|---|
| 384 `saturation_pressure`, `hi - T::MAX.ln() * T::HALF` | `*` to `+`, `*` to `/` | `saturation_pressure_low_temperature_bracket_f64` / `_f32`: the lower bracket moves below `pc / sqrt(MAX)` |
| 386 `saturation_pressure`, `!lp.is_finite() \|\| lp <= lo \|\| lp >= hi` | both `\|\|` to `&&` | same tests: a Wilson start below `lo` is no longer reset |
| 387 `saturation_pressure`, `(lo + hi) * T::HALF` | `+` to `-`, `*` to `+`, `*` to `/` | same tests: the reset start falls below `lo` |
| 395 `saturation_pressure`, `r.a.is_finite() && r.b.is_finite() && r.b > 0` | col 30 and col 49 `&&` to `\|\|` | `saturation_pressure_unrepresentable_parameters`: at `t = 1e-300`, `r.a` is infinite and `r.b` finite |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| 147 `feed_potential`, `zi > T::ZERO` | `>` to `>=` | A `d` entry for `zi == 0` is read only under a `zi > 0` guard or after the `zi <= 0` error. |
| 240 `stability_trial`, `change > delta` | `>` to `>=` | When `change == delta`, `delta = change` does not change `delta`. |
| 263 `stability_trial`, `trivial < 1e-6` | `<` to `<=` | A sum of squared logarithms equal to the double nearest `1e-6` is not reachable on purpose. |
| 331 `stability_test`, `(zi / sz) * k` | `/` to `*` | `stable_phi` uses only the normalized trial, and the first step overwrites each amount; checked by hand, no test fails. |
| 331 `stability_test`, `(zi / sz) / k` | `/` to `*` | Same reason as the line above (the liquid trial). |
| 334 `stability_test`, `tm < best` | `<` to `<=` | Equal distances from both trials write the same `best`; for a trivial trial both write the normalized feed. |
| 395 `saturation_pressure`, `r.b > T::ZERO` | `>` to `>=` | `r.b = omega_b (tc / t)(p / pc)` with `p >= pc / sqrt(MAX)` cannot be zero for finite `r.b`. |
| 411 `saturation_pressure`, `roots.count > 1` | `>` to `>=` | With one root `zv` is `zl`, so `zv > zl` is false. |
| 411 `saturation_pressure`, `count > 1 && zv > zl` | `&&` to `\|\|` | `zv > zl` is possible only when `count > 1`, since `zv` falls back to `zl`. |
| 411 `saturation_pressure`, `zv > zl` | `>` to `>=` | `z_roots` returns distinct roots when `count > 1`, so `zv == zl` does not occur. |
| 412 `saturation_pressure`, `(z - T::ONE)` in `phi` | `-` to `+` | Only `phi(zl) - phi(zv)` is used, so the constant cancels. |
| 412 `saturation_pressure`, `(z - T::ONE)` in `phi` | `-` to `/` | `z / 1` differs from `z - 1` by the constant 1, which cancels in `phi(zl) - phi(zv)`. |
| 419 `saturation_pressure`, `g > T::ZERO` | `>` to `>=` | `g == 0` gives `step == 0`, which returns at line 416 first. |
| 434 `saturation_pressure`, `zl / r.b > xc` | `>` to `>=` | Equality of a root ratio with the critical ratio `xc` only moves the bisection by one side at one point of measure zero. |
| 517 `saturation_temperature`, `t < hi` | `<` to `<=` | For `omega` in `[-1, 3]` and `p < pc` the start is `tc / d` with `d > 1`, so `t == tc` does not occur. |
| 542 `saturation_temperature`, `residual > T::ZERO` | `>` to `>=` | `residual == 0` gives `step == 0`, which returns at line 539 first. |
| 674 `mix_pressure`, `(difference + norm).abs() > residual` | `>` to `>=` | When equal, `residual` is set to the same value. |
| 677 `mix_pressure`, `delta > change` | `>` to `>=` | When equal, `change` is set to the same value. |
| 680 `mix_pressure`, `log.abs() < 1e-4` | `<` to `<=` | A converged `ln K` equal to the double nearest `1e-4` is not reachable on purpose. |

## Not yet classified

These mutants change only the path of a bracketed iteration (start value, step direction or a
stop test); the result stays near the root, and no row test was run against them. A continuation
must run the row's cargo-mutants command and kill or classify each one.

| Location | Mutations |
|---|---|
| 382 `saturation_pressure`, `xc` | `+` to `-` |
| 416 `saturation_pressure`, stop test | `\|\|` to `&&` |
| 516 `saturation_temperature`, start estimate | col 17 `/` to `*`; col 27 `-` to `+`, `/`; col 37 `-` to `+`, `/`; col 75 `*` to `+`, `/`; col 85 `+` to `*`, `-` (9) |
| 517 `saturation_temperature`, start guard | col 12 `>` to `<`; col 22 `<` to `==`, `>` (3) |
| 535 `saturation_temperature`, `dh` | col 72 `-` to `+` |
| 538 `saturation_temperature`, `t - step` | `-` to `+`, `/` (2) |
| 547 `saturation_temperature`, Newton guard | col 21 `>` to `==`, `>=`; col 34 `<` to `<=`, `==`, `>` (5) |
| 667 `mix_pressure`, `norm` | delete `-` |
| 674 `mix_pressure`, residual | col 28 `+` to `*`, `-`; col 42 `>` to `<`, `==` (4) |
| 675 `mix_pressure`, residual | `+` to `*`, `-` (2) |
| 677 `mix_pressure`, `delta > change` | `>` to `<`, `==` (2) |
| 690 `mix_pressure`, stop test | col 57 `&&` to `\|\|` |

## Real-code finding (not fixed in this row)

None new. The row-5 finding on `saturation_pressure` at very low reduced temperature still holds;
`saturation_pressure_low_temperature_bracket_*` only checks that the result stays in the bracket.
