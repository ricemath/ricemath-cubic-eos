# Methods of `src/envelope.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## critical_point

Solves for the critical point of feed `z` from a default guess: `T` is the weighted critical temperature of the components and the volume is `3.9 b` of the feed. It calls `critical_point_from`.

See `critical_point_from` for the equations. Derivation: at constant `T` and total volume `V` the Helmholtz energy of the amounts `n` has the second-order form `(1/2) sum_ij (dmu_i / dn_j) dn_i dn_j`. At the critical point it has a zero eigenvalue with the direction `u`, and the third-order term along `u` is zero too: with `D = q2 s^2 + q3 s^3 + ...` the expansion of the tangent plane distance along `n + s u`, the feed is stable only if `q2 >= 0`, and the boundary of stability is `q2 = 0`; at the critical point the boundary has a cusp, so `q3 = 0` as well (else the sign of `D` changes with `s`). The Hessian is symmetric by equality of mixed derivatives. Write `D = diag(sqrt(z_i))`, so `S = D Q D` represents the same quadratic form in scaled coordinates. If `S e = 0`, the amount direction is `u = D e` and `Q u = 0`; the code normalizes this direction before taking its differences; `lambda_min(S) = 0` is the first condition and `sum_i u_i d2mu_i / de2 = 0` along the null direction (second difference along `n + e u`) is the second. They are two equations for `(T, V)`; the code solves them with a damped Newton method in `(ln T, ln V)` with a two-by-two finite-difference Jacobian for the two residuals, updating both coordinates together. The pressure follows from the equation of state at `(T, V)`. The test `critical_point_of_pure_fluid` (`tests/citation_values.rs`) calls this function for one component.

## critical_point_from

Solves `lambda_min(S) = 0` for `S_ij = sqrt(z_i z_j) Q_ij`, where `Q_ij = dmu_i / dn_j` are the first amount derivatives of `mu_i = ln(phi_i x_i P)` at fixed `T` and `V` (the second derivatives of the dimensionless Helmholtz energy), and the cubic condition `sum_i u_i d2 mu_i / de2 = 0` (second difference along `n + e u`) for the null direction `u`. A damped two-variable Newton method on `(ln T, ln V)` with forward differences solves both; the accuracy is about `eps^(1/2)` relative. Errors name `z`, `guess` or `work`; a failed iteration is `Error::NoConvergence`.

Derivation: at constant `T` and total volume `V` the Helmholtz energy of the amounts `n` has the second-order form `(1/2) sum_ij (dmu_i / dn_j) dn_i dn_j`. At the critical point it has a zero eigenvalue with the direction `u`, and the third-order term along `u` is zero too: with `D = q2 s^2 + q3 s^3 + ...` the expansion of the tangent plane distance along `n + s u`, the feed is stable only if `q2 >= 0`, and the boundary of stability is `q2 = 0`; at the critical point the boundary has a cusp, so `q3 = 0` as well (else the sign of `D` changes with `s`). The Hessian is symmetric by equality of mixed derivatives. Write `D = diag(sqrt(z_i))`, so `S = D Q D` represents the same quadratic form in scaled coordinates. If `S e = 0`, the amount direction is `u = D e` and `Q u = 0`; the code normalizes this direction before taking its differences; `lambda_min(S) = 0` is the first condition and `sum_i u_i d2mu_i / de2 = 0` along the null direction (second difference along `n + e u`) is the second. They are two equations for `(T, V)`; the code solves them with a damped Newton method in `(ln T, ln V)` with a two-by-two finite-difference Jacobian for the two residuals, updating both coordinates together. The pressure follows from the equation of state at `(T, V)`. The test `critical_point_of_pure_fluid` (`tests/citation_values.rs`) checks that one component gives its own `Tc` and `Pc`, and that analytic `dP/dv` and `d2P/dv2` from the defining pressure vanish at the returned state.

## critical_work_size

Returns the number of floating-point work entries that `critical_point` and `critical_point_from` need for `n` components (a fixed formula of `n` in the code); `usize::MAX` on overflow.

## full_envelope_work_size

Returns the number of floating-point work entries that `full_phase_envelope` needs for `n` components (a fixed formula of `n` in the code); `usize::MAX` on overflow.

## full_phase_envelope

Traces the bubble and dew branches to the critical point (using `phase_envelope_with_options` and `critical_point_from`) and joins them into one list of samples. The seed temperature must be below the critical temperature, where both branches converge.

Derivation: the bubble and dew branches are traced with the continuation of `phase_envelope_with_options` (equations and tangent there) up to the critical point of `critical_point_from` (conditions there); at the critical point the two phases are equal, `ln K = 0`, so the branches meet and are joined in order of the samples.

## phase_envelope

Traces regular bubble samples (up to `out.len()`) from seed temperature `t`, by calling `phase_envelope_with_options` with a positive step of 1/32 and the bubble branch. See that section.

Derivation: see `phase_envelope_with_options` (this function only sets the options). On a phase boundary `K_i = y_i / x_i = phi_i(L) / phi_i(V)`, so with `u_i = ln K_i` the unknowns `(u, ln T, ln P)` satisfy `F_i = u_i + ln phi_i(V) - ln phi_i(L) = 0` and, for the incipient phase of amounts `y_i` over a fixed phase of composition `z`, `ln(sum y_i) = 0` (the incipient amounts are normalized). That is `n + 1` equations in `n + 2` unknowns: a curve. Continuation fixes one coordinate (the one with the largest absolute tangent component), steps it, and solves for the rest with Newton's method; the tangent `v` of the curve solves `DF v = 0` and gives the start of each step.

## phase_envelope_with_options

Traces a finite regular bubble or dew segment by local-parameter Newton continuation. Unknowns: `(u, ln T, ln P)` with `u_i = ln(y_i / x_i)`; equations: `F_i = u_i + ln phi_i(V) - ln phi_i(L) = 0` and `ln(sum of incipient amounts) = 0`. Steps: seed from the saturation solver (Wilson estimates if its substitution cap is hit); tangent from `DF v = 0` with the coordinate of largest absolute derivative fixed; predictor along that coordinate; Newton corrector with that coordinate fixed (forward differences `sqrt(eps)(1 + |q_j|)`, dense solve with partial pivoting, backtracking halves a correction until the residual falls); a failed predictor halves the step. Residual budget `4096 eps`; at most 100 Newton steps. It does not cross a critical point, join branches or certify stability.

Derivation: on a phase boundary `K_i = y_i / x_i = phi_i(L) / phi_i(V)`, so with `u_i = ln K_i` the unknowns `(u, ln T, ln P)` satisfy `F_i = u_i + ln phi_i(V) - ln phi_i(L) = 0` and, for the incipient phase of amounts `y_i` over a fixed phase of composition `z`, `ln(sum y_i) = 0` (the incipient amounts are normalized). That is `n + 1` equations in `n + 2` unknowns: a curve. Continuation fixes one coordinate (the one with the largest absolute tangent component), steps it, and solves for the rest with Newton's method; the tangent `v` of the curve solves `DF v = 0` and gives the start of each step. The test `phase_envelope_points_satisfy_equations` (`tests/citation_values.rs`) puts each sample into the equations.
