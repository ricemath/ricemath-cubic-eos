Mutants not caught before this row: 28; killed by this row: 24 (6 confirmed by hand mutation, 18 by reading; cargo-mutants was not rerun in this session); listed as equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| src/wilson.rs:212 `saturation_residual` | `>` to `>=` | A zero fraction gives `z = ln(0) + finite = -inf` (or NaN), and neither `-inf > peak` nor `NaN > peak` is true, so `peak` does not change. |
| src/wilson.rs:214 `saturation_residual` | `>` to `>=` | When `z == peak` the assignment stores the same value; a signed zero tie gives the same `z - peak` and the same `peak + ln(sum)` because `sum >= 1`. |
| src/wilson.rs:264 `saturation_temperature` | `>` to `>=` | When `u == hi` the assignment stores the same value. |
| src/wilson.rs:290 `saturation_temperature` | `>` to `>=` | When `r == 0` the test `r.abs() <= EPSILON` two lines lower returns `1 / u` at once, so the changed `lo` or `hi` is never read. |

Killed by `tests/mutants_4_wilson.rs`:

| Location | Mutation | Test |
|---|---|---|
| 207 col 13, 19, 23; 225 col 37, 41; 241 col 23; 295 col 22, 26; 299 col 41, 54 | wrong derivative, Newton step or bracket test | `wide_bracket_bubble_needs_newton_steps`, `wide_bracket_dew_needs_newton_steps` (bisection alone needs more than 100 steps from the bracket `[0, 1e20]`); 207 col 13, 207 col 19 `/`, 295 col 22 `+` and 299 col 41 confirmed by hand |
| 221 col 19 | `>` to `>=` | `zero_fraction_with_overflowing_term_is_skipped` (the zero fraction term is NaN) |
| 249 col 27, 36 | `/` to `*`, `*` to `+` | `bubble_floor_uses_normalized_fraction_times_pc` |
| 262 col 19, 29, 40 | `>` to `>=`, `&&` to `||` | `zero_fraction_does_not_set_the_bracket`, `constant_component_does_not_set_the_bracket` (col 29 confirmed by hand) |
| 263 col 28 | `/` to `*` | `large_tc_uses_the_inverse_for_the_bracket` |
| 278 col 17 | `*` to `+` | `bracket_end_grows_by_doubling` |
| 287 col 20 | `*` to `+`, `*` to `/` | `large_tc_uses_the_inverse_for_the_bracket` (`+`, confirmed by hand), `first_point_is_half_the_bracket_end` (`/`: `2 hi` is infinite) |
