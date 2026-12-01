# ricemath-cubic-eos

Cubic equations of state in Rust for `f32` and `f64`: van der Waals, Soave-Redlich-Kwong (SRK),
Peng-Robinson (PR) and Peng-Robinson 1978 (PR78), the van der Waals one-fluid mixing rules with binary
interaction parameters, the roots of the cubic in `Z` with the choice of the liquid, vapor or stable root,
fugacity coefficients, residual enthalpy, entropy and Gibbs energy, the pressure from the volume and the
volume translation (Peneloux form), Wilson K values, the Rachford-Rice equation and a PT flash by successive
substitution. `no_std`, no allocation (caller work slices), no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`). The crate holds no component data: critical constants,
acentric factors and `kij` are caller inputs.

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the four families with the pure-component
parameters, the mixing rules, the oracle fixtures of every planned function and the gate. The SkyBuild
factory writes the other modules row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`. The stability test and the PH flash are not in release 0.1.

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

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
