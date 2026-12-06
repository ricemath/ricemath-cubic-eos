Mutants not caught before this row: 92; killed by this row: 9 (by reading, not yet confirmed by a full rerun); listed as equivalent: 5.

| Location | Mutation | Reason |
|---|---|---|
| src/fugacity.rs:147 `feed_potential` | `>` to `>=` | A feed fraction of 0 gives `di = -inf` instead of 0, but every reader of `d` tests `zi > 0` or errors first, so the value is never used. |
| src/fugacity.rs:240 `stability_trial` | `>` to `>=` | When `change == delta` the assignment stores the same value. |
| src/fugacity.rs:258 col 37 `stability_trial` | `/` to `*` (`wi / (..)` to `wi * (..)`) | For one component the fixed point has `wi == 1` and `zi / sz == 1`, and the trivial result is the same for both forms; the test with two components is covered by the `zi / sz` mutant. |
| src/fugacity.rs:263 `stability_trial` | `<` to `<=` | The sum of squares equals `1e-6` exactly only by chance; no input reaches that value. |
| src/fugacity.rs:334 `stability_test` | `<` to `<=` | An equal `tm` from the second trial rewrites `out` from the same trivial feed, or the same trial point, so the visible result is the same. |

Killed by tests/mutants_3_fugacity.rs (by reading): line 196 and line 319 (`*` to `/`, tested with `work` of `5 n - 1` and `6 n - 1` entries), line 253 (`+` to `*`, `+` to `-`) and line 258 col 43, line 259, line 263 `==` (one unnormalized component returns exactly 0), line 331 (`zi / sz`, scale invariance by bits).

Not handled in this row: the mutants of `saturation_pressure` (lines 382 to 434), `saturation_temperature` (lines 516 to 559) and `mix_pressure` (lines 660 to 683) are not classified. The mutation run did not finish on this machine in the time of the session.
