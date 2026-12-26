# Methods of `src/wilson.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

All functions use `e = (5.373 (1 + omega)) (1 - tc / t)`. The factor `5.373 (1 + omega)` is computed in `f64` and rounded once to `T`; the rest uses `T`. `t` is in K and `p`, `pc` in Pa. The correlation is the Wilson K-value estimate; the paper is not in the register and no source was read.

## wilson_k

Calculates the K value `K = (pc / p) exp(e)`. Steps: check the component (`tc`, `pc`, `omega`), `t`, `p` finite and `> 0`; evaluate `e`; return `(pc / p) exp(e)`. Errors: `InvalidInput`; `NoValue` when the result is not finite.

## wilson_ln_k

Calculates `ln K = ln(pc / p) + e` with the same checks as `wilson_k`. It stays finite where `K` overflows or underflows. Errors: `InvalidInput`; `NoValue`.

## wilson_pressure

Calculates `pc exp(e)`, the pressure at which `K = 1`, an estimate of the vapor pressure. Checks the component and `t`. Errors: `InvalidInput`; `NoValue`.

## wilson_bubble_pressure

Calculates `P = sum_i x_i pc_i exp(e_i)` at `t`, for a liquid of mole fractions `x` (normalized by their sum). Checks every component, `x` (`n` finite entries `>= 0`, finite positive sum) and `t`. Components with `x_i = 0` are skipped. Sum in index order; `NoValue` when not finite.

## wilson_dew_pressure

Calculates `P = 1 / sum_i (y_i / (pc_i exp(e_i)))` at `t`, for a vapor of mole fractions `y` (normalized). Checks and skipping as in `wilson_bubble_pressure`.

## wilson_bubble_temperature

Finds `T` in K with `sum_i x_i K_i(T, p) = 1` at pressure `p`. Let `u = 1 / T`. The residual is `r(u) = ln sum_i exp(ln x_i + ln pc_i - ln p + b_i (1 - tc_i u))`, with `b_i = 5.373 (1 + omega_i)`, evaluated by log-sum-exp (the largest term is taken out); its derivative is `sum w_i (-b_i tc_i) / sum w_i`. Steps: check components, `x`, `p`; if `p` is not above the floor from components with `omega <= -1` (constant correlation), or `r(0) <= 0`, return `NoValue`; start with `hi` = largest `1 / tc_i`, doubling up to 100 times until `r(hi) <= 0`; then at most 100 Newton steps on `u` inside the bracket `[lo, hi]`, falling back to bisection when the Newton step leaves the bracket; stop when `|r| <= epsilon` or the bracket is within `4 epsilon u`; return `1 / u`. Errors: `InvalidInput`; `NoValue` when no finite positive temperature exists; `NoConvergence` after 100 steps. The iteration is written for this crate; its convergence is not proved here.

## wilson_dew_temperature

Finds `T` with `sum_i y_i / K_i(T, p) = 1`. Same method as `wilson_bubble_temperature` with the sign of the exponent reversed (`sign = -1`) and the residual and its derivative negated, so that the bracket logic is the same. The bubble-pressure floor does not apply.

## wilson_vapor_fraction

Calculates the vapor fraction `V` of feed `z` at `t`, `p`. Steps: check `comps` not empty, `z`, `t`, `p`, and `k` of at least `n` entries; write `K_i = wilson_k(comp_i, t, p)` into `k`; solve the Rachford-Rice equation for `z` and `K` with `rachford_rice`. Errors: `InvalidInput`, and the errors of `wilson_k` and `rachford_rice`.

## wilson_flash

Calculates `V` as `wilson_vapor_fraction`, then the phase compositions `x`, `y` with `phase_compositions(z, K, V, x, y)`. Writes `K`, `x`, `y` into the caller slices (each at least `n` entries) and returns `V`. Errors: `InvalidInput` for `comps`, `z`, `t`, `p`, `k`, `x`, `y`, and the errors of the called functions.
