# X59: stability-screened PT flash and acceleration

Rust status: implemented in `flash_stable`, with the existing `pt_flash` unchanged.

```rust
pub fn pt_flash_stable<T: Float>(
    mix: &Mixture<'_, T>, z: &[T], t: T, p: T,
    work: &mut [T], x: &mut [T], y: &mut [T],
) -> Result<Flash<T>, Error>
```

Temperature is in K, pressure in Pa. Feed amounts are normalized. Scratch length is
`n*n + 12*n`; outputs need `n` entries each. Only required prefixes are touched.
Nonnegative `stability_test` distance returns `FlashPhase::Single`, NaN vapor fraction,
normalized feed in both outputs, and the stable feed root. The two Wilson trials
are a screen, not a global stability proof; all existing stability errors propagate.
Negative distance starts a phase split, using safeguarded dominant-eigenvalue
acceleration and a finite-difference Newton stage with partial pivoting.
Numerical controls and their derivations are in the module documentation.

Phase envelopes remain left out: they require continuation along a curve and are
outside this fixed-temperature, fixed-pressure task. No options API is needed.
Other language bindings and ports remain for their subsequent tasks; no C header,
wasm, Python, Go, Java, MATLAB, Excel, Ada, or Perl API is changed here.
The independent generator is `tools/oracle/gen_flash_stable.py`; Rust tests cover
both precisions and independent reference values, equilibrium, balance and errors.

C (double and float), Java (both precisions), and generated MATLAB/Octave wrappers now expose `pt_flash_stable`. PH/PS and envelope bindings and the other languages remain for continuation.
