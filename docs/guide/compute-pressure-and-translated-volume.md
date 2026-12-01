# Compute pressure and translated molar volume

Compute cubic EOS pressure in Pa from molar volume in m³/mol with `pressure`, then apply the Peneloux volume translation with `translated_volume` and `ln_phi_shift`. The constant-shift method is attributed to Peneloux, Rauzy and Freze (1982) in the crate's [spec](../../spec/volume.yaml).

## Compute pressure and apply caller-supplied shifts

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
let v = z * eos::GAS_CONSTANT * t / p; // untranslated m^3/mol
let recovered = eos::pressure(&mix, &[1.0], t, v, &mut work)?;
let shifts = [0.0]; // caller-supplied m^3/mol; zero demonstrates the identity
let translated = eos::translated_volume(&[1.0], &shifts, v)?;
let correction = eos::ln_phi_shift(shifts[0], t, p)?;
println!("P={recovered} Pa, v={v} m^3/mol, translated={translated} m^3/mol, delta ln(phi)={correction}");
assert!((recovered - p).abs() <= 1_048_576.0 * f64::EPSILON * p);
assert_eq!(translated.to_bits(), v.to_bits());
Ok::<(), eos::Error>(())
```

## Inputs with units and checked ranges

| Input | Unit | Valid range; outside it |
|---|---|---|
| `mix`, `x`, `work` for pressure | —, 1, — | [Parameter guide rules](compute-pure-and-mixture-eos-parameters.md#inputs-with-units-and-checked-ranges); `InvalidInput` otherwise |
| `t`, `p` for shift | K, Pa | Finite and positive; `InvalidInput` otherwise |
| `t` for pressure | K | Finite, positive, positive alpha root factors; `InvalidInput` otherwise |
| `v` for pressure | m³/mol | Finite and > b; `InvalidInput` otherwise |
| `x`, `c` for translation | 1, m³/mol | Nonempty finite nonnegative x with finite positive sum; equally long finite c; `InvalidInput` otherwise |
| `v` for translation | m³/mol | Any finite value; `InvalidInput` otherwise |
| `c` for `ln_phi_shift` | m³/mol | Any finite value; `InvalidInput` otherwise |

## Handle errors

Use `?` to propagate errors; fix the named input for `InvalidInput`. `NoValue` means a nonfinite result. Check scales before retrying, and keep a fallback arm when matching the non-exhaustive `Error` enum. Check that the translated volume is physically usable: the API does not reject a negative result.

## Accuracy on the validation fixtures

[Report](../validation-report.json): `eps` is machine epsilon for the float type; `worst` is error / (eps × |oracle|); `k` is the largest fixture bound.

| Function | worst f64 / f32 | k f64 / f32 |
|---|---|---|
| `pressure` | 152700 / 61890 | 1.049e6 / 2.621e5 |
| `translated_volume` | 0 / 0.2870 | 16 / 16 |
| `ln_phi_shift` | 0.7795 / 0.3000 | 16 / 16 |

Bounds are rounded as in the report. These are fixture measurements, not global guarantees; the [spec](../../spec/volume.yaml) includes volumes close to b.

## Pitfalls when translating volume

Use untranslated molar volume in `pressure`, not total volume or already shifted volume. The sign is `v_translated = v − sum (x_i / sum(x)) c_i`; positive shifts reduce volume. No shift table is supplied. Add `−c_i P/(RT)` to each component's `ln_phi`; constant shifts do not change phase equilibrium. Pressure subtracts large terms near liquid states; cancellation can lose precision, especially in `f32`.

## Related calculations

[EOS parameters](compute-pure-and-mixture-eos-parameters.md) supply b; [compressibility and fugacity](compute-compressibility-factors-and-fugacity.md) supply `Z`, `v = ZRT/P` and unshifted `ln_phi`. [Residual properties](compute-residual-properties.md) compute departures at the same state.
