# ricemath-cubic-eos

This Rust crate calculates properties of gases and liquids with cubic equations of state.
It is for engineers and scientists who need pressure (Pa), molar volume (m³/mol) and
vapor–liquid equilibrium. It has the van der Waals, Soave-Redlich-Kwong (SRK),
Peng-Robinson (PR) and Peng-Robinson 1978 (PR78) methods.

- `no_std`: disable the default `std` feature.
- No allocation: the caller supplies all work and output slices.
- No unsafe code.
- `f32` and `f64` through the sealed `Float` trait.
- Same bits on every platform: all transcendental math uses `libm`, the only dependency.
- No component data: the caller supplies all component constants.

## Install

```sh
cargo add ricemath-cubic-eos
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-cubic-eos = "0.1"
```

For `no_std`, use `default-features = false` in the dependency.

## Example

This example calculates the Peng-Robinson vapor compressibility factor `Z` (dimensionless).
The component constants are example inputs from the rustdoc of the crate. They are not a property database.
Run the body in a function that returns `Result<(), eos::Error>`:

```rust
use ricemath_cubic_eos as eos;
let comp = eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42, };
let comps = [comp];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6); // temperature K, pressure Pa
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
assert!(z > r.b); // molar volume is Z R T / P in m³/mol
Ok::<(), eos::Error>(())
```

## What you can calculate

- [Compute pure and mixture EOS parameters](docs/guide/compute-pure-and-mixture-eos-parameters.md)
  with van der Waals one-fluid mixing and caller-supplied binary interactions.
- [Compute compressibility factors and fugacity](docs/guide/compute-compressibility-factors-and-fugacity.md)
  for liquid, vapor or the root with least residual Gibbs energy.
- [Compute residual enthalpy, entropy and Gibbs energy](docs/guide/compute-residual-properties.md).
- [Compute pressure and translated molar volume](docs/guide/compute-pressure-and-translated-volume.md)
  with the Peneloux volume shift.
- [Estimate Wilson K values and solve Rachford-Rice](docs/guide/estimate-k-values-and-solve-rachford-rice.md).
- [Compute a PT flash](docs/guide/compute-pt-flash.md) by successive substitution.

The [guide index](docs/guide/index.md) maps questions and synonyms to these pages.
The function index below covers the current API.

The [guide index](docs/guide/index.md) maps questions and synonyms to these pages.
The function index below covers the current API.

## Find a function

All 23 free functions re-exported by [src/lib.rs](src/lib.rs) are listed here.
`1` means dimensionless; `T` is temperature, `P` pressure, `v` molar volume,
`x` composition, and `K` the vapor/liquid mole-fraction ratio.
Component inputs are `tc` (K), `pc` (Pa) and acentric factor `omega` (1).
`mix` holds the family, components and `kij` (1); work and output slices are caller-owned.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `omega_a` | Attraction constant Ωa (1) | Family | Critical cubic triple-root constant; returns a scalar. |
| `omega_b` | Covolume constant Ωb (1) | Family | Critical cubic triple-root constant; returns a scalar. |
| `m_factor` | Alpha factor m (1) | Family, omega (1) | PR78 switches polynomial above omega = 0.491. |
| `alpha` | Attraction multiplier (1) | Family, omega (1), T/Tc (1) | Soave or Peng-Robinson alpha; van der Waals gives one. |
| `pure_a` | Attraction a (Pa m⁶/mol²) | Family, component, T (K) | Includes alpha(T). |
| `pure_da_dt` | da/dT (Pa m⁶/(mol² K)) | Family, component, T (K) | Analytic temperature derivative. |
| `pure_b` | Covolume b (m³/mol) | Family, component | Independent of temperature. |
| `mixture_params` | a (Pa m⁶/mol²), b (m³/mol), da/dT (Pa m⁶/(mol² K)) | mix, x (1), T (K), work | One-fluid geometric-mean mixing; work ≥ MIX_WORK × n. |
| `z_roots` | Root count and Z roots (1) | Family, reduced A and B (1) | Keeps real roots Z > B, ascending; Cardano/trigonometric method. |
| `z_phase` | Selected Z (1) | Family, reduced A and B (1), phase | Liquid: smallest; vapor: largest; stable: least residual Gibbs energy. |
| `ln_phi` | Writes ln φᵢ (1) | mix, x (1), T (K), P (Pa), Z (1), work, out | Natural log of component fugacity coefficients; requires Z > B. |
| `residual_enthalpy` | Departure enthalpy (J/mol) | mix, x (1), T (K), P (Pa), Z (1), work | Relative to ideal gas at the same T and P. |
| `residual_entropy` | Departure entropy (J/(mol K)) | mix, x (1), T (K), P (Pa), Z (1), work | Relative to ideal gas at the same T and P. |
| `residual_gibbs` | Departure Gibbs energy (J/mol) | mix, x (1), T (K), P (Pa), Z (1), work | On a root, g_res/(RT) = sum xᵢ ln φᵢ. |
| `pressure` | P (Pa) | mix, x (1), T (K), v (m³/mol), work | Untranslated EOS; requires v > b. |
| `translated_volume` | Shifted v (m³/mol) | x (1), shifts cᵢ (m³/mol), v (m³/mol) | Peneloux form v − sum xᵢ cᵢ; shifts are caller inputs. |
| `ln_phi_shift` | Additive correction to ln φᵢ (1) | cᵢ (m³/mol), T (K), P (Pa) | −cᵢ P/(RT). |
| `rachford_rice` | Vapor fraction V (1) | Feed z (1), Kᵢ (1) | Guarded Newton/bisection; unconstrained V may lie outside [0, 1]. |
| `phase_compositions` | Writes liquid x and vapor y (1) | Feed z (1), Kᵢ (1), V (1), out x/y | Rachford-Rice material balance; output slices need n entries. |
| `wilson_k` | K estimate (1) | Component, T (K), P (Pa) | Wilson correlation; starts the flash. |
| `wilson_ln_k` | Natural log of K estimate (1) | Component, T (K), P (Pa) | Logarithmic Wilson form. |
| `wilson_pressure` | Estimated vapor pressure (Pa) | Component, T (K) | Pressure where the Wilson K estimate is one. |
| `pt_flash` | Phase, V (1), liquid/vapor Z (1), iteration count; writes x/y (1) | mix, feed z (1), T (K), P (Pa), work, out x/y | Successive substitution; work ≥ FLASH_WORK × n. |

The root also exports supporting types, `Float`, `GAS_CONSTANT` (J/(mol K)), `MIX_WORK`,
`FLASH_WORK` and `VERSION`. Public methods on those types are:

| Method | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `Family::deltas` | d1, d2 (1) | Family | Shape constants. |
| `Reduced::log_term` | L (1) | Reduced A/B (1), family, Z (1) | Stable logarithmic attraction term. |
| `Reduced::ln_z_minus_b` | ln(Z − B) (1) | Reduced B (1), Z (1) | Stable logarithm near the ideal gas. |
| `Mixture::new` | Validated mixture | Family, components, kij (1) | Borrows caller slices. |
| `Mixture::family` | Family | Mixture | EOS family. |
| `Mixture::components` | Components: tc (K), pc (Pa), omega (1) | Mixture | Borrowed component slice. |
| `Mixture::count` | Component count | Mixture | Number of components. |
| `Mixture::kij` | Interaction parameter (1) | Mixture, indices i/j | Zero for an omitted interaction matrix. |
| `MixParams::reduced` | A, B (1) | Parameters, T (K), P (Pa) | A = aP/(RT)²; B = bP/(RT). |

`Float` supplies `from_f64`, `to_f64`, `abs`, `sqrt`, `cbrt`, `exp`, `ln`, `ln_1p`,
`cos`, `acos`, `mul_add` and `is_finite` as scalar support operations.

## Check inputs and handle errors

Fallible functions return `Result<_, Error>`; `omega_a` and `omega_b` return scalars.
`Error` is non-exhaustive. Match specific variants and keep a fallback arm.

| Error | Trigger |
|---|---|
| `InvalidInput { name, reason }` | Nonfinite or out-of-domain arguments, wrong slice lengths, or insufficient work/output space. |
| `NoValue { reason }` | A nonfinite computed result or no admissible cubic root. |
| `NoConvergence { reason }` | Rachford-Rice or PT flash reaches its iteration limit. |

Components require finite tc > 0, pc > 0 and omega in [−1, 3]. Temperatures and pressures
must be finite and positive. Composition slices need one finite nonnegative entry per component
and a finite positive sum; the functions normalize them. The crate supplies no component data.
`kij` is empty for zero interactions, or a symmetric row-major n × n matrix with zero diagonal;
each entry must be finite and less than one, and symmetry is checked exactly.
Pure and mixture attraction functions reject a nonpositive alpha root factor.
Fugacity and residual functions need Z > B; pressure needs v > b. Rachford-Rice needs positive
finite K values with values on both sides of one among active feed components.
Volume translation accepts finite caller shifts; it does not enforce a positive translated volume.
Helpers such as `MixParams::reduced` and the `Reduced` logarithms do not validate their inputs.
Model validity ranges are documented in [spec/](spec/), not enforced by input checks.

Use `f32` or `f64` through the sealed `Float` trait; an `_f32` or `_f64` input literal chooses
the type. The crate allocates nothing. Mixture, fugacity and residual work slices need
`MIX_WORK × n` entries; flash needs `FLASH_WORK × n`. Component output slices need at least n.
For `no_std`, use `default-features = false` in the dependency.
All transcendental math uses `libm`, the only library dependency.

`pt_flash` does not run a stability test. Its single-phase labels come from K signs or the
vapor fraction; a trivial solution returns `FlashPhase::Single` with NaN vapor fraction.
It may return `NoConvergence` near critical points. PH flash is outside this release.

## Understand accuracy and validation

The [validation report](docs/validation-report.json) covers 23 functions in each float type:
3,153 rows per type, including 291 error rows; route X covers 2,815 f64 and 2,686 f32 rows.
Route O uses 60-digit mpmath references checked by independent route S at 80 digits;
route X uses numpy/scipy float64 forms, while route P checks properties and material balances.
`worst` measures error in units of eps × |oracle|; `k` is the fixture bound in those units.
These are fixture measurements, not global accuracy guarantees; near-double roots and Gibbs ties are excluded.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python
(package `pyrmathcubiceos`, `ctypes`, standard library only). Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate (`capi/`), with the same results and bits.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The package `pyrmathcubiceos` in `python/` calls the C library through `ctypes`, with the
standard library only. The PyPI package is `pyrmathcubiceos` (platform wheels with the C library inside). It is not published yet; see [docs/python.md](docs/python.md) for setup, the API and a checked example.

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper for Node and browsers.
Install the JavaScript package from npm with `npm install @ricemath/cubic-eos`.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `cubiceos`, standard library only,
`float32` and `float64`). Status: complete, not yet published. See [docs/go.md](docs/go.md).
Install with `go get ricemath.com/cubic-eos@latest`; see https://pkg.go.dev/ricemath.com/cubic-eos.

### Perl

The repository of this crate also contains a binding over the C library for Perl
(`Math::RiceMath::CubicEos`, FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel (`CUBICEOS` functions, `f64` only).
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave
(`ricemath.cubiceos`, one MEX gateway). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record these recalled sources as `read: none`, locator `missing`:

- Soave (1972), *Equilibrium constants from a modified Redlich-Kwong equation of state*.
- Peng and Robinson (1976), *A new two-constant equation of state*.
- Robinson and Peng (1978), GPA research report RR-28 (PR78).
- Peneloux, Rauzy and Freze (1982), *A consistent correction for Redlich-Kwong-Soave volumes*.
- Wilson (1968), K-value correlation.
- Rachford and Rice (1952), *Procedure for use of electronic digital computers in calculating
  flash vaporization hydrocarbon equilibrium*.
- Michelsen and Mollerup, *Thermodynamic Models: Fundamentals and Computational Aspects*.
- Textbook cubic-root/Cardano methods, van der Waals one-fluid mixing and residual Helmholtz
  departure formulas; no source text was read.

The specs also record mpmath, numpy and scipy reference values as `read: none`, locator
`route O, S and X values only`. [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) describe
their use and licences. No cited paper or book was read; no source code was ported.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
