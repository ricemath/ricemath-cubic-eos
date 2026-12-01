# Compute residual enthalpy, entropy and Gibbs energy

Compute residual (departure) enthalpy and Gibbs energy in J/mol and entropy in J/(mol K) with the cubic EOS functions `residual_enthalpy`, `residual_entropy` and `residual_gibbs`. They measure departure from an ideal gas at the same temperature and pressure.

## Compute departures on a Peng-Robinson vapor root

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
let h = eos::residual_enthalpy(&mix, &[1.0], t, p, z, &mut work)?;
let s = eos::residual_entropy(&mix, &[1.0], t, p, z, &mut work)?;
let g = eos::residual_gibbs(&mix, &[1.0], t, p, z, &mut work)?;
println!("h_res={h} J/mol, s_res={s} J/(mol K), g_res={g} J/mol");
assert!((g - (h - t * s)).abs() <= 65536.0 * f64::EPSILON * g.abs());
Ok::<(), eos::Error>(())
```

## Inputs with units and checked ranges

| Input | Unit | Valid range; outside it |
|---|---|---|
| `mix`, `x`, `work` | —, 1, — | [Parameter guide rules](compute-pure-and-mixture-eos-parameters.md#inputs-with-units-and-checked-ranges); `InvalidInput` otherwise |
| `t`, `p` | K, Pa | Finite and positive; positive component alpha root factors; `InvalidInput` otherwise |
| `z` | 1 | Finite and > B = bP/(RT); `InvalidInput` otherwise |

All three functions take the same state and need at least `MIX_WORK × n` work entries.

## Handle errors

Propagate errors with `?`. For `InvalidInput`, correct the named argument, including `work` or `z`. For `NoValue`, check scales: a computed value was nonfinite. Prefer `f64` for sensitive differences. Keep a fallback arm when matching `Error`, which is non-exhaustive.

## Accuracy on the validation fixtures

[Report](../validation-report.json): `eps` is machine epsilon for the float type; `worst` is error / (eps × |oracle|); `k` is the largest fixture bound.

| Function | worst f64 / f32 | k f64 / f32 |
|---|---|---|
| `residual_enthalpy` | 1.766 / 2.387 | 16 / 16 |
| `residual_entropy` | 1.607 / 2.352 | 16 / 16 |
| `residual_gibbs` | 8756 / 2356 | 6.554e4 / 1.638e4 |

The report rounds bounds to its displayed precision. These are fixture measurements, not global guarantees. The [residual spec](../../spec/residual.yaml) uses the same states as fugacity; [PLAN](../../PLAN.md#hard-cases-rows-in-the-fixtures-testsfixturesrs-checks-that-they-exist) records liquid Gibbs cancellation.

## Pitfalls when interpreting departures

Add your own ideal-gas contribution to obtain total enthalpy or entropy. No heat-capacity data are supplied. Use molar units and kelvin. Supply a root from the same composition, T and P, not molar volume as `z`. All departures tend to zero at low pressure; relative errors near zero and liquid Gibbs cancellation matter in `f32`. The identity `g_res = h_res − T s_res` provides a consistency check, not an independent reference value.

## Related calculations

[EOS parameters](compute-pure-and-mixture-eos-parameters.md) provide the temperature derivative; [compressibility and fugacity](compute-compressibility-factors-and-fugacity.md) provide phase roots and a Gibbs consistency check. [Pressure and translated volume](compute-pressure-and-translated-volume.md) convert the root to molar volume.
