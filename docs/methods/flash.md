# Methods of `src/flash.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## pt_flash

Solves the isothermal flash of a feed `z` at `T` and `P` for `ln K_i = ln phi_i(L) - ln phi_i(V)` by successive substitution of the K values.

Steps (the order of the code; the module doc of `src/flash.rs` lists them):
1. Check inputs, then `mixture_params` of the feed. Start with `ln K_i` from the Wilson correlation (`wilson_ln_k`).
2. Up to 500 times: if every `ln K_i >= 0` (over `z_i > 0`) return a single vapor; if every `ln K_i <= 0` return a single liquid. Else `K_i = exp(ln K_i)`; `v = rachford_rice(z, K)`; `phase_compositions`; liquid root `z_phase(..., Liquid)` of `x`, vapor root `z_phase(..., Vapor)` of `y`; `ln_phi` of both phases; `ln K_i` becomes `ln phi_i(L) - ln phi_i(V)`, with `delta` the largest change.
3. When `delta <= 4096 eps`: `v <= 0` gives liquid, `v >= 1` vapor, else two phases. When `max |ln K_i| < 1e-4` the trivial solution gives `Single` with `v = NaN`.
4. After 500 steps: `Error::NoConvergence`.

There is no stability test in this function. Source: textbook method; no source was read.
