# Estimate Wilson K values and solve Rachford-Rice

Estimate vapor–liquid equilibrium K values (K = y/x, dimensionless) with the Wilson correlation (`wilson_k`, `wilson_ln_k`, `wilson_pressure`). Then solve the Rachford-Rice flash equation for the vapor fraction V (mole fraction, dimensionless) with `rachford_rice` and split the feed with `phase_compositions`. Run each body in a function returning `Result<(), eos::Error>`.

## Estimate a Wilson K value from temperature and pressure

Inputs are the critical temperature `tc` (K), critical pressure `pc` (Pa), acentric factor `omega` (1), temperature `t` (K) and pressure `p` (Pa). The component values are rustdoc example inputs, not a property database.

```rust
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let k = eos::wilson_k(&comp, 150.0, 1e5)?; // K, Pa
let ln_k = eos::wilson_ln_k(&comp, 150.0, 1e5)?;
assert!(k > 1.0);
assert!((ln_k - k.ln()).abs() < 1e-9);
// pressure (Pa) where the Wilson K value is one
let p_sat = eos::wilson_pressure(&comp, 150.0)?;
assert!(p_sat > 1e5);
Ok::<(), eos::Error>(())
```

`wilson_ln_k` gives ln K without exponentiating. `wilson_pressure` returns the Wilson estimate of vapor pressure: the pressure at which K is one.

## Solve Rachford-Rice for the vapor fraction

Give the feed mole fractions `z` and the K values. The feed must contain at least one component with K > 1 and one with K < 1 among components with z > 0.

```rust
use ricemath_cubic_eos as eos;
let z = [0.5_f64, 0.5];
let k = [2.0, 0.5];
let v = eos::rachford_rice(&z, &k)?;
assert!((v - 0.5).abs() < 1e-12);
Ok::<(), eos::Error>(())
```

The root is the unconstrained (negative flash) root. It can be below 0 or above 1. A value outside [0, 1] means the feed is single phase for these K values.

## Compute liquid and vapor compositions

```rust
use ricemath_cubic_eos as eos;
let z = [0.5_f64, 0.5];
let k = [2.0, 0.5];
let v = eos::rachford_rice(&z, &k)?;
let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
eos::phase_compositions(&z, &k, v, &mut x, &mut y)?;
assert!((x[0] + x[1] - 1.0).abs() < 1e-12);
assert!((y[0] - k[0] * x[0]).abs() < 1e-12);
Ok::<(), eos::Error>(())
```

The output slices `x` (liquid) and `y` (vapor) need at least as many entries as the feed.

## Inputs with units and checked ranges

| Input | Unit | Valid range; outside it |
|---|---|---|
| `comp` | K, Pa, 1 | tc > 0, pc > 0, omega in [−1, 3]; `InvalidInput` otherwise |
| `t`, `p` | K, Pa | Finite and positive; `InvalidInput` otherwise |
| `z` | 1 | Not empty, finite, nonnegative, positive sum; normalized by the function |
| `k` | 1 | One finite positive entry per component; `InvalidInput` otherwise |
| `v` | 1 | Finite, with 1 + V (Kᵢ − 1) > 0 for each component with z > 0 |

## Handle errors

Propagate errors with `?`. `InvalidInput` names the argument (`k` when all K values lie on one side of one). `NoValue` means the Wilson result was not finite. `NoConvergence` means the Rachford-Rice solver reached its iteration limit. Keep a fallback arm when matching `Error`, which is non-exhaustive.

## Accuracy on the validation fixtures

[Report](../validation-report.json): `worst` is error / (eps × |oracle|); `k` is the largest fixture bound.

| Function | worst f64 / f32 | k f64 / f32 |
|---|---|---|
| `wilson_k` | 4.559 / 4.038 | 32 / 32 |
| `wilson_ln_k` | 49.02 / 19.06 | 256 / 256 |
| `wilson_pressure` | 4.108 / 3.966 | 32 / 32 |
| `rachford_rice` | 99.21 / 22.73 | 512 / 128 |
| `phase_compositions` | 0.9811 / 1.084 | 16 / 16 |

These are fixture measurements, not global guarantees. See the [Wilson spec](../../spec/wilson.yaml) and the [Rachford-Rice spec](../../spec/rachford_rice.yaml).

## Pitfalls

The Wilson correlation is an estimate. It starts a flash; it does not replace an EOS calculation. Use `x`, `y` only with a V from the same K values. Do not treat a V outside [0, 1] as a phase fraction.

## Related calculations

[Compute a PT flash](compute-pt-flash.md) updates K values with the EOS. [Fugacity](compute-compressibility-factors-and-fugacity.md) supplies the quantities behind that update.
