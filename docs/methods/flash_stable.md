# Methods of `src/flash_stable.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## pt_flash_stable

Calculates a stability-screened PT flash. It runs the existing two-trial stability test (`stability_test`); a nonnegative result returns `Single` with a NaN vapor fraction. Otherwise it solves `r(u) = ln phi(L) - ln phi(V) - u = 0` for `u = ln K`, with Rachford-Rice and the phase compositions at each evaluation. The loop uses a geometric-tail acceleration of successive substitution (`r / (1 - lambda)` with `lambda = dot(r, r_old) / dot(r_old, r_old)`) and a finite-difference Newton step (`h = sqrt(eps)(1 + |u_j|)`, dense solve with partial pivoting). A proposal is accepted only when the residual norm falls and `0 < V < 1`; otherwise successive substitution is tried with repeated halving. Stop: residual below `2^12 eps`, at most 500 iterations (then `Error::NoConvergence`). Scratch: `n*n + 12*n` entries. The stability screen is not a proof of global stability.
