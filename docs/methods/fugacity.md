# Methods of `src/fugacity.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## bubble_pressure

Returns the bubble pressure in Pa and writes the normalized incipient vapor into `y`. Wilson K values start up to 500 substitutions; the sum and `ln K` changes decide the stop. Scratch: `SATURATION_WORK * n` entries.

Derivation: at `T`, `P` two phases are in equilibrium when `mu_i` is equal in both, that is `f_i = x_i phi_i(L) P = y_i phi_i(V) P` (equal chemical potential means equal fugacity at the same `T`, `P`), so `K_i = y_i / x_i = phi_i(L) / phi_i(V)`, and `ln K_i = ln phi_i(L) - ln phi_i(V)`, the quantity the code solves for. At the bubble point the liquid is the feed `z` and the vapor is incipient: `y_i = K_i z_i` and `sum y_i = 1`, so the condition is `sum K_i z_i = 1`. The iteration sets `K_i = phi_i(L, z) / phi_i(V, y)` with `y` from the last step (normalized) and `P` from the sum; at a fixed point `K_i`, `y` and `P` satisfy every condition above.

## dew_pressure

Returns the dew pressure in Pa and writes the normalized incipient liquid into `x`. It mirrors `bubble_pressure` with `1 / K`.

Derivation: at `T`, `P` two phases are in equilibrium when `mu_i` is equal in both, that is `f_i = x_i phi_i(L) P = y_i phi_i(V) P` (equal chemical potential means equal fugacity at the same `T`, `P`), so `K_i = y_i / x_i = phi_i(L) / phi_i(V)`, and `ln K_i = ln phi_i(L) - ln phi_i(V)`, the quantity the code solves for. At the dew point the vapor is the feed `z` and the liquid is incipient: `x_i = z_i / K_i` and `sum x_i = 1`, so the condition is `sum z_i / K_i = 1`. The iteration is that of `bubble_pressure` with `1 / K_i`; at a fixed point all conditions are satisfied.

## ln_phi

Calculates `ln phi_i` of each component at root `Z` of the mixture. After `mixture_params`, with `A = a P / (R T)^2`, `B = b P / (R T)`, `L = r.log_term`, `lzb = r.ln_z_minus_b(Z)` and `q = B / (Z - B) - A Z / ((Z + d1 B)(Z + d2 B))`: `ln phi_i = (b_i q - lzb) - (A / B)((2 sum_j x_j a_ij) / a - b_i) L`, with `b_i` here `pure_b_i / b`. On a root of the cubic `q = Z - 1`. Range: `x` fractions, `t`, `p`, `z` positive, `z > B` (`Error::InvalidInput`), result finite (`Error::NoValue`).

Derivation: `ln phi_i = d(n A_res / (R T)) / d n_i - ln Z` at constant `T` and total volume `V`, with `n A_res / (R T) = -n ln(1 - n b / V) - (n^2 a / (R T (n b) (d1 - d2))) ln((V + d1 n b) / (V + d2 n b))`. Use `d(n b)/d n_i = b_i` and `d(n^2 a)/d n_i = 2 n sum_j x_j a_ij`, `a_ij = (1 - k_ij) sqrt(a_i a_j)`. The first term gives `-ln(1 - B / Z) + (b_i / b) B / (Z - B)`. In the second, the derivative of the prefactor gives `-(A / B)(2 sum_j x_j a_ij / a - b_i / b) L` and the derivative of the logarithm gives `-(b_i / b) A Z / ((Z + d1 B)(Z + d2 B))`. Add `-ln Z`: `ln phi_i = (b_i / b) q - ln(Z - B) - (A / B)(2 sum_j x_j a_ij / a - b_i / b) L` with `q = B / (Z - B) - A Z / ((Z + d1 B)(Z + d2 B))`, which is the code. On a root `q = Z - 1`: multiply the pressure equation of `z_roots` by `Z`. For one component `b_i / b = 1` and `2 sum_j x_j a_ij / a = 2`, so `ln phi = G_res / (R T)`. The tests `residual_properties_follow_the_derivation` and `mixture_ln_phi_sums_to_gibbs` (`tests/citation_values.rs`) check this, the second the sum rule `sum x_i ln phi_i = G_res / (R T)`.

## saturation_pressure

Returns the pure-component saturation pressure in Pa from the condition of equal liquid and vapor fugacity. The code solves for `ln P` (bracket `[hi - ln(MAX)/2, ln Pc]`, start at the Wilson pressure, at most 100 steps); at each `P` it forms `A` and `B`, takes the liquid root (smallest) and vapor root (largest) of `z_roots` and compares the fugacity coefficients. Range: finite positive `T`; `T >= Tc` gives `Error::NoValue`. Errors: `Error::InvalidInput`, `Error::NoValue`, `Error::NoConvergence`.

Derivation: at `T`, `P` two phases are in equilibrium when `mu_i` is equal in both, that is `f_i = x_i phi_i(L) P = y_i phi_i(V) P` (equal chemical potential means equal fugacity at the same `T`, `P`), so `K_i = y_i / x_i = phi_i(L) / phi_i(V)`, and `ln K_i = ln phi_i(L) - ln phi_i(V)`, the quantity the code solves for. For a pure fluid `x = y = 1`, so the condition is `ln phi(L) = ln phi(V)` with the liquid root (smallest `Z`) and the vapor root (largest `Z`) of `z_roots` at `(T, P)`: one equation `F(ln P) = ln phi(L) - ln phi(V) = 0`. The slope: `d ln phi / dP = (Z - 1) / P` at constant `T` (from `ln phi = (1 / (R T)) integral (v - R T / P') dP'`), so `dF / d ln P = Z_L - Z_V < 0` while both roots exist: `F` is monotone in `ln P` and has one root, which the bracket and the start at the Wilson pressure search in at most 100 steps. The test `saturation_pressure_equal_fugacity` (`tests/citation_values.rs`) checks `ln phi(L) = ln phi(V)` at the result.

## saturation_temperature

Returns the pure-component saturation temperature in K at pressure `p` below `Pc`, from the same equal-fugacity condition as `saturation_pressure`, iterating on `T`.

Derivation: the condition is the one of `saturation_pressure` (`ln phi(L) = ln phi(V)` at the given `P`), now as an equation in `T`; the temperature is found by the iteration described above, and the check is the same equal-fugacity condition at the result (see `saturation_pressure` for the derivation of the condition and of the slope in `P`).

## saturation_z

Returns `[Z_L, Z_V]` at the saturation pressure of `saturation_pressure` for the temperature `t`.

Derivation: `Z_L` and `Z_V` are the smallest and the largest root of the cubic of `z_roots` at the saturation pressure of `saturation_pressure`; the derivation of the cubic is in `docs/methods/roots.md#z_roots` and that of the pressure in `saturation_pressure`.

## stability_test

Returns the smaller modified tangent-plane distance from two Wilson trials, started at `z K` and `z / K`. Substitution updates `ln W = d - ln phi`; it stops at a maximum log change of `1e-10` (f64) or `1e-5` (f32) within 500 steps.

Derivation: a feed `z` is stable if and only if the Gibbs surface is nowhere below its tangent plane at `z`. A split of one mole into `eps` moles of composition `w` and the rest changes the Gibbs energy at first order in `eps` by `eps D(w)`, with `D(w) = sum w_i (ln w_i + ln phi_i(w) - ln z_i - ln phi_i(z))`, so `D(w) >= 0` for all `w` is necessary and sufficient (to first order) for stability; `D(z) = 0`. Both `phi` use the root with the least `g` (`z_phase` with `Stable`). With `d_i = ln z_i + ln phi_i(z)` and unnormalised trial amounts `W_i`, the stationary points of `D` satisfy `ln W_i + ln phi_i(W) = d_i`, which is the substitution `ln W = d - ln phi` of the code. The modified distance is `1 + sum W_i (ln W_i + ln phi_i - d_i - 1)`, equal to `1 - sum W_i` at a stationary point, so it is negative exactly when `sum W_i > 1`; the function returns the smaller of the two values. Limit: two trials (a light one from `z K` and a heavy one from `z / K`) can miss an unstable feed; a nonnegative result is not a proof of stability. The test `pt_flash_fixed_point_conditions` has an unstable feed with a negative result.

## tangent_plane_distance

Returns the tangent-plane distance of a normalized trial `w` from a normalized feed `z`: both phases use the root with the least residual Gibbs energy (`residual_gibbs`); zero trial fractions contribute zero; a positive trial fraction that is absent from the feed gives `Error::NoValue`.

Derivation: a feed `z` is stable if and only if the Gibbs surface is nowhere below its tangent plane at `z`. A split of one mole into `eps` moles of composition `w` and the rest changes the Gibbs energy at first order in `eps` by `eps D(w)`, with `D(w) = sum w_i (ln w_i + ln phi_i(w) - ln z_i - ln phi_i(z))`, so `D(w) >= 0` for all `w` is necessary and sufficient (to first order) for stability; `D(z) = 0`. Both `phi` use the root with the least `g` (`z_phase` with `Stable`). The test `pt_flash_fixed_point_conditions` (`tests/citation_values.rs`) checks `D(z) = 0`.
