# X58: PH flash and PS flash

Implemented in Rust on 2026-12-22, in `flash_energy`. Import the module explicitly.
The crate-root exports of existing functions retain their behavior.

```rust,ignore
pub struct IdealGasCp<'a, T> {
    pub coefficients: &'a [T],
    pub t_ref: T, pub p_ref: T, pub h_ref: T, pub s_ref: T,
}
pub struct EnergyFlashInput<T> {
    pub p: T, pub target: T, pub t_min: T, pub t_max: T,
}
pub struct EnergyFlash<T> { pub t: T, pub flash: Flash<T> }
pub fn ph_flash<T: Float>(mix: &Mixture<'_, T>, z: &[T], ideal: &[IdealGasCp<'_, T>],
    input: EnergyFlashInput<T>, work: &mut [T], x: &mut [T], y: &mut [T])
    -> Result<EnergyFlash<T>, Error>
pub fn ps_flash<T: Float>(mix: &Mixture<'_, T>, z: &[T], ideal: &[IdealGasCp<'_, T>],
    input: EnergyFlashInput<T>, work: &mut [T], x: &mut [T], y: &mut [T])
    -> Result<EnergyFlash<T>, Error>
```

`Cp_i(T) = sum coefficients[k] T^k`. Coefficient k has units J/(mol K^(k+1)).
References are temperature in K, pressure in Pa, enthalpy in J/mol and entropy in
J/(mol K). The target uses those molar energy or entropy units; output temperature
is in K. Work has `FLASH_WORK * n` entries, and each composition output needs n.
Empty polynomials, nonfinite coefficients or references, nonpositive reference
conditions, nonfinite targets, nonpositive pressure, invalid temperature ranges,
invalid feeds and short slices return named input errors. Physical heat-capacity
validity is the caller's responsibility.

The method integrates the caller polynomials, adds existing residual properties,
then bisects in the closed temperature interval. For one active component below
critical pressure, a target inside the dome uses saturation temperature and the
lever rule, including saturated endpoints. Compositions normalize caller amounts;
trailing output entries are untouched. The embedded Flash iteration count is the
last PT solve's count, or zero for the pure saturation path.

A target without an endpoint sign bracket returns `NoValue`, except for pure
coexistence. EOS and inner flash errors pass through. A discontinuity that cannot
meet the caloric residual tolerance returns `NoConvergence`. Multiple caloric roots
are not searched globally: the method returns one bracketed root. This preserves
the convergence and phase-selection limitations of the existing mixture PT flash.

Independent generated references use mpmath equilibrium and quadrature (O), with
scipy equilibrium and quadrature (X). Rust tests cover both precisions, pure dome
endpoints, mixtures, mass balance, round trips and invalid inputs. Derivations are
in the module doc; citations have `read: none`, `locator: missing`. No new physical
or fitted constants are needed.

Go now provides native `PhFlash` and `PsFlash` for float32 and float64, with
reference replay at the Rust tolerances, named errors and runnable user examples.

Left out: other language interfaces (C, wasm, Ada, Perl, Python, Java, MATLAB
and Excel). Those are separate tasks. No component heat-capacity database, volume
translation, global caloric-root enumeration or added mixture stability analysis
is included: caller data and the present PT model define this work's scope.
