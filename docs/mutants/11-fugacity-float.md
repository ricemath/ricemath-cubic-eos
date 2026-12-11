Not caught before this row: 31; killed by this row: 0 (cargo-mutants could not be run here); listed as equivalent: 15 (the other 16 are open, see the end).

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs `f32_from_f64`, `0x7f80_0000 \| (fraction >> 29)` | `\|` to `^` | `fraction >> 29` has at most 23 bits, so it shares no bit with `0x7f80_0000`. |
| src/float.rs `(1 << 52) \| fraction` | `\|` to `^` | `fraction` has at most 52 bits, so it shares no bit with bit 52. |
| src/float.rs `exponent < 897` (shift choice) | `<` to `<=` | At exponent 897 the subnormal shift `926 - 897` is 29, the same as the normal shift. |
| src/float.rs `exponent < 897` (result choice) | `<` to `<=` | At exponent 897 `((897 - 897) << 23) + rounded` is `rounded`. |
| src/float.rs `sign \| magnitude` | `\|` to `^` | `sign` uses bit 31 only and `magnitude` is below 2^31 (carry to infinity is 0x7f80_0000), so no shared bit. |
| src/flash.rs `change > delta` | `>` to `>=` | When equal, the assignment writes the same value into `delta`. |
| src/flash.rs `new.abs() > magnitude` | `>` to `>=` | When equal, the assignment writes the same value into `magnitude`. |
| src/rachford_rice.rs `ki < k_min` | `<` to `<=` | When equal, the assignment writes the same value. |
| src/rachford_rice.rs `ki > k_max` | `>` to `>=` | When equal, the assignment writes the same value. |
| src/fugacity.rs `feed_potential` / `stability_trial` `change > delta` | `>` to `>=` | When equal, the assignment writes the same value into `delta`. |
| src/fugacity.rs `stability_trial` maximum | `>` to `>=` | When equal, the assignment writes the same value. |
| src/roots.rs `largest` `arg < -1` | `<` to `<=` | At `arg == -1` the clamp returns `-1`, the same as `arg`. |
| src/roots.rs `largest` `arg > 1` | `>` to `>=` | At `arg == 1` the clamp returns `1`, the same as `arg`. |
| src/wilson.rs `saturation_residual` residual maximum | `>` to `>=` | When equal, the assignment writes the same value. |
| src/wilson.rs `saturation_residual` change maximum | `>` to `>=` | When equal, the assignment writes the same value. |

## Open (not decided, no tool run)

The other 16 mutants need the cargo-mutants run to confirm: src/fugacity.rs `stability_test` (334), `saturation_pressure` (411 x3, 419, 434), `saturation_temperature` (542, 547), `mix_pressure` (674, 677, 680); src/rachford_rice.rs 151 (3 mutants); src/wilson.rs 274, 300.
