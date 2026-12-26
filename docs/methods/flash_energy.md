# Methods of `src/flash_energy.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## ph_flash

Finds the temperature (K) and phase split at pressure `P` and molar enthalpy target (J/mol) with caller ideal-gas heat capacities `Cp_i(T) = sum a_k T^k`. The ideal part is `h_i = h_ref + sum a_k (T^(k+1) - Tr^(k+1)) / (k+1)`, `h = sum q_i h_i`; the residual enthalpy of each phase root (`residual_enthalpy`) is added, and the total is `(1 - v) h_liquid + v h_vapor`. Bisection in temperature on `[t_min, t_max]` inverts this equation, with `pt_flash` at each temperature. For a single active component at saturation the temperature is fixed and `v = (target - h_liquid) / (h_vapor - h_liquid)`. Errors: `Error::InvalidInput` for the inputs, `Error::NoConvergence` when the bracket or the iteration fails.

## ps_flash

As `ph_flash`, with an entropy target in J/(mol K). Ideal part: `s_i = s_ref + a_0 ln(T / Tr) + sum_(k>=1) a_k (T^k - Tr^k) / k`; ideal mixture `s = sum q_i [s_i - R ln(q_i P / Pr_i)]`, zero fractions contribute zero; the residual entropy of each phase (`residual_entropy`) is added. Bisection in temperature inverts the total.
