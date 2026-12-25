# Methods of `src/roots.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## z_phase

Selects the root of `z_roots` for a phase: `Liquid` the smallest, `Vapor` the largest, `Stable` the root with the least `g(Z) = ((Z - 1) - ln(Z - B)) - (A / B) L(Z)` (it starts with the smallest root and takes a later one only when its `g` is strictly less). Errors as `z_roots`.

## z_roots

Calculates the real roots `Z > B` of the cubic in `Z`, ascending. With `(d1, d2) = deltas`, `u = d1 + d2`, `w = d1 d2`: `Z^3 + c2 Z^2 + c1 Z + c0 = 0` with `c2 = (u - 1) B - 1`, `c1 = A + w B B - u B (B + 1)`, `c0 = -(A B + w B B (B + 1))`. Steps: depressed cubic `t^3 + p t + q`, `disc = (q/2)^2 + (p/3)^3`; `disc > 0`: Cardano form with a real cube root; else the trigonometric form `t = 2 r cos(acos(clamp(-h / r^3, -1, 1)) / 3)`. The largest root is polished by at most 4 Newton steps; the other two come from the deflated quadratic (backward deflation, which keeps small liquid roots accurate), each polished; the roots `> B` are kept and sorted. Range: `A` finite and `>= 0`, `B` finite and `> 0`; `Error::NoValue` when no root exceeds `B`.
