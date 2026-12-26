# Methods of `src/residual.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## residual_enthalpy

Calculates the residual enthalpy of a phase at `(T, P)` and root `Z`. After `mixture_params` (`a`, `b`, `da = da/dT`) and with `L = r.log_term(Z)`, `L / b = ln((v + d1 b)/(v + d2 b)) / (b (d1 - d2))` (the integral of the attraction term) and `ln(Z - B)` from `r.ln_z_minus_b`: `h_res = R T (Z - 1) + ((T da - a) L) / b`. Range: `x` fractions; `t`, `p`, `z` positive; `z > B` (`Error::InvalidInput`, name `z`); result finite (`Error::NoValue`). `g_res / (R T)` equals `sum x_i ln phi_i` on a root. Textbook departure functions; no source was read.

## residual_entropy

Calculates the residual entropy of a phase at `(T, P)` and root `Z`. After `mixture_params` (`a`, `b`, `da = da/dT`) and with `L = r.log_term(Z)`, `L / b = ln((v + d1 b)/(v + d2 b)) / (b (d1 - d2))` (the integral of the attraction term) and `ln(Z - B)` from `r.ln_z_minus_b`: `s_res = R ln(Z - B) + (da L) / b`. Range: `x` fractions; `t`, `p`, `z` positive; `z > B` (`Error::InvalidInput`, name `z`); result finite (`Error::NoValue`). `g_res / (R T)` equals `sum x_i ln phi_i` on a root. Textbook departure functions; no source was read.

## residual_gibbs

Calculates the residual gibbs of a phase at `(T, P)` and root `Z`. After `mixture_params` (`a`, `b`, `da = da/dT`) and with `L = r.log_term(Z)`, `L / b = ln((v + d1 b)/(v + d2 b)) / (b (d1 - d2))` (the integral of the attraction term) and `ln(Z - B)` from `r.ln_z_minus_b`: `g_res = (R T (Z - 1) - (a L) / b) - R T ln(Z - B)`. Range: `x` fractions; `t`, `p`, `z` positive; `z > B` (`Error::InvalidInput`, name `z`); result finite (`Error::NoValue`). `g_res / (R T)` equals `sum x_i ln phi_i` on a root. Textbook departure functions; no source was read.
