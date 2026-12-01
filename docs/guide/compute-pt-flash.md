# Compute a PT flash

Compute a pressure–temperature (PT) flash, also called an isothermal flash or vapor–liquid equilibrium at given T and P, with `pt_flash`. It uses successive substitution with a cubic EOS (van der Waals, SRK, PR or PR78) and returns the phase, vapor fraction V (1), liquid and vapor compressibility factors Z (1) and the liquid and vapor compositions. Run the body in a function returning `Result<(), eos::Error>`.

## Flash a two-component feed at given temperature and pressure

The component values are example inputs, not a property database.

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let z = [0.5, 0.5];
let mut work = [0.0; eos::FLASH_WORK * 2];
let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
let f = eos::pt_flash(&mix, &z, 300.0, 2e6, &mut work, &mut x, &mut y)?; // K, Pa
assert!(f.iterations >= 1 && f.iterations <= 500);
match f.phase {
    eos::FlashPhase::TwoPhase => assert!(f.v > 0.0 && f.v < 1.0),
    eos::FlashPhase::Single => assert!(f.v.is_nan()),
    _ => {}
}
Ok::<(), eos::Error>(())
```

## Read the result

| Field | Meaning |
|---|---|
| `phase` | `Liquid` (V = 0), `Vapor` (V = 1), `TwoPhase` (0 < V < 1) or `Single` (trivial solution) |
| `v` | Vapor fraction; NaN for `Single` |
| `z_liquid`, `z_vapor` | Compressibility factors (1); for one phase, the stable feed root |
| `iterations` | Successive substitution steps, 1 to 500 |

The feed balance is z = (1 − V) x + V y. The slices `x` and `y` (liquid and vapor mole fractions) receive the compositions.

## Inputs with units and checked ranges

| Input | Unit | Valid range; outside it |
|---|---|---|
| `mix` | — | [Mixture rules](compute-pure-and-mixture-eos-parameters.md#inputs-with-units-and-checked-ranges) |
| `z` | 1 | One finite nonnegative entry per component, positive sum |
| `t`, `p` | K, Pa | Finite and positive; `InvalidInput` otherwise |
| `work` | — | At least `FLASH_WORK × n` entries |
| `x`, `y` | 1 | At least n entries each |

## Handle errors

Propagate errors with `?`. `InvalidInput` names the bad argument, including `work`, `x` or `y` when too short. Errors from the feed mixture parameters pass on, for example for T far above a critical temperature. `NoConvergence` means the iteration limit was reached, which can happen near critical points. Keep a fallback arm when matching `Error`, which is non-exhaustive.

## Accuracy on the validation fixtures

[Report](../validation-report.json): `worst` is error / (eps × |oracle|); `k` is the largest fixture bound.

| Function | worst f64 / f32 | k f64 / f32 |
|---|---|---|
| `pt_flash` | 1354 / 2109 | 8192 / 8192 |

These are fixture measurements, not global guarantees. See the [flash spec](../../spec/flash.yaml).

## Pitfalls

`pt_flash` runs no stability test. Single-phase labels come from K signs or the vapor fraction. PH flash is outside this release. The crate supplies no component data; take `tc`, `pc` and `omega` from a source you trust.

## Related calculations

[Wilson K values and Rachford-Rice](estimate-k-values-and-solve-rachford-rice.md) show the starting estimate and material balance. [Fugacity](compute-compressibility-factors-and-fugacity.md) shows the quantities used to update K.
