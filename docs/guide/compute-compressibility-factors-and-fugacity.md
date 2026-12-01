# Compute compressibility factors and fugacity

Compute the dimensionless compressibility factor `Z` and fugacity coefficients `phi` with Peng-Robinson or SRK using `z_roots`, `z_phase` and `ln_phi`. The cubic solver uses Cardano/trigonometric forms; `ln_phi` returns natural logarithms, not fugacity in Pa.

## Compute a vapor root and component coefficients

These are rustdoc example component inputs. Run the body in a function returning `Result<(), eos::Error>`.

```rust
use ricemath_cubic_eos as eos;
let comps = [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let (t, p) = (300.0, 5e6); // K, Pa
let params = eos::mixture_params(&mix, &[1.0], t, &mut work)?;
let r = params.reduced(t, p);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let roots = eos::z_roots(eos::Family::Pr, r.a, r.b)?;
let mut ln_phi = [0.0];
eos::ln_phi(&mix, &[1.0], t, p, z, &mut work, &mut ln_phi)?;
println!("Z={z}, roots={}, ln(phi)={}, phi={}", roots.count, ln_phi[0], ln_phi[0].exp());
assert!(z > r.b && ln_phi[0].is_finite());
Ok::<(), eos::Error>(())
```

## Inputs with units and checked ranges

| Input | Unit | Valid range; outside it |
|---|---|---|
| `mix`, `x`, `work` | —, 1, — | [Parameter guide rules](compute-pure-and-mixture-eos-parameters.md#inputs-with-units-and-checked-ranges); `InvalidInput` otherwise |
| `t`, `p` for fugacity | K, Pa | Finite and positive; alpha root factor positive; `InvalidInput` otherwise |
| `A`, `B` for roots | 1 | Finite A ≥ 0, B > 0; `InvalidInput` otherwise |
| `z` for fugacity | 1 | Finite and > B; `InvalidInput` otherwise |
| `out` | 1 | At least n entries; `InvalidInput` otherwise |

`MixParams::reduced` computes A = aP/(RT)² and B = bP/(RT); it does not validate T or P. `Phase::Liquid` chooses the smallest admissible root, `Vapor` the largest, `Stable` the least residual Gibbs energy (first root on a tie).

## Handle errors

Use `?` to propagate errors. Correct the named argument for `InvalidInput`; resize work/output slices when needed. `NoValue` means no admissible root or a nonfinite result. Check the state and numeric scale before retrying. Keep a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy on the validation fixtures

[Report](../validation-report.json): `eps` is machine epsilon for the float type; `worst` is error / (eps × |oracle|); `k` is the largest fixture bound.

| Function | worst f64 / f32 | k f64 / f32 |
|---|---|---|
| `z_roots` | 2.395 / 5.197 | 16 / 32 |
| `z_phase` | 2.059 / 2.332 | 16 / 16 |
| `ln_phi` | 106.4 / 105.3 | 512 / 512 |

These measurements are not global guarantees. [Root fixtures](../../spec/roots.yaml) exclude near-double roots and Gibbs ties; [fugacity fixtures](../../spec/fugacity.yaml) include low pressure.

## Pitfalls when selecting a phase

Pass reduced A and B to the root solver, not dimensional a and b. Keep T, P and composition consistent for every call. Use `phi = exp(ln_phi)` and component fugacity `f_i = x_i phi_i P` with normalized fractions. Selecting a root is not a mixture stability test. Near-double roots and Gibbs ties are ill-conditioned. Small liquid roots and near-ideal logarithms need care in `f32`; retain the crate's computed roots and logarithms.

## Related calculations

[EOS parameters](compute-pure-and-mixture-eos-parameters.md) provide A and B; [residual Gibbs energy](compute-residual-properties.md) checks `sum x_i ln_phi_i = g_res/(RT)` on a root. [Pressure and translated volume](compute-pressure-and-translated-volume.md) use `v = ZRT/P` and `ln_phi_shift`.
