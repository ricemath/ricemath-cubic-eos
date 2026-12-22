# X60: Redlich-Kwong (1949), Twu, Mathias-Copeman alpha functions

Status: **implemented in Rust** in `src/alpha.rs`, with `spec/alpha.yaml` and
`tests/alpha.rs`. Existing `Family` variants and functions retain their behavior.

Use `Family::Srk` with `AlphaForm::Rk1949` for Redlich-Kwong 1949. The family supplies
the critical constants and cubic shape; the new functions supply the chosen alpha.
`AlphaForm::Twu { l, m, n }` and `AlphaForm::MathiasCopeman { c1, c2, c3 }` accept
finite caller parameters. There are no fitted constants or parameter tables.
Derivations are in the module documentation; citations have `read: none` and
`locator: missing`. No paper or external code was read.

## Public signatures

```rust
pub fn alpha_derivs<T: Float>(form: AlphaForm<T>, tc: T, t: T) -> Result<AlphaDerivs<T>, Error>
pub fn pure_a_derivs<T: Float>(family: Family, form: AlphaForm<T>, comp: &Component<T>, t: T) -> Result<AlphaDerivs<T>, Error>
pub fn pressure_alpha<T: Float>(family: Family, form: AlphaForm<T>, comp: &Component<T>, t: T, v: T) -> Result<T, Error>
pub fn z_alpha<T: Float>(family: Family, form: AlphaForm<T>, comp: &Component<T>, t: T, p: T, phase: Phase) -> Result<T, Error>
pub fn ln_phi_alpha<T: Float>(family: Family, form: AlphaForm<T>, comp: &Component<T>, t: T, p: T, phase: Phase) -> Result<(T, T), Error>
pub fn mixture_pressure_alpha<T: Float>(mix: &Mixture<'_, T>, forms: &[AlphaForm<T>], x: &[T], t: T, v: T, work: &mut [T]) -> Result<T, Error>
pub fn mixture_z_alpha<T: Float>(mix: &Mixture<'_, T>, forms: &[AlphaForm<T>], x: &[T], cond: &Conditions<T>, work: &mut [T]) -> Result<T, Error>
pub fn mixture_ln_phi_alpha<T: Float>(mix: &Mixture<'_, T>, forms: &[AlphaForm<T>], x: &[T], cond: &Conditions<T>, work: &mut [T], out: &mut [T]) -> Result<T, Error>
```

`AlphaDerivs<T>` contains `value`, `d1`, and `d2`, with derivatives taken with
respect to temperature in K. Alpha is dimensionless; attraction is in Pa m⁶/mol².
`Conditions<T>` contains `t` in K, `p` in Pa, and `phase: Phase`.
Mixtures normalize caller amounts, use the existing symmetric kij, and require
`ALPHA_WORK * n` scratch entries (`ALPHA_WORK = 2`). Fugacity output needs n entries.
Pressure uses molar volume in m³/mol and returns Pa; Z and ln phi are dimensionless.

## Validation

`tools/oracle/gen_alpha.py` generates `tests/data/alpha.tsv` using independent
mpmath definitions, numerical temperature derivatives and polynomial roots.
`tests/alpha.rs` replays every operation in f64 and f32, checks alpha(Tc) = 1,
checks the Mathias-Copeman reduction to Soave when c2 = c3 = 0, and rejects invalid
arguments. The reference data and generator are unchanged by the documentation fix.

## Deferred scope and limitations

- C, WebAssembly, Python, Go, Java, Ada, Perl, MATLAB/Octave and Excel bindings or
  ports remain for their language tasks. This task adds only the Rust API.
- No new `Family` variant is needed: the explicit alpha functions preserve the
  original family API and results.
- Residual-property, flash and phase-envelope solvers continue to use their
  existing alpha choices. This extension provides pressure, Z and fugacity calls.
- Mathias-Copeman uses c2 and c3 only below Tc; at and above Tc it uses c1 alone.
  Its second derivative can be discontinuous at Tc. Parameter validity beyond
  finite values and a positive root factor is the caller's responsibility.

## Native ports update

Go now provides all alpha and mixing functions listed for this item, with
float32 and float64 reference replay and checked user examples. Ada, WebAssembly
and the Excel add-in remain pending in the native-ports task.
