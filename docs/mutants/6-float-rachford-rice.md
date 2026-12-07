Mutants not caught before this row: 24; killed by this row: 5 (all 5 confirmed by hand mutation; cargo-mutants was not rerun in this session); listed as equivalent: 17; not killed and not proven equivalent: 2.

Equivalent mutants:

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs:159 col 30 `f32_from_f64` | `\|` to `^` | `fraction >> 29` is below `1 << 23`, so it shares no set bit with `0x7f80_0000` and OR equals XOR. |
| src/float.rs:164 col 41 `f32_from_f64` | `\|` to `^` | `fraction` is masked to 52 bits, so it shares no set bit with `1 << 52` and OR equals XOR. |
| src/float.rs:166 col 37 `f32_from_f64` | `<` to `<=` | At `exponent == 897` both branches give `shift = 29` (`926 - 897 = 29`). |
| src/float.rs:174 col 25 `f32_from_f64` | `<` to `<=` | At `exponent == 897` the else branch adds `(897 - 897) << 23 = 0`, so both branches return `rounded`. |
| src/float.rs:182 col 34 `f32_from_f64` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff` (`0x7f80_0000` plus 23 payload bits, or `(253 << 23) + (1 << 24)` on the finite path), so OR equals XOR. |
| src/mixing.rs:412 col 18 `mixture_d2a_dt2` | delete `-` | `dsq` is read only in the product `T::TWO * dsq_i * dsq_j` (line 427), and negating every factor leaves each product unchanged; the result does not change (only the scratch `work` content differs). |
| src/rachford_rice.rs:107 col 19 `rachford_rice` | `<` to `<=` | When `ki == k_min` the assignment stores the same value; `check_k` (line 62) rejects K values that are not positive, so no signed zero tie occurs. |
| src/rachford_rice.rs:110 col 19 `rachford_rice` | `>` to `>=` | When `ki == k_max` the assignment stores the same value. |
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `>=` | When `lo.abs() == hi.abs()` both branches give the same `scale`. |
| src/roots.rs:190 col 30 `largest` | `<` to `<=` | At `arg == -1` the clamp stores `-1`, the same value. |
| src/roots.rs:192 col 27 `largest` | `>` to `>=` | At `arg == 1` the clamp stores `1`, the same value. |
| src/wilson.rs:222 col 19 `saturation_residual` | `>` to `>=` | A zero amount gives `z = ln(0) + finite = -inf` (or NaN), and neither `-inf > peak` nor `NaN > peak` is true, so `peak` does not change (same argument as row 4, `docs/mutants/4-wilson.md`). |
| src/wilson.rs:224 col 18 `saturation_residual` | `>` to `>=` | When `z == peak` the assignment stores the same value; a signed zero tie gives the same `z - peak` and the same `peak + ln(sum)`. |
| src/wilson.rs:274 col 18 `saturation_temperature` | `>` to `>=` | When `u == hi` the assignment stores the same value. |
| src/wilson.rs:300 col 14 `saturation_temperature` | `>` to `>=` | When `r == 0` the test `r.abs() <= EPSILON` on line 306 returns `1 / u` at once, so the changed `lo` or `hi` is never read. |
| src/flash.rs:261 col 23 `pt_flash` | `>` to `>=` | When `change == delta` the assignment stores the same value (`change` is finite and not negative). |
| src/flash.rs:264 col 26 `pt_flash` | `>` to `>=` | When `new.abs() == magnitude` the assignment stores the same value. |

Not killed, not proven equivalent:

| Location | Mutation | Reason |
|---|---|---|
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `<` | The bracket stop `hi - lo <= tol * scale` can only differ when `lo` and `hi` have the same sign and are within a factor `1 - 4 EPSILON`, a one-ulp window; a scan of 36 864 feeds (3 components, K from 1e-12 to 1e12) gave the same bits for both choices, because the Newton step stop fires first. |
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `==` | Same one-ulp window as the row above: with different signs `hi - lo >= max(lo.abs(), hi.abs())`, so the stop is false for either `scale`. |

Killed by `tests/mutants_6_float_rachford_rice.rs`:

| Location | Mutation | Test |
|---|---|---|
| src/float.rs:159 col 42 | `>>` to `<<` | `nan_low_payload_bits_are_dropped`, `quiet_nan_keeps_its_quiet_bit` (confirmed by hand) |
| src/float.rs:159 col 49 | `\|` to `^` | `quiet_nan_keeps_its_quiet_bit` (confirmed by hand) |
| src/mixing.rs:405 col 19, col 33 | `+` to `-`, `-` to `+`, `-` to `/` | `d2a_dt2_rejects_negative_sqrt_alpha` (col 19 `-` and col 33 `/` confirmed by hand; col 33 `+` gives `1 + m (1 + st) > 0`, so no error) |
