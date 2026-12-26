# Methods of `src/mixing.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## MixParams::reduced

Returns `Reduced { a: A, b: B }` with `A = a P / (R T)^2` and `B = b P / (R T)`, the reduced parameters of the cubic in `Z`; by definition of `A` and `B` in the module doc of `src/roots.rs`.

## Mixture accessors

`family`, `components`, `count` and `kij` return the stored family, the component slice, the number of components and the entry `k_ij` of the stored matrix (0 when the matrix is empty). They calculate nothing.

## Mixture::new

Checks and stores a family, a component slice and an optional `n * n` matrix `kij`. Errors (`Error::InvalidInput`): `comps` empty; `tc`, `pc` nonfinite or not positive; `omega` outside `[-1, 3]`; `kij` of a length other than 0 or `n * n`, an entry not finite or `>= 1`, not symmetric, or a nonzero diagonal. Component fields are checked in component order.

## mixture_d2a_dt2

Calculates the second temperature derivative of the mixture `a` at constant composition. Per component it forms `sqrt(a_i)`, its first derivative `-(root m) / (2 Tc s)` and its second derivative `(root m) / (4 T Tc s)` (`s = sqrt(T / Tc)`, `root = sqrt(Omega_a (R Tc)^2 / Pc)`), then sums over the pairs with `(1 - k_ij)`. Error `t` when `1 + m (1 - s) <= 0`.

Derivation: differentiate `da/dT` of `mixture_params` once more with `s_i = sqrt(a_i)`: `d2a/dT2 = sum_ij x_i x_j (1 - k_ij)(s_i'' s_j + 2 s_i' s_j' + s_i s_j'')`, which is `2 sum_i x_i s_i'' sum_j x_j (1 - k_ij) s_j + 2 sum_ij x_i x_j (1 - k_ij) s_i' s_j'` by symmetry. For the component `s_i = root (1 + m (1 - sqrt(T / Tc)))`: `s' = -root m / (2 Tc sqrt(T / Tc))` and `s'' = root m / (4 Tc^2 (T / Tc)^(3/2)) = root m / (4 T Tc sqrt(T / Tc))`, the forms of the code.

## mixture_params

Calculates `a`, `b`, `da/dT` of a mixture: `a = sum_i sum_j x_i x_j (1 - k_ij) sqrt(a_i) sqrt(a_j)`, `b = sum_i x_i b_i`, `da/dT = 2 sum_i x_i (d sqrt(a_i)/dT) sum_j x_j (1 - k_ij) sqrt(a_j)`, with `x` normalized. `work` receives `sqrt(a_i)`, `d sqrt(a_i)/dT` and `sum_j x_j a_ij` (3n entries).

Definition: the van der Waals one-fluid rules `a = sum_ij x_i x_j (1 - k_ij) sqrt(a_i a_j)` and `b = sum_i x_i b_i` are the mixing rules of this crate (with `k_ij` symmetric). Derivation of `da/dT`: write `s_i = sqrt(a_i)`; by the product rule `da/dT = sum_ij x_i x_j (1 - k_ij)(s_i' s_j + s_i s_j')`, and by the symmetry of `k_ij` the two terms are equal, so `da/dT = 2 sum_i x_i s_i' sum_j x_j (1 - k_ij) s_j`, the code. `b` does not depend on `T`.
