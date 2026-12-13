Mutants not caught before this row: 2; killed by this row: 2; listed as equivalent: 0.

No mutant is equivalent. Both change `MIX_WORK * n` to `MIX_WORK / n` in the work-length check (`src/residual.rs` `terms`, `src/volume.rs` `pressure`); for n of 2 or more the changed check accepts a short `work`, and the tests in `tests/mutants_14_residual_volume.rs` reject it.
