# Methods of `src/flash.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## pt_flash

Solves the isothermal flash of a feed `z` at `T` and `P` for `ln K_i = ln phi_i(L) - ln phi_i(V)` by successive substitution of the K values.

Steps (the order of the code; the module doc of `src/flash.rs` lists them):
1. Check inputs, then `mixture_params` of the feed. Start with `ln K_i` from the Wilson correlation (`wilson_ln_k`).
2. Up to 500 times: if every `ln K_i >= 0` (over `z_i > 0`) return a single vapor; if every `ln K_i <= 0` return a single liquid. Else `K_i = exp(ln K_i)`; `v = rachford_rice(z, K)`; `phase_compositions`; liquid root `z_phase(..., Liquid)` of `x`, vapor root `z_phase(..., Vapor)` of `y`; `ln_phi` of both phases; `ln K_i` becomes `ln phi_i(L) - ln phi_i(V)`, with `delta` the largest change.
3. When `delta <= 4096 eps`: `v <= 0` gives liquid, `v >= 1` vapor, else two phases. When `max |ln K_i| < 1e-4` the trivial solution gives `Single` with `v = NaN`.
4. After 500 steps: `Error::NoConvergence`.

There is no stability test in this function.

Derivation: at `T`, `P` two phases are in equilibrium when `mu_i` is equal in both, that is `f_i = x_i phi_i(L) P = y_i phi_i(V) P` (equal chemical potential means equal fugacity at the same `T`, `P`), so `K_i = y_i / x_i = phi_i(L) / phi_i(V)`, and `ln K_i = ln phi_i(L) - ln phi_i(V)`, the quantity the code solves for. Flash: with vapor fraction `V` and the material balance `z_i = V y_i + (1 - V) x_i` and `y_i = K_i x_i` we get `x_i = z_i / (1 + V (K_i - 1))`, `y_i = K_i x_i`, and `sum y_i - sum x_i = 0` becomes `f(V) = sum z_i (K_i - 1) / (1 + V (K_i - 1)) = 0` (Rachford-Rice). `f` is strictly decreasing in `V` (`f' = -sum z_i (K_i - 1)^2 / (1 + V (K_i - 1))^2 < 0`), so the root is unique in its interval. Successive substitution sets `ln K_i = ln phi_i(L, x) - ln phi_i(V, y)` from the last compositions and solves for `V` again; at a fixed point `ln K_i` equals the fugacity-coefficient ratio of its own phases, the balance and `f(V) = 0` hold, so all equilibrium conditions are satisfied. The start values (Wilson `ln K`) and the stops (500 steps, change `<= 4096 eps`, single phase when all `ln K >= 0` or all `<= 0`, the trivial solution test) are the steps listed above. The test `pt_flash_fixed_point_conditions` (`tests/citation_values.rs`) checks the balance and `x_i phi_i(L) = y_i phi_i(V)` for a two-phase result.
