# Methods of `src/rachford_rice.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## phase_compositions

Calculates the liquid `x` and vapor `y` compositions at vapor fraction `V`.

Derivation: from the material balance `z_i = (1 - V) x_i + V y_i` and `y_i = K_i x_i` (see `rachford_rice`): `x_i = z_i / (1 + V (K_i - 1))` and `y_i = K_i x_i`, with `z` normalized.

Steps in the code: for `z_i > 0`, `x_i = zs_i / den_i` with `den_i = (K_i - 1) V + 1` (one rounding); `x_i = 0` when `z_i = 0`; `y_i = K_i x_i`. Range: `v` finite; `1 + V (K_i - 1) > 0` for each `z_i > 0` (else `Error::InvalidInput`, name `v`); `x`, `y` long enough.

## rachford_rice

Calculates the vapor fraction `V` of a feed with K values `K_i`.

Derivation. For a feed `z` (normalized, `sum z_i = 1`) that splits into liquid `x` and vapor `y` with `y_i = K_i x_i`, the balance of component `i` is `z_i = (1 - V) x_i + V y_i = x_i (1 + V (K_i - 1))`, so `x_i = z_i / (1 + V (K_i - 1))`. Since `sum y_i - sum x_i = 0`, `g(V) = sum_i z_i (K_i - 1) / (1 + V (K_i - 1)) = 0`. This is the Rachford-Rice equation; Rachford and Rice (1952) is the origin of the procedure and is listed only as see-also (not read).

Steps (the code, `src/rachford_rice.rs`): over `z_i > 0`, `lo = 1 / (1 - K_max)`, `hi = 1 / (1 - K_min)`, `V = 1/2`. At most 200 times: `g` and `g'` with `den_i = (K_i - 1) V + 1` (one rounding); `g = 0` returns `V`; `g > 0` sets `lo = V`, else `hi = V`; Newton step `vn = V - g / g'`, replaced by `(lo + hi) / 2` when it is not strictly inside `(lo, hi)`; stop when `|vn - V| <= 4 eps |vn|` or `hi - lo <= 4 eps max(|lo|, |hi|)`. Then `Error::NoConvergence`. On `(lo, hi)` the function `g` falls from `+inf` to `-inf` (each term has derivative `-z_i (K_i - 1)^2 / den_i^2 < 0`), so the root is unique there; it may be below 0 or above 1 (negative flash).

Range: `z` fractions, `k` finite and positive, one `K > 1` and one `K < 1` over `z_i > 0` (`Error::InvalidInput`, name `k`).
