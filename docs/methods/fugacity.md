# Methods of `src/fugacity.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## bubble_pressure

Returns the bubble pressure in Pa and writes the normalized incipient vapor into `y`. Wilson K values start up to 500 substitutions; the sum and `ln K` changes decide the stop. Scratch: `SATURATION_WORK * n` entries.

## dew_pressure

Returns the dew pressure in Pa and writes the normalized incipient liquid into `x`. It mirrors `bubble_pressure` with `1 / K`.

## ln_phi

Calculates `ln phi_i` of each component at root `Z` of the mixture. After `mixture_params`, with `A = a P / (R T)^2`, `B = b P / (R T)`, `L = r.log_term`, `lzb = r.ln_z_minus_b(Z)` and `q = B / (Z - B) - A Z / ((Z + d1 B)(Z + d2 B))`: `ln phi_i = (b_i q - lzb) - (A / B)((2 sum_j x_j a_ij) / a - b_i) L`, with `b_i` here `pure_b_i / b`. On a root of the cubic `q = Z - 1`. Range: `x` fractions, `t`, `p`, `z` positive, `z > B` (`Error::InvalidInput`), result finite (`Error::NoValue`).

Derivation: `ln phi_i = d(n A_res / (R T)) / d n_i - ln Z` at constant `T` and total volume `V`, with `n A_res / (R T) = -n ln(1 - n b / V) - (n^2 a / (R T (n b) (d1 - d2))) ln((V + d1 n b) / (V + d2 n b))`. Use `d(n b)/d n_i = b_i` and `d(n^2 a)/d n_i = 2 n sum_j x_j a_ij`, `a_ij = (1 - k_ij) sqrt(a_i a_j)`. The first term gives `-ln(1 - B / Z) + (b_i / b) B / (Z - B)`. In the second, the derivative of the prefactor gives `-(A / B)(2 sum_j x_j a_ij / a - b_i / b) L` and the derivative of the logarithm gives `-(b_i / b) A Z / ((Z + d1 B)(Z + d2 B))`. Add `-ln Z`: `ln phi_i = (b_i / b) q - ln(Z - B) - (A / B)(2 sum_j x_j a_ij / a - b_i / b) L` with `q = B / (Z - B) - A Z / ((Z + d1 B)(Z + d2 B))`, which is the code. On a root `q = Z - 1`: multiply the pressure equation of `z_roots` by `Z`. For one component `b_i / b = 1` and `2 sum_j x_j a_ij / a = 2`, so `ln phi = G_res / (R T)`. The tests `residual_properties_follow_the_derivation` and `mixture_ln_phi_sums_to_gibbs` (`tests/citation_values.rs`) check this, the second the sum rule `sum x_i ln phi_i = G_res / (R T)`.

## saturation_pressure

Returns the pure-component saturation pressure in Pa from the condition of equal liquid and vapor fugacity. The code solves for `ln P` (bracket `[hi - ln(MAX)/2, ln Pc]`, start at the Wilson pressure, at most 100 steps); at each `P` it forms `A` and `B`, takes the liquid root (smallest) and vapor root (largest) of `z_roots` and compares the fugacity coefficients. Range: finite positive `T`; `T >= Tc` gives `Error::NoValue`. Errors: `Error::InvalidInput`, `Error::NoValue`, `Error::NoConvergence`.

## saturation_temperature

Returns the pure-component saturation temperature in K at pressure `p` below `Pc`, from the same equal-fugacity condition as `saturation_pressure`, iterating on `T`.

## saturation_z

Returns `[Z_L, Z_V]` at the saturation pressure of `saturation_pressure` for the temperature `t`.

## stability_test

Returns the smaller modified tangent-plane distance from two Wilson trials, started at `z K` and `z / K`. Substitution updates `ln W = d - ln phi`; it stops at a maximum log change of `1e-10` (f64) or `1e-5` (f32) within 500 steps.

## tangent_plane_distance

Returns the tangent-plane distance of a normalized trial `w` from a normalized feed `z`: both phases use the root with the least residual Gibbs energy (`residual_gibbs`); zero trial fractions contribute zero; a positive trial fraction that is absent from the feed gives `Error::NoValue`.
