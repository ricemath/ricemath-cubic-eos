Mutants not caught before this row: 19; killed by this row: 1; listed as equivalent: 18.

Equivalent mutants (cargo-mutants 27.1.0 still reports these 18 as MISSED after this row):

| Location | Mutation | Reason |
|---|---|---|
| src/flash.rs:261 col 23 `pt_flash` | `>` to `>=` | When `change == delta` the assignment stores the same value; `change` is an `abs()` result, so it is never `-0`. |
| src/flash.rs:264 col 26 `pt_flash` | `>` to `>=` | When `new.abs() == magnitude` the assignment stores the same value. |
| src/float.rs:159 col 30 `f32_from_f64` | `\|` to `^` | `fraction >> 29` is below `1 << 23`, so it has no set bit in common with `0x7f80_0000`, and OR gives the same result as XOR. |
| src/float.rs:164 col 41 `f32_from_f64` | `\|` to `^` | `fraction` is masked to 52 bits, so it has no set bit in common with `1 << 52`, and OR gives the same result as XOR. |
| src/float.rs:166 col 37 `f32_from_f64` | `<` to `<=` | At `exponent == 897` both branches give `shift = 29` (`926 - 897 = 29`). |
| src/float.rs:174 col 25 `f32_from_f64` | `<` to `<=` | At `exponent == 897` the else branch adds `(897 - 897) << 23 = 0`, so both branches return `rounded`. |
| src/float.rs:182 col 34 `f32_from_f64` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff` (finite path at most `(253 << 23) + (1 << 24) = 0x7f80_0000`), so OR gives the same result as XOR. |
| src/rachford_rice.rs:107 col 19 `rachford_rice` | `<` to `<=` | When `ki == k_min` the assignment stores the same value; `check_k` rejects K values that are not positive, so a tie between `+0` and `-0` cannot occur. |
| src/rachford_rice.rs:110 col 19 `rachford_rice` | `>` to `>=` | When `ki == k_max` the assignment stores the same value. |
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `>=` | When `lo.abs() == hi.abs()` both branches give the same `scale`. |
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `<` | The mutant only makes `scale` smaller, so it can only skip a bracket stop `hi - lo <= tol * scale` that the real code takes; that stop fires only when `lo` and `hi` have the same sign and are less than about 8 ulp apart (`tol = 4 EPSILON` is a power of two, so `tol * x` is exact), and then the step test on line 145 has already returned, because `\|vn - v\|` is at most `hi - lo` minus one ulp (interior step) or `(hi - lo) / 2` (midpoint), which is at most `tol * \|vn\|` (argument in `docs/mutants/1-roots-rachford-rice.md`). |
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `==` | Same argument as the row above: the mutant gives `hi.abs()`, which is never larger than the real `scale`, so it can only skip a bracket stop that is already covered by the step test on line 145. |
| src/roots.rs:190 col 30 `largest` | `<` to `<=` | At `arg == -1` the clamp stores `-1`, the same value. |
| src/roots.rs:192 col 27 `largest` | `>` to `>=` | At `arg == 1` the clamp stores `1`, the same value. |
| src/wilson.rs:222 col 19 `saturation_residual` | `>` to `>=` | A zero amount gives `z = ln(0) + finite = -inf` (or NaN), and neither `-inf > peak` nor `NaN > peak` is true for `peak >= -MAX`, so `peak` does not change. |
| src/wilson.rs:224 col 18 `saturation_residual` | `>` to `>=` | When `z == peak` the assignment stores the same value; for a tie between `+0` and `-0`, `exp(z - peak)` is 1 and `peak + ln(sum)` with `sum >= 1` gives the same result. |
| src/wilson.rs:274 col 18 `saturation_temperature` | `>` to `>=` | When `u == hi` the assignment stores the same value. |
| src/wilson.rs:300 col 14 `saturation_temperature` | `>` to `>=` | When `r == 0` the test `r.abs() <= EPSILON` on line 306 returns `1 / u` at once, so the changed `lo` or `hi` is never read. |

Killed by this row:

| Location | Mutation | Test |
|---|---|---|
| src/mixing.rs:412 col 18 `mixture_d2a_dt2` | delete `-` | `mixing::tests::d2a_dt2_scratch_holds_negative_first_derivative` (`#[cfg(test)]` module of `src/mixing.rs`): the result is unchanged, but the `d sqrt(a_i)/dT` slots that the caller can read in `work` change sign; the test compares them with the documented slots of `mixture_params`. |
