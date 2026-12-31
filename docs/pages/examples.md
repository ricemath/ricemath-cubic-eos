# Worked examples

These examples use caller supplied substance properties to answer common calculation questions.

## Estimate attraction for one substance

For methane at 250 K, calculate the Peng-Robinson attraction parameter in Pa m⁶/mol².

```rust
use ricemath_cubic_eos as eos;
let methane = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.01142 };
let a = eos::pure_a(eos::Family::Pr, &methane, 250.0).unwrap();
println!("{a:.6}");
```

```python
import pyrmathcubiceos as eos
methane = eos.Component(190.564, 4.5992e6, 0.01142)
a = eos.pure_a(eos.Family.PR, methane, 250.0)
print(f"{a:.6f}")
```

```text
0.221928
```

This value describes the attraction term used to model the pure substance.

## Compare component fugacity in a mixture

At 250 K and 3 MPa, calculate dimensionless log fugacity coefficients for a methane and butane mixture.

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.01142 },
    eos::Component { tc: 425.125, pc: 3.796e6, omega: 0.201 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[]).unwrap();
let mut work = [0.0; 2 * eos::MIX_WORK];
let mut out = [0.0; 2];
eos::ln_phi(&mix, &[0.4, 0.6], 250.0, 3e6, 0.9, &mut work, &mut out).unwrap();
println!("{:.6} {:.5}", out[0], out[1]);
```

```python
import pyrmathcubiceos as eos
methane = eos.Component(190.564, 4.5992e6, 0.01142)
butane = eos.Component(425.125, 3.796e6, 0.201)
mix = eos.Mixture(eos.Family.PR, (methane, butane))
out = [0.0, 0.0]
eos.ln_phi(mix, [0.4, 0.6], 250.0, 3e6, 0.9, [0.0] * 24, out)
print(f"{out[0]:.6f} {out[1]:.5f}")
```

```text
-0.427783 -1.70717
```

The negative values show that each component has lower fugacity than an ideal gas at this state.

## Find the gas share from known K values

For an equal two component feed with K values 2 and 0.5, find the vapor share and phase compositions.

```rust
use ricemath_cubic_eos as eos;
let feed = [0.5_f64, 0.5];
let k = [2.0, 0.5];
let v = eos::rachford_rice(&feed, &k).unwrap();
let (mut liquid, mut gas) = ([0.0; 2], [0.0; 2]);
eos::phase_compositions(&feed, &k, v, &mut liquid, &mut gas).unwrap();
println!("v={v:.1}, x={:.6} {:.6}, y={:.6} {:.6}", liquid[0], liquid[1], gas[0], gas[1]);
```

```python
import pyrmathcubiceos as eos
feed = [0.5, 0.5]
k = [2.0, 0.5]
v = eos.rachford_rice(feed, k)
liquid, gas = [0.0, 0.0], [0.0, 0.0]
eos.phase_compositions(feed, k, v, liquid, gas)
print(f"v={v:.1f}, x={liquid[0]:.6f} {liquid[1]:.6f}, y={gas[0]:.6f} {gas[1]:.6f}")
```

```text
v=0.5, x=0.333333 0.666667, y=0.666667 0.333333
```

Half the feed amount is gas, with the more volatile component concentrated in that phase.
