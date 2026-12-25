# Methods of `src/envelope.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## critical_point

Solves for the critical point of feed `z` from a default guess: `T` is the weighted critical temperature of the components and the volume is `3.9 b` of the feed. It calls `critical_point_from`.

## critical_point_from

Solves `lambda_min(S) = 0` for `S_ij = sqrt(z_i z_j) Q_ij`, where `Q_ij` are the second derivatives of `mu_i = ln(phi_i x_i P)` at fixed `T` and `V`, and the cubic condition `sum_i u_i d2 mu_i / de2 = 0` (second difference along `n + e u`) for the null direction `u`. A damped two-variable Newton method on `(ln T, ln V)` with forward differences solves both; the accuracy is about `eps^(1/2)` relative. Errors name `z`, `guess` or `work`; a failed iteration is `Error::NoConvergence`.

## critical_work_size

Returns the number of floating-point work entries that `critical_point` and `critical_point_from` need for `n` components (a fixed formula of `n` in the code); `usize::MAX` on overflow.

## full_envelope_work_size

Returns the number of floating-point work entries that `full_phase_envelope` needs for `n` components (a fixed formula of `n` in the code); `usize::MAX` on overflow.

## full_phase_envelope

Traces the bubble and dew branches to the critical point (using `phase_envelope_with_options` and `critical_point_from`) and joins them into one list of samples. The seed temperature must be below the critical temperature, where both branches converge.

## phase_envelope

Traces regular bubble samples (up to `out.len()`) from seed temperature `t`, by calling `phase_envelope_with_options` with a positive step of 1/32 and the bubble branch. See that section.

## phase_envelope_with_options

Traces a finite regular bubble or dew segment by local-parameter Newton continuation. Unknowns: `(u, ln T, ln P)` with `u_i = ln(y_i / x_i)`; equations: `F_i = u_i + ln phi_i(V) - ln phi_i(L) = 0` and `ln(sum of incipient amounts) = 0`. Steps: seed from the saturation solver (Wilson estimates if its substitution cap is hit); tangent from `DF v = 0` with the coordinate of largest absolute derivative fixed; predictor along that coordinate; Newton corrector with that coordinate fixed (forward differences `sqrt(eps)(1 + |q_j|)`, dense solve with partial pivoting, backtracking halves a correction until the residual falls); a failed predictor halves the step. Residual budget `4096 eps`; at most 100 Newton steps. It does not cross a critical point, join branches or certify stability.
