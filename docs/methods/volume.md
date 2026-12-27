# Methods of `src/volume.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## pressure

Calculates the pressure `P` in Pa of a mixture at temperature `t` (K) and molar volume `v` (m^3/mol): `P = R t / (v - b) - a / ((v + d1 b) (v + d2 b))`, with `R` = `GAS_CONSTANT`, `(d1, d2)` = `Family::deltas()` and `a`, `b` the mixture parameters. Steps: check `x` (`n` finite entries `>= 0`, finite positive sum), `t`, `v` finite and `> 0`, and `work` of at least `3 n` entries; call `mixture_params` for `a` and `b`; require `v > b`; evaluate the formula in the order written. Errors: `InvalidInput` for `x`, `t`, `v`, `work`, or `v <= b`, and the errors of `mixture_params`; `NoValue` when `P` is not finite. Cancellation near `v = b` loses accuracy.

Derivation: the equation is the definition of the cubic family of this crate (module doc of `src/eos.rs`): the hard-core term `R t / (v - b)` plus the attraction `-a / ((v + d1 b)(v + d2 b))`, where the four members differ only in `(d1, d2)`. With `v = Z R t / P`, `A = a P / (R t)^2`, `B = b P / (R t)` it becomes `1 = 1 / (Z - B) - A / ((Z + d1 B)(Z + d2 B))`, because `v - b = (R t / P)(Z - B)` and `(v + d b) = (R t / P)(Z + d B)`; this is the equation that `z_roots` solves (see there). The test `pressure_at_root_volume_returns_p` in `tests/citation_values.rs` calls `pressure` at `v = Z R t / P` for the liquid and vapor root and gets `P` back.

## translated_volume

Calculates the translated molar volume `v_t = v - sum_i (x_i / s) c_i` in m^3/mol, with `s = sum x_i`. Steps: check `x` (not empty, finite entries `>= 0`, finite positive sum `s`), `c` (same length as `x`, finite entries), `v` finite; sum `(x_i / s) c_i` in index order from 0; subtract it from `v`. Errors: `InvalidInput` for `x`, `c`, `v`; `NoValue` when the result is not finite. The result is not checked for positivity. The shifts are caller input.

Definition: the translated volume of a mixture is `v_t = v - c` with `c = sum_i x_i c_i` (`x_i` normalized) and constant `c_i`; the rule is this crate's definition of the shift and it is linear in the amounts. The result is not checked for positivity. The test `volume_shift_formulas` (`tests/citation_values.rs`) checks the sum.

## ln_phi_shift

Calculates `-(c p) / (R t)`, the dimensionless amount that is added to `ln phi_i` of the untranslated equation of state, with `c` the volume shift of the component in m^3/mol, `p` in Pa and `t` in K. Steps: check `c` finite, `t` and `p` finite and `> 0`; evaluate `-(c p) / (R t)`. Errors: `InvalidInput` for `c`, `t`, `p`; `NoValue` when the result is not finite.

Derivation: `ln phi_i = (1 / (R T)) integral from 0 to P of (vbar_i - R T / P') dP'` at constant `T`, with `vbar_i` the partial molar volume. Since `n v_t = n v - sum n_i c_i`, `vbar_i,t = vbar_i - c_i`, and so `ln phi_i,t = ln phi_i - c_i P / (R T)`: the shift is the same for both phases at the same `T, P`. Therefore `K_i = phi_i(L) / phi_i(V)` and the phase equilibrium do not change; only the volumes do.
