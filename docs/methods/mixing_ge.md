# Methods of `src/mixing_ge.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## GeParams::reduced

Returns `Reduced { a: A, b: B }` with `A = a P / (R T)^2`, `B = b P / (R T)`, as `MixParams::reduced`.

## KijModel::new

Checks and stores three optional `n * n` matrices `a` (dimensionless), `b` (1/K), `c` (K). Errors (`Error::InvalidInput`): `n` is 0; a length other than 0 or `n * n`; an entry not finite; a nonzero diagonal (names `kij_a`, `kij_b`, `kij_c`). No symmetry is required.

## KijModel::value

Returns `k_ij(T) = A_ij + B_ij T + C_ij / T`; an empty matrix counts as zeros. This is the definition of the model.

## MixtureGe accessors

`count` and `family` return the number of components and the family. They calculate nothing.

## MixtureGe::new

Checks and stores the family, the components and a `KijModel`. Errors (`Error::InvalidInput`): `comps` empty or the model made for another count; a component field as in `Mixture::new`.

## huron_vidal_params

Calculates `a`, `b` and the partial terms for the Huron-Vidal rule, from activity coefficients `ln gamma_i` (caller-given).

Starting equations: the residual Helmholtz energy `A_res = -R T ln((v - b)/v) - (a / b) (1 / (s - e)) ln((v + s b)/(v + e b))`, with `(s, e) = deltas`; at `v = b` the attraction part is `-(a / b) L` with `L = ln((1 + s)/(1 + e)) / (s - e)`. The rule sets the excess of this energy at `v = b` equal to the molar excess Gibbs energy `gE` (zero excess volume), with `b = sum x_i b_i`.

Derivation: `a / b = sum_i x_i a_i / b_i - gE / L`. Then `n^2 a = (n b)(sum_i n_i a_i / b_i - n gE / L)`, and with `d(n gE)/d n_i = R T ln gamma_i`, differentiating with respect to `n_i` and dividing by `n` gives `abar_i = b_i (a / b) + b (a_i / b_i - R T ln gamma_i / L)`, `bbar_i = b_i`.

The assumption (excess energy at `v = b`) is the Huron-Vidal rule; no paper was read, and the function does not claim a published coefficient.

## ln_phi_ge

Calculates `ln phi_i` for any rule of the module, from `abar_i` and `bbar_i` in `work[0..2n]`.

Starting equation: `A_res` of `huron_vidal_params`. Differentiating `n A_res` at fixed `T` and total volume with `abar_i = d(n^2 a)/d n_i / n` and `bbar_i = d(n b)/d n_i` gives
`ln phi_i = (bbar_i / b) q - ln(Z - B) - (A / B)(abar_i / a - bbar_i / b) L'`, with `q = B / (Z - B) - A Z / ((Z + s B)(Z + e B))`, `L' = ln((Z + s B)/(Z + e B)) / (s - e)`, `A = a P / (R T)^2`, `B = b P / (R T)`.

Range: `t`, `p`, `z` positive and `z > B`; `a`, `b` positive; result finite (`Error::NoValue`).

## vdw_asym_params

Applies the van der Waals one-fluid rule with the asymmetric `k_ij(T)` of `KijModel`: `a_ij = (1 - k_ij) sqrt(a_i a_j)`, `a = sum_ij x_i x_j a_ij`, `b = sum x_i b_i`; the partial term is `abar_i = sum_j x_j (a_ij + a_ji)` and `bbar_i = b_i`, written to `work[0..2n]`. Errors: `x`, `t`, `work`, `kij` (a value not finite or `>= 1`), or a pure-component error. It is the stated rule with a temperature-dependent matrix; it is a definition, not a result.

## wong_sandler_params

Calculates `a`, `b` and the partial terms of the Wong-Sandler rule: `D = sum_i x_i a_i / (b_i R T) - gE / (L R T)`, `E_ij = (1/2)((b_i - a_i / R T) + (b_j - a_j / R T))(1 - k_ij)`, `Q = sum_ij x_i x_j E_ij`, `b = Q / (1 - D)`, `a = D b R T`; with `D_i = a_i / (b_i R T) - ln gamma_i / L` and `Q_i = sum_j x_j (E_ij + E_ji) - Q`: `bbar_i = b + (Q_i - b (1 - D_i)) / (1 - D)`, `abar_i = R T (D_i b + D bbar_i)`. The code evaluates these formulas; their derivation is not written in full here.
