# Methods of `src/eos.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## Family::deltas

Returns the pair `(d1, d2)` of the denominator `(v + d1 b)(v + d2 b)`: van der Waals `(0, 0)`, SRK `(1, 0)`, PR and PR78 `(1 + sqrt(2), 1 - sqrt(2))`, as `f64` values rounded once to `T`. The forms are those of the works named in the register; they were not read.

## Reduced::ln_z_minus_b

Calculates `ln(Z - B)`. Derivation: `Z - B = 1 + ((Z - 1) - B)`. The code uses `ln_1p((Z - 1) - B)` when `|(Z - 1) - B| < 1/2`, else `ln(Z - B)`; the first form keeps the relative accuracy near the ideal gas. Range: `Z > B`.

## Reduced::log_term

Calculates `L = ln((Z + d1 B) / (Z + d2 B)) / (d1 - d2)`, and `B / Z` for van der Waals (the limit as `d1 - d2` goes to 0 with `d1 = d2 = 0`). Derivation of the form used: `(Z + d1 B) / (Z + d2 B) = 1 + (d1 - d2) B / (Z + d2 B)`, so `L = ln_1p(((d1 - d2) B) / (Z + d2 B)) / (d1 - d2)`. The code evaluates this `ln_1p` form because it keeps the relative accuracy when `B / Z` is small. Range: `Z > B >= 0`.

## alpha

Calculates the temperature factor `alpha = (1 + m (1 - sqrt(tr)))^2` with `m = m_factor(family, omega)` and `tr = T / Tc`; van der Waals gives 1. Range: `omega` finite in `[-1, 3]`, `tr` finite and positive, and `1 + m (1 - sqrt(tr)) > 0` (else `Error::InvalidInput`, name `tr`). One square root, one square. The form is that of Soave (1972) and Peng and Robinson (1976); not read.

## m_factor

Calculates the factor `m(omega)` of the alpha function. van der Waals: 0. SRK: `0.480 + 1.574 w - 0.176 w^2`. PR: `0.37464 + 1.54226 w - 0.26992 w^2`. PR78: the PR polynomial for `w <= 0.491`, else `0.379642 + 1.48503 w - 0.164423 w^2 + 0.016666 w^3`.

The polynomial is evaluated by Horner's rule in `f64` (`omega` widened to `f64`) and rounded once to `T`. Range: `omega` finite in `[-1, 3]` (`Error::InvalidInput`, name `omega`). The coefficients are the published ones as recalled by the seed author; the papers were not read (`read: none`), so a coefficient cannot be confirmed here.

## omega_a

Returns `Omega_a` of the family as `T`, in the relation `a(Tc) = Omega_a (R Tc)^2 / Pc`. The values are `f64` constants of the code, rounded once to `T`. They follow from the conditions at the critical point (first and second derivative of `P` with respect to `v` are 0, a triple root of the cubic); the tests check the constants against those conditions at 80 digits with the oracle. The derivation is not written here, and the constants were not read from a paper, so the function stays in the gap list. No range, no errors.

## omega_b

Returns `Omega_b` of the family as `T`, in `b = Omega_b R Tc / Pc`. Same status as `omega_a`: `f64` constants rounded once to `T`, checked against the critical-point conditions in the tests, not derived in full here and not read from a paper.

## pure_a

Calculates the attraction parameter `a(T)` in Pa m^6/mol^2. Starting equation (the definition in the module doc of `src/eos.rs`): `a(T) = Omega_a (R Tc)^2 / Pc * alpha(T)`. Steps: `ac = Omega_a (R Tc)(R Tc) / Pc`, `s = 1 + m (1 - sqrt(T / Tc))`, `a = ac (s s)`. Range: component fields finite and positive (`omega` in `[-1, 3]`), `t` finite and positive, `s > 0`.

## pure_b

Calculates the co-volume `b = Omega_b R Tc / Pc` in m^3/mol, by the definition of `b` in the module doc of `src/eos.rs`. Range: `tc` and `pc` finite and positive.

## pure_da_dt

Calculates `da/dT` in Pa m^6/(mol^2 K). Starting equation: `a(T) = ac s^2` with `s = 1 + m (1 - sqrt(T / Tc))` and `ac = Omega_a (R Tc)^2 / Pc` (see `pure_a`). Derivation: `d sqrt(T / Tc) / dT = 1 / (2 Tc sqrt(T / Tc))`, so `ds/dT = -m / (2 Tc sqrt(T / Tc))` and `da/dT = 2 ac s ds/dT = -(ac m s) / (Tc sqrt(T / Tc))`. The code evaluates this last form in the order `-(ac m s) / (Tc sqrt(T / Tc))`. It is 0 for van der Waals (`m = 0`). Ranges and errors as `pure_a`.
