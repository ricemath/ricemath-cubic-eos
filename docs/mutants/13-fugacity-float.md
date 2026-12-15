Mutants not caught before this row: 31; killed by this row: not measured (the full cargo-mutants run did not finish in the session time); listed as equivalent: 12.

The 3 tests in `tests/mutants_13_fugacity_float.rs` target the `src/wilson.rs` `saturation_temperature` bracket start (zero-amount component and omega = -1 component) and the `rachford_rice` bracket scale. The other mutants of the list are not yet classified: see the end of this file.

| Location | Mutation | Reason |
|---|---|---|
| src/flash.rs `pt_flash`, `change > delta` | `>` to `>=` | When `change == delta` the branch assigns a value equal to the one held. |
| src/flash.rs `pt_flash`, `new.abs() > magnitude` | `>` to `>=` | When the two values are equal the branch assigns a value equal to the one held. |
| src/float.rs `f32_from_f64`, NaN/infinity arm, first `\|` | `\|` to `^` | `fraction >> 29` is below 2^23, so it shares no bit with `0x7f80_0000`; OR and XOR agree. |
| src/float.rs `f32_from_f64`, `(1 << 52) \| fraction` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it; OR and XOR agree. |
| src/float.rs `f32_from_f64`, `shift` choice | `exponent < 897` to `<=` | At exponent 897 the subnormal shift `926 - 897` is 29, the same as the normal shift. |
| src/float.rs `f32_from_f64`, result choice | `exponent < 897` to `<=` | At exponent 897 `((exponent - 897) << 23) + rounded` is `0 + rounded`, the other branch. |
| src/fugacity.rs `stability_trial`, `delta > change` | `>` to `>=` | When the values are equal the branch assigns a value equal to the one held. |
| src/fugacity.rs `saturation_temperature`, `residual > 0` | `>` to `>=` | A zero residual gives a zero `step`, and the function returns on the line before this branch. |
| src/rachford_rice.rs `rachford_rice`, `ki < k_min` | `<` to `<=` | `k_min` starts at one; when `ki` equals it the branch assigns the same value. |
| src/rachford_rice.rs `rachford_rice`, `ki > k_max` | `>` to `>=` | `k_max` starts at one; when `ki` equals it the branch assigns the same value. |
| src/roots.rs `largest`, `arg < -1` | `<` to `<=` | At `arg == -1` the branch gives `-1`, the value of `arg`. |
| src/roots.rs `largest`, `arg > 1` | `>` to `>=` | At `arg == 1` the branch gives `1`, the value of `arg`. |

Not yet classified (no test and no reason written): src/fugacity.rs `feed_potential`, `stability_test`, `saturation_pressure`, `mix_pressure`, the other `saturation_temperature` comparison; src/wilson.rs `saturation_residual` and `saturation_temperature` comparisons; src/rachford_rice.rs scale comparison (`lo.abs() > hi.abs()`, three mutants); src/float.rs line 182 `\|` to `^`.
