Mutants not caught before this row: 19; killed by this row: 0; listed as equivalent: 19.

No test can kill these mutants: each one gives the same result as the real code for every input.
`tests/mutants_10_float_rachford_rice.rs` runs the real code at the boundaries that the mutants
move (exponent 897 in `f32_from_f64`, equal K values in `rachford_rice`, the `work` length limit
in `terms`), so that a later change of the behaviour there is seen. cargo-mutants was not run in
this session (the tool call was refused); the list is the 19 lines of the row, checked by function
and operator against the code at the head.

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
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `<` | The mutant gives `scale = min(lo.abs(), hi.abs())`, and a stop `hi - lo <= tol * min(...)` needs `lo`, `hi` of one sign, so `vn` in `[lo, hi]` has `tol * vn.abs() >= tol * min(...)`, while `(vn - v).abs() <= hi - lo` because `v` is `lo` or `hi` after lines 137 to 141; the step test on line 148 has then returned already, and the real stop window `tol * min < hi - lo <= tol * max` is narrower than one spacing (`tol * (hi - lo)`), which `hi - lo - (vn - v).abs()` exceeds, so the real bracket stop also never fires first. |
| src/rachford_rice.rs:151 col 33 `rachford_rice` | `>` to `==` | The mutant gives `hi.abs()`, which is never larger than the real `scale`, so it can only skip a bracket stop, and the argument of the row above shows the step test on line 148 returns first. |
| src/residual.rs:67 col 48 `terms` | `*` to `/` | `mixture_params`, called on the next line, runs `check_fractions`, `check_positive("t")` and then the same `check_min_len("work", ..., MIX_WORK * n)` on the same slice, so a short `work` gives the same `InvalidInput` for `work` either way. |
| src/roots.rs:190 col 30 `largest` | `<` to `<=` | At `arg == -1` the clamp stores `-1`, the same value. |
| src/roots.rs:192 col 27 `largest` | `>` to `>=` | At `arg == 1` the clamp stores `1`, the same value. |
| src/wilson.rs:222 col 19 `saturation_residual` | `>` to `>=` | A zero amount gives `z = ln(0) + finite = -inf` (or NaN), and neither `-inf > peak` nor `NaN > peak` is true for `peak >= -MAX`, so `peak` does not change. |
| src/wilson.rs:224 col 18 `saturation_residual` | `>` to `>=` | When `z == peak` the assignment stores the same value; for a tie between `+0` and `-0`, `exp(z - peak)` is 1 and `peak + ln(sum)` with `sum >= 1` gives the same result. |
| src/wilson.rs:274 col 18 `saturation_temperature` | `>` to `>=` | When `u == hi` the assignment stores the same value. |
| src/wilson.rs:300 col 14 `saturation_temperature` | `>` to `>=` | When `r == 0` the test `r.abs() <= EPSILON` on line 306 returns `1 / u` at once, so the changed `lo` or `hi` is never read. |

No mutant shows a fault in the real code.
