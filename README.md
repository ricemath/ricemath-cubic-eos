# ricemath-cubic-eos

Cubic equations of state in Rust for `f32` and `f64`: van der Waals, Soave-Redlich-Kwong (SRK),
Peng-Robinson (PR) and Peng-Robinson 1978 (PR78), the van der Waals one-fluid mixing rules with binary
interaction parameters, the roots of the cubic in `Z` with the choice of the liquid, vapor or stable root,
fugacity coefficients, residual enthalpy, entropy and Gibbs energy, the pressure from the volume and the
volume translation (Peneloux form), Wilson K values, the Rachford-Rice equation and a PT flash by successive
substitution. `no_std`, no allocation (caller work slices), no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`). The crate holds no component data: critical constants,
acentric factors and `kij` are caller inputs.

## Status: release 0.1 ready for the owner

All release 0.1 rows are complete. Version 0.1.0 is ready for the owner's first publish;
nothing is on crates.io yet, and `publish = false` remains set. See the
[release checklist](docs/release-checklist-0.1.md). The stability test and the PH flash
are deferred beyond release 0.1.

Every function is checked against an mpmath oracle at 60 digits (a second, independent computation at 80
digits must agree), against numpy and scipy plain forms in float64, and by properties (limits, monotonic
runs, material balances). The validity ranges of the models are documented, not checked.

```rust
use ricemath_cubic_eos::{Component, Family, MIX_WORK, Mixture, mixture_params};

let comps = [
    Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    Component { tc: 425.125, pc: 3.796e6, omega: 0.201 },
];
let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
let mut work = [0.0; 2 * MIX_WORK];
let p = mixture_params(&mix, &[0.4, 0.6], 300.0, &mut work).unwrap();
let r = p.reduced(300.0, 5e6); // A and B of the cubic in Z
```

## Functions

The 23 public numerical functions below are available at the crate root and through their modules.
Methods and ranges summarize `spec/*.yaml` (`formula` and `range_note`). Model validity is not checked.
Errors are the largest route O errors from [the validation report](docs/validation-report.json),
in units of `eps * scale` (`scale = |oracle|`); they are measured fixture errors, not global accuracy guarantees.

| Function | Module | Method | Stated range | f64 worst | f32 worst |
|---|---|---|---|---:|---:|
| `omega_a` | `eos` | Omega_a from the critical cubic triple root | Tc, Pc, T, Tr > 0; omega in [-1, 3]; alpha root factor > 0 | 0.000e0 | 2.532e-1 |
| `omega_b` | `eos` | Omega_b from the critical cubic triple root | Tc, Pc, T, Tr > 0; omega in [-1, 3]; alpha root factor > 0 | 0.000e0 | 2.303e-1 |
| `m_factor` | `eos` | Family-specific m(omega), PR78 switch at 0.491 | Tc, Pc, T, Tr > 0; omega in [-1, 3]; alpha root factor > 0 | 5.830e0 | 2.161e1 |
| `alpha` | `eos` | (1 + m (1 - sqrt(T/Tc)))^2 | Tc, Pc, T, Tr > 0; omega in [-1, 3]; alpha root factor > 0 | 2.263e1 | 2.915e1 |
| `pure_a` | `eos` | Omega_a (R Tc)^2 alpha / Pc | Tc, Pc, T, Tr > 0; omega in [-1, 3]; alpha root factor > 0 | 2.766e0 | 2.367e0 |
| `pure_da_dt` | `eos` | Temperature derivative of Omega_a (R Tc)^2 alpha / Pc | Tc, Pc, T, Tr > 0; omega in [-1, 3]; alpha root factor > 0 | 2.716e0 | 2.332e0 |
| `pure_b` | `eos` | Omega_b R Tc / Pc | Tc, Pc, T, Tr > 0; omega in [-1, 3]; alpha root factor > 0 | 9.738e-1 | 5.475e-1 |
| `mixture_params` | `mixing` | One-fluid double sum with (1 - kij) sqrt(a_i a_j); linear b; analytic da/dT | Valid components/kij; x >= 0, sum > 0; T > 0; work >= 3n | 3.554e0 | 3.153e0 |
| `z_roots` | `roots` | Cubic: trigonometric/Cardano form, Newton polish, backward deflation | Finite A >= 0, B > 0; fixtures B 1e-6..0.1, A 0..2; excludes double roots/ties | 2.395e0 | 5.197e0 |
| `z_phase` | `roots` | Select liquid/vapor root or least residual Gibbs energy | Finite A >= 0, B > 0; fixtures B 1e-6..0.1, A 0..2; excludes double roots/ties | 2.059e0 | 2.332e0 |
| `ln_phi` | `fugacity` | Residual Helmholtz derivative form, stable logarithms | Valid x, T, P, Z; Z > B; fixtures 1e3..5e7 Pa, both roots | 1.064e2 | 1.053e2 |
| `residual_enthalpy` | `residual` | R T (Z - 1) + (T da/dT - a) L / b | As ln_phi; same 12 fixture states | 1.766e0 | 2.387e0 |
| `residual_entropy` | `residual` | R ln(Z - B) + (da/dT) L / b | As ln_phi; same 12 fixture states | 1.607e0 | 2.352e0 |
| `residual_gibbs` | `residual` | R T (Z - 1) - a L / b - R T ln(Z - B) | As ln_phi; same 12 fixture states | 8.756e3 | 2.356e3 |
| `pressure` | `volume` | R T / (v - b) - a / ((v + d1 b)(v + d2 b)) | v > b; caller shifts; fixtures 1.0001b, 2b, 100b and 12 states | 1.527e5 | 6.189e4 |
| `translated_volume` | `volume` | v - sum x_i c_i | v > b; caller shifts; fixtures 1.0001b, 2b, 100b and 12 states | 0.000e0 | 2.870e-1 |
| `ln_phi_shift` | `volume` | -c_i P / (R T) | v > b; caller shifts; fixtures 1.0001b, 2b, 100b and 12 states | 7.795e-1 | 3.000e-1 |
| `rachford_rice` | `rachford_rice` | Solve sum z_i (K_i - 1) / (1 + V (K_i - 1)) = 0; guarded Newton/bisection | z >= 0, sum > 0; finite K > 0 straddling 1 on active feed; negative flash allowed | 9.921e1 | 2.273e1 |
| `phase_compositions` | `rachford_rice` | x_i = z_i / (1 + V (K_i - 1)); y_i = K_i x_i | z >= 0, sum > 0; finite K > 0 straddling 1 on active feed; negative flash allowed | 9.811e-1 | 1.084e0 |
| `wilson_k` | `wilson` | exp(ln(pc/p) + 5.373 (1 + omega)(1 - tc/t)) | Valid component; finite T, P > 0; fixtures T/Tc 0.6, 1, 2; P 1e3..5e6 Pa | 4.559e0 | 4.038e0 |
| `wilson_ln_k` | `wilson` | ln(pc/p) + 5.373 (1 + omega)(1 - tc/t) | Valid component; finite T, P > 0; fixtures T/Tc 0.6, 1, 2; P 1e3..5e6 Pa | 4.902e1 | 1.906e1 |
| `wilson_pressure` | `wilson` | pc exp(5.373 (1 + omega)(1 - tc/t)) | Valid component; finite T, P > 0; fixtures T/Tc 0.6, 1, 2; P 1e3..5e6 Pa | 4.108e0 | 3.966e0 |
| `pt_flash` | `flash` | Fixed point ln K_i = ln phi_i(L) - ln phi_i(V); Rachford-Rice each step | Valid z, T, P; no stability test; 25 two-phase and two single-phase fixture states | 1.354e3 | 2.109e3 |

Supporting public methods have no separate route O entries in the report:

| Method | Module | Purpose |
|---|---|---|
| `Family::deltas` | `eos` | Family constants d1 and d2 |
| `Reduced::log_term` | `eos` | Stable logarithmic term L |
| `Reduced::ln_z_minus_b` | `eos` | Stable ln(Z - B) |
| `Mixture::new` | `mixing` | Validate components and kij |
| `Mixture::family` | `mixing` | Return family |
| `Mixture::components` | `mixing` | Return component slice |
| `Mixture::count` | `mixing` | Return component count |
| `Mixture::kij` | `mixing` | Return interaction parameter, defaulting to zero |
| `MixParams::reduced` | `mixing` | A = a P / (R T)^2; B = b P / (R T) |

The sealed `Float` trait also exposes `from_f64`, `to_f64`, `abs`, `sqrt`, `exp`, `cbrt`,
`ln`, `ln_1p`, `cos`, `acos`, `mul_add` and `is_finite`; these scalar support operations have
no separate spec or route O report entry. Transcendental operations use `libm`.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
