# Methods of `src/alpha.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## alpha_derivs

Calculates the dimensionless alpha function of the chosen form and its first two derivatives with respect to `T`: `(alpha, dalpha/dT, d2alpha/dT2)` at `T` and the critical temperature `Tc`.

With `u = T / Tc`, the code works on `u` and divides the first derivative by `Tc` and the second by `Tc^2`.

* Redlich-Kwong 1949: `alpha = u^(-1/2)`, `alpha' = -u^(-3/2)/2`, `alpha'' = 3 u^(-5/2)/4` (derivatives with respect to `u`).
* Twu: `alpha = u^(N (M - 1)) exp(L (1 - u^(N M)))`; with `g = (N (M - 1) - L N M u^(N M)) / u` and `g' = (-N (M - 1) - L N M (N M - 1) u^(N M)) / u^2`: `alpha' = alpha g`, `alpha'' = alpha (g^2 + g')`. Powers use `exp(e ln u)`.
* Mathias-Copeman: `w = 1 - sqrt(u)`, `alpha = f^2`, `f = 1 + c1 w + c2 w^2 + c3 w^3` for `u < 1`, `f = 1 + c1 w` for `u >= 1`; `alpha' = 2 f f'`, `alpha'' = 2 f'^2 + 2 f f''`.

Range and errors: `tc` and `t` finite and positive; form parameters finite; the Mathias-Copeman root factor must stay positive. Errors are `Error::InvalidInput` with the argument name. No iteration and no branch other than the form and `u < 1`.

Source: the Redlich-Kwong form and the Mathias-Copeman polynomial are published in the two works of the register; neither was read (`read: none`), so this function stays in the gap list. The derivatives are derived here from the stated forms (see the module doc of `src/alpha.rs`).

## ln_phi_alpha

Calculates `ln phi` of a pure fluid at `T`, `P` for the chosen phase, and returns `(ln phi, Z)`. Steps: the reduced parameters `A`, `B` from `pure_a_derivs` and `pure_b`; `Z = z_phase(family, A, B, phase)`; then the closed form of `ln_phi` (see its section) for one component, with the weights `1` and `2` of the single-component sums. Errors as `z_alpha`.

Derivation: see `ln_phi` in `docs/methods/fugacity.md`; for one component the weights are `b_i / b = 1` and `2 sum_j x_j a_ij / a = 2`, so `ln phi = Z - 1 - ln(Z - B) - (A / B) L`, and the derivation does not depend on the form of `a(T)`.

## mixture_ln_phi_alpha

Calculates `ln phi_i` of each component and returns `Z`. It computes `Z` as `mixture_z_alpha` does, then uses the closed form of `ln_phi` (see its section) with `a_i` of each component taken from its alpha form, and writes `out[0..n]`. Errors as `mixture_z_alpha`, and `out` shorter than `n`.

Derivation: see `ln_phi` in `docs/methods/fugacity.md`; the derivation holds for any `a_i(T)`, so the alpha form of each component enters only through `a_i` and `sqrt(a_i a_j)`.

## mixture_pressure_alpha

Calculates the pressure of a mixture at `T` and `v` with one alpha form per component. The code computes `a_i(T)` of each component with its form, then the van der Waals one-fluid rules `a = sum_ij x_i x_j (1 - kij) sqrt(a_i a_j)` and `b = sum_i x_i b_i` (`x` normalized), and evaluates `P = R T / (v - b) - a / ((v + d1 b)(v + d2 b))`. Range: `x` finite, nonnegative, positive sum; `v > b`; `work` of at least `ALPHA_WORK * n` entries. Errors are `Error::InvalidInput` with the argument name.

Derivation: the pressure equation is the definition of the family (see `pressure`); `a_i(T)` come from the alpha forms and the one-fluid rules are the definition in `mixture_params`. The function evaluates them in the order written.

## mixture_z_alpha

Calculates `Z` of a mixture at `T`, `P` for the phase in `cond`. It forms `a` and `b` as in `mixture_pressure_alpha`, then `A = a P / (R T)^2`, `B = b P / (R T)`, and calls `z_phase`. Errors as `mixture_pressure_alpha`, `p` not positive, and those of `z_phase`.

Derivation: with the one-fluid `a`, `b` (the definition in `mixture_params`) the mixture is a single fluid of the same cubic, so the derivation of the cubic in `z_roots` and the root choice in `z_phase` apply with `A = a P / (R T)^2`, `B = b P / (R T)`.

## pressure_alpha

Calculates the pressure of a pure fluid in Pa from `T` in K and the molar volume `v` in m^3/mol:

`P = R T / (v - b) - a(T) / ((v + d1 b)(v + d2 b))`

with `a(T)` from `pure_a_derivs` for the chosen alpha form, `b = Omega_b R Tc / Pc` and `(d1, d2)` from the family. The function evaluates this equation once. Range: `v` finite and greater than `b`; errors are `Error::InvalidInput` (`v`) and those of `alpha_derivs`. No branch other than the checks, no iteration.

## pure_a_derivs

Calculates `a(T)`, `da/dT` and `d2a/dT2` of a pure component, in Pa m^6/mol^2 and its derivatives per K and per K^2.

Starting equation: `a(T) = ac alpha(T / Tc)` with `ac = Omega_a (R Tc)^2 / Pc` (the definition of `a` in the module doc of `src/alpha.rs`).

Derivation: with `u = T / Tc`, the chain rule gives `da/dT = ac alpha'(u) / Tc` and `d2a/dT2 = ac alpha''(u) / Tc^2`.

Steps in the code: check the component (`tc`, `pc`, `omega`), take `Omega_a` of the family, call `alpha_derivs` for `(alpha, alpha', alpha'')` at `T`, then multiply by `ac`. No branch, no iteration. Errors: those of `alpha_derivs` and of the component fields.

## z_alpha

Calculates the compressibility factor `Z` of a pure fluid at `T` and `P` for the chosen phase. The code calls `pure_a_derivs`, forms `A = a P / (R T)^2` and `B = b P / (R T)`, and gives them to `z_phase` (see the section `z_phase`), which finds the roots of the cubic in `Z` and selects the liquid, vapor or stable root. Errors: those of `alpha_derivs`, `p` not positive, and those of `z_phase`.

Derivation: `A = a P / (R T)^2` and `B = b P / (R T)` are the reduced forms of `a` and `b` in the cubic of `z_roots`; the derivation of the cubic is in the section `z_roots` of `docs/methods/roots.md`, the root choice in `z_phase`. `a(T)` is the `a` of the alpha form chosen; the derivation does not depend on it.
