Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/residual.rs` line 67, `terms` | `MIX_WORK * mix.count()` to `MIX_WORK / mix.count()` | The next statement, `mixture_params` (`src/mixing.rs` line 304), runs the same check with the real length and returns the same `InvalidInput` error for `work`, with no other check in between. |
| `src/volume.rs` line 104, `pressure` | `MIX_WORK * n` to `MIX_WORK / n` | The next statement, `mixture_params` (`src/mixing.rs` line 304), runs the same check with the real length and returns the same `InvalidInput` error for `work`, with no other check in between. |

`tests/mutants_14_residual_volume.rs` pins the exact `3 n` work length of both public calls; it passes with the real code and with the changed code, as the two checks are redundant.
