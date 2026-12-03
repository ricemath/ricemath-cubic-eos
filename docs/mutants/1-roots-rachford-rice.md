Previously missed: 39; killed: 29; equivalent: 9; unresolved: 1.

Locations below refer to the current production source, whose line numbers differ from the supplied list.
No production code, fixture, dependency or specification changes are required.

Equivalent survivors:

| Location | Mutation | Checkable reason |
|---|---|---|
| flash.rs:261, pt_flash | delta maximum: `>` to `>=` | Equality assigns the same nonnegative change already stored in delta. |
| flash.rs:264, pt_flash | magnitude maximum: `>` to `>=` | Equality assigns the same absolute value already stored in magnitude. |
| rachford_rice.rs:107 | minimum K: `<` to `<=` | Equality reassigns the same finite positive K minimum. |
| rachford_rice.rs:110 | maximum K: `>` to `>=` | Equality reassigns the same finite positive K maximum. |
| rachford_rice.rs:151 | endpoint scale: `>` to `>=` | Equal endpoint magnitudes give the same scale in either branch. |
| rachford_rice.rs:151 | endpoint scale: `>` to `<` | Choosing the smaller endpoint can only suppress the narrow-bracket return, for which the preceding relative-step test already returns a strictly interior proposal. |
| rachford_rice.rs:151 | endpoint scale: `>` to `==` | Unequal magnitudes select the other endpoint, but the narrow-bracket return is redundant with the preceding relative-step test. |
| roots.rs:190, largest | lower clamp: `<` to `<=` | At equality both branches supply exactly minus one to acos. |
| roots.rs:192, largest | upper clamp: `>` to `>=` | At equality both branches supply exactly one to acos. |

For the two endpoint-scale mutations, the bracket endpoints are finite pole bounds and the current
iterate is an endpoint after the sign update. A strictly interior proposal is separated from the
opposite endpoint by at least one representable spacing; in a bracket narrower than four eps times
its largest magnitude, its step already meets the preceding four-eps relative bound. A rejected
proposal uses the midpoint, whose step is at most half the width (or zero after rounding).

Unresolved survivor (not claimed equivalent):

| Location | Mutation | Remaining evidence |
|---|---|---|
| flash.rs:286, pt_flash | magnitude threshold: `<` to `<=` | The branches differ exactly at the represented 1e-4 threshold; the existing trivial-solution test distinguishes `<` to `==`, but not this equality boundary. |

Killed mutations and their proving tests (integration tests are in
`tests/mutants_1_roots_rachford_rice.rs`; private helper tests are in `src/roots.rs`):

| Location / mutations | Proving test |
|---|---|
| flash.rs:241 active feed `>` to `>=` | flash_ignores_zero_feed_sign |
| flash.rs:286 magnitude `<` to `==` | flash_trivial_solution |
| rachford_rice.rs:129 active feed `>` to `>=` | rachford_rice_absent_component_pole |
| rachford_rice.rs:132 normalization `/` to `*`; :137 residual `>` to `>=`; :145 guards `>` to `>=`, `<` to `<=` | rachford_rice_exact_endpoint_bits, rachford_rice_zero_residual_and_derivative |
| rachford_rice.rs:148 step `-` to `+`, `-` to `/`, tolerance `*` to `/`; :156 width `*` to `/` | rachford_rice_inert_component_bits, binary_both_poles |
| roots.rs:140 sign `>=` to `<`, delete minus; :141 quadratic `+` to `-` | deflated_root_oracle_bits |
| roots.rs:152 admissibility `>` to `>=` | rounded_root_equal_to_b |
| roots.rs:176 discriminant `>` to `>=` | largest_at_double_root |
| roots.rs:179 Cardano `-` to `+` | largest_avoids_cardano_cancellation |
| roots.rs:190 clamp `<` to `==`; :191 delete minus; :192 clamp `>` to `==` | largest_clamps_roundoff |
| roots.rs:206 derivative `*` to `+`, `+` to `-`, final `*` to `+` | polish_four_steps, polish_simple_root |
| roots.rs:212 stop `<=` to `>`, tolerance `*` to `+`, `*` to `/` | polish_four_steps, polish_small_relative_steps |
| roots.rs:262 Gibbs `-` to `+`, `-` to `/`; :266 tie `<` to `<=` | stable_gibbs_rounding_and_tie |

Validation: cargo-mutants 27.1.0 enumerated 334 mutations. Successive `--iterate` runs retain prior
caught/unviable results; the latest survivor run tested 21 and caught 11, leaving the ten rows above.
Shared cargo filters select the library and the roots, Rachford-Rice, flash and new integration suites
for both build and test; two workers respect the repository CPU limit. New tests finish below one
second. The gate passes with tool caches directed into target/; a final gate rerun follows edits.
