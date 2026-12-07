Mutants not caught before this row: 89; killed by this row (checked by hand): 2; listed as equivalent: 4; not yet classified: 83.

# Mutants of `src/fugacity.rs`, row 5

The tests are in `tests/mutants_5_fugacity.rs`. This session could not run `cargo mutants` (the run
needs an approval that the session did not have). The table "Killed" holds only mutants that were
made by hand, run against the row tests, and undone. The other 83 listed mutants are not classified
yet; a continuation must run the cargo-mutants command of the row and classify them.

## Killed (made by hand and run)

| Location | Mutation | Test that fails |
|---|---|---|
| `stability_trial`, `let ratio = (wi / (zi / sz)).ln()` | outer `/` to `*` | `stable_three_component_feeds_are_exactly_trivial` |
| `saturation_temperature`, `if !(t > lo && t < hi)` | delete `!` | `saturation_temperature_guarded_start` |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| `saturation_pressure`, `let phi = \|z\| ((z - T::ONE) ...` | `-` to `+` | The result is used only as `phi(zl) - phi(zv)`, so the constant `-1` or `+1` cancels. |
| `saturation_pressure`, `let phi = \|z\| ((z - T::ONE) ...` | `-` to `/` | `z / 1` equals `z - 1` plus the constant 1, which cancels in `phi(zl) - phi(zv)`. |
| `feed_potential`, `if zi > T::ZERO` | `>` to `>=` | A `d` entry for `zi == 0` is read only under a `zi > 0` guard (`stability_trial`) or after the `zi <= 0` error (`tangent_plane_distance`). |
| `stability_trial`, `if change > delta` | `>` to `>=` | When `change == delta`, assigning `delta = change` does not change `delta`. |

## Real-code finding (not fixed in this row)

`saturation_pressure` at very low reduced temperature (for example Srk or Pr, `omega` 0.011,
`t = 0.01 tc` in f64, or `omega` 1.2, `t = 0.2 tc` in f32) returns the lower bracket
`pc * exp(-ln(MAX) / 2)` instead of an equal-fugacity pressure: the liquid and vapor `phi`
differ by about 4e15 eps. The bisection branch moves `lo` up only while one root exists, and
the solver returns when the Newton step is tiny without checking the fugacity gap.
