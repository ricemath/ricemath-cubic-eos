# Methods of `src/flash_energy.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## ph_flash

Finds the temperature (K) and phase split at pressure `P` and molar enthalpy target (J/mol) with caller ideal-gas heat capacities `Cp_i(T) = sum a_k T^k`. The ideal part is `h_i = h_ref + sum a_k (T^(k+1) - Tr^(k+1)) / (k+1)`, `h = sum q_i h_i`; the residual enthalpy of each phase root (`residual_enthalpy`) is added, and the total is `(1 - v) h_liquid + v h_vapor`. Bisection in temperature on `[t_min, t_max]` inverts this equation, with `pt_flash` at each temperature. For a single active component at saturation the temperature is fixed and `v = (target - h_liquid) / (h_vapor - h_liquid)`. Errors: `Error::InvalidInput` for the inputs, `Error::NoConvergence` when the bracket or the iteration fails.

Derivation: for a stable phase `(dh/dT)_P = Cp > 0` (the `Cp` of a stable phase, residual part included, is positive); so the total enthalpy `h(T) = sum q_i h_i^ideal(T) + (1 - V) h_res(L) + V h_res(V)` at constant `P` and composition is increasing in `T`, and the equation `h(T) = target` has one root, found by a bracket `[t_min, t_max]` and bisection. The ideal part is the integral of `Cp_i = sum a_k T^k` from `Tr`, the residual part is `residual_enthalpy` (see `docs/methods/residual.md`), and the phase split at each `T` is `pt_flash`. In a two-phase state at one active component the `T` is fixed at saturation and `v = (target - h_L) / (h_V - h_L)` follows from the lever rule `h = (1 - v) h_L + v h_V`.

## ps_flash

As `ph_flash`, with an entropy target in J/(mol K). Ideal part: `s_i = s_ref + a_0 ln(T / Tr) + sum_(k>=1) a_k (T^k - Tr^k) / k`; ideal mixture `s = sum q_i [s_i - R ln(q_i P / Pr_i)]`, zero fractions contribute zero; the residual entropy of each phase (`residual_entropy`) is added. Bisection in temperature inverts the total.

Derivation: as for `ph_flash` with `(ds/dT)_P = Cp / T > 0`, so `s(T)` at constant `P` is increasing and a bracket on `T` finds the root. Ideal part: `s_i = s_ref + integral from Tr to T of Cp_i / T' dT'` (`a_0 ln(T / Tr) + sum a_k (T^k - Tr^k) / k`), the pressure term `-R ln(P / Pr_i)` and the mixing term `-R sum q_i ln q_i` (zero fractions contribute zero), together `s = sum q_i [s_i - R ln(q_i P / Pr_i)]`; the residual part is `residual_entropy` of each phase.

The test `energy_flash_inverts_integrated_heat_capacity` in `tests/citation_values.rs`
forms both targets from the explicit integrals of `Cp = 30 + 0.01 T`, adds the
residual terms, and checks that both inversions recover the chosen temperature.
