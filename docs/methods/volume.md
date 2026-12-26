# Methods of `src/volume.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## pressure

Calculates the pressure `P` in Pa of a mixture at temperature `t` (K) and molar volume `v` (m^3/mol): `P = R t / (v - b) - a / ((v + d1 b) (v + d2 b))`, with `R` = `GAS_CONSTANT`, `(d1, d2)` = `Family::deltas()` and `a`, `b` the mixture parameters. Steps: check `x` (`n` finite entries `>= 0`, finite positive sum), `t`, `v` finite and `> 0`, and `work` of at least `3 n` entries; call `mixture_params` for `a` and `b`; require `v > b`; evaluate the formula in the order written. Errors: `InvalidInput` for `x`, `t`, `v`, `work`, or `v <= b`, and the errors of `mixture_params`; `NoValue` when `P` is not finite. Cancellation near `v = b` loses accuracy. This is the generic cubic form; no source was read and no derivation is written here.

## translated_volume

Calculates the translated molar volume `v_t = v - sum_i (x_i / s) c_i` in m^3/mol, with `s = sum x_i`. Steps: check `x` (not empty, finite entries `>= 0`, finite positive sum `s`), `c` (same length as `x`, finite entries), `v` finite; sum `(x_i / s) c_i` in index order from 0; subtract it from `v`. Errors: `InvalidInput` for `x`, `c`, `v`; `NoValue` when the result is not finite. The result is not checked for positivity. The shifts are caller input. The volume translation is the form of the Péneloux paper; the paper was not read.

## ln_phi_shift

Calculates `-(c p) / (R t)`, the dimensionless amount that is added to `ln phi_i` of the untranslated equation of state, with `c` the volume shift of the component in m^3/mol, `p` in Pa and `t` in K. Steps: check `c` finite, `t` and `p` finite and `> 0`; evaluate `-(c p) / (R t)`. Errors: `InvalidInput` for `c`, `t`, `p`; `NoValue` when the result is not finite. The paper of Péneloux et al. gives the shift; it was not read.
