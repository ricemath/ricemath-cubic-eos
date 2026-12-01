# Compute pure and mixture EOS parameters

Compute Peng-Robinson attraction `a` (Pa m⁶/mol²), covolume `b` (m³/mol) and `da/dT` with `pure_a`, `pure_b`, `pure_da_dt` and `mixture_params` using van der Waals one-fluid mixing. The same API supports van der Waals, Soave-Redlich-Kwong (Soave, 1972), PR (Peng and Robinson, 1976) and PR78 (Robinson and Peng, 1978).

## Compute parameters at a temperature

Example component inputs come from the crate's rustdoc, not a property database. Run this body in a function returning `Result<(), eos::Error>`.

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.125, pc: 3.796e6, omega: 0.201 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::MIX_WORK];
let t = 300.0; // K
let a = eos::pure_a(eos::Family::Pr, &comps[0], t)?;
let b = eos::pure_b(eos::Family::Pr, &comps[0])?;
let da = eos::pure_da_dt(eos::Family::Pr, &comps[0], t)?;
let params = eos::mixture_params(&mix, &[0.4, 0.6], t, &mut work)?;
println!("a={a} Pa m^6/mol^2, b={b} m^3/mol, da/dT={da} Pa m^6/(mol^2 K)");
println!("mixture: {params:?}"); // a: Pa m^6/mol^2, b: m^3/mol, da_dt: Pa m^6/(mol^2 K)
let expected_b = 0.4 * b + 0.6 * eos::pure_b(eos::Family::Pr, &comps[1])?;
assert!((params.b - expected_b).abs() <= 16.0 * f64::EPSILON * expected_b);
Ok::<(), eos::Error>(())
```

## Inputs with units and checked ranges

| Input | Unit | Valid range; outside it |
|---|---|---|
| `tc`, `pc` | K, Pa | Finite and positive; `InvalidInput` otherwise |
| `omega` | 1 | Finite in [−1, 3]; `InvalidInput` otherwise |
| `t` | K | Finite, positive, with positive alpha root factor; `InvalidInput` otherwise |
| Components | — | Nonempty; `InvalidInput` otherwise |
| `kij` | 1 | Empty or row-major n × n, finite entries < 1, exactly symmetric, zero diagonal; `InvalidInput` otherwise |
| `x` | 1 | n finite nonnegative entries, finite positive sum; `InvalidInput` otherwise |
| `work` | — | At least `MIX_WORK × n` entries; `InvalidInput` otherwise |

## Handle errors

Propagate errors with `?`. For `InvalidInput { name, reason }`, correct the named input or slice length. `NoValue` means a computed result is nonfinite; check scales and use representable inputs. Match a fallback arm because `Error` is non-exhaustive.

## Accuracy on the validation fixtures

From [the report](../validation-report.json): `eps` is machine epsilon for the float type; `worst` is error / (eps × |oracle|); `k` is the largest fixture bound in those units.

| Function | worst f64 / f32 | k f64 / f32 |
|---|---|---|
| `pure_a` | 2.766 / 2.367 | 16 / 16 |
| `pure_b` | 0.9738 / 0.5475 | 16 / 16 |
| `pure_da_dt` | 2.716 / 2.332 | 16 / 16 |
| `mixture_params` | 3.554 / 3.153 | 16 / 16 |

These are fixture measurements, not global guarantees; see [pure](../../spec/eos.yaml) and [mixing](../../spec/mixing.yaml) specs for tested ranges.

## Pitfalls when choosing inputs

Use kelvin and pascals. Fractions are normalized by their sum; component data and `kij` come from you. The alpha root factor `1 + m (1 − sqrt(T/Tc))` must be positive. PR78 switches above `omega = 0.491`. Model validity is not checked. `f32` has separate fixture bounds; prefer `f64` when small differences matter.

## Related calculations

[Compressibility and fugacity](compute-compressibility-factors-and-fugacity.md) use reduced `A`, `B` from `MixParams::reduced(t, p)`. [Residual properties](compute-residual-properties.md) use `da/dT`; [pressure and volume](compute-pressure-and-translated-volume.md) use `a`, `b`.
