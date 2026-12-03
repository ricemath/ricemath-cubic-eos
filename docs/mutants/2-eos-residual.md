Mutants not caught before this row: 4; killed by this row: 2; listed as equivalent: 2.

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/residual.rs` `terms`, `check_min_len("work", ..., MIX_WORK * mix.count())` | `*` to `/` | `mixture_params` runs the same check with `MIX_WORK * n` on the same `work` slice right after, so a short `work` gives the same `InvalidInput` for `work` either way. |
| `src/volume.rs` `pressure`, `check_min_len("work", ..., MIX_WORK * n)` | `*` to `/` | `mixture_params` runs the same check with `MIX_WORK * n` on the same `work` slice right after, so a short `work` gives the same `InvalidInput` for `work` either way. |

Killed: `root_factor` `>` to `>=` by `alpha_rejects_root_factor_exactly_zero`, and `ln_z_minus_b` `<` to `<=` by `ln_z_minus_b_at_half_uses_ln`, both in `tests/mutants_2_eos_residual.rs`.
