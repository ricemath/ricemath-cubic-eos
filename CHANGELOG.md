# Changelog

## Unreleased

- Private Python package `python/` (ctypes over the C library) with fixture replay, thread test and a checked example; see [docs/python.md](docs/python.md).

- Private WebAssembly module and JavaScript wrapper with f64/f32 calls, fixture replay and a checked Node example; see [docs/wasm.md](docs/wasm.md).

- C library `capi/` (static and shared library, no_std build, generated header `capi/include/ricemath_cubiceos.h`, 25 core functions in f64 and f32, stateless error codes and caller-owned error details, not published).

## 0.1.0 (not yet published)

- Cubic EOS for f32 and f64: van der Waals, SRK, PR and PR78; no_std, no allocation,
  libm math, caller-supplied component data, MIT OR Apache-2.0.
- Shared API: sealed `Float`, `Error`, `Component`, `Family`, `Phase`, `Reduced`,
  `Mixture`, `MixParams`, `Roots`, `Flash`, `FlashPhase` and caller work slices.
- `eos`: `omega_a`, `omega_b`, `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`.
- `mixing`: `mixture_params`, van der Waals one-fluid mixing with symmetric kij.
- `roots`: `z_roots`, `z_phase`, including selection by least residual Gibbs energy.
- `fugacity`: `ln_phi`, using stable logarithms and the residual Helmholtz derivative.
- `residual`: `residual_enthalpy`, `residual_entropy`, `residual_gibbs`.
- `volume`: `pressure`, `translated_volume`, `ln_phi_shift` (caller-supplied shifts).
- `rachford_rice`: `rachford_rice`, `phase_compositions`, including negative flash.
- `wilson`: `wilson_k`, `wilson_ln_k`, `wilson_pressure`.
- `flash`: `pt_flash`, successive substitution from Wilson K values. Stability testing
  and PH flash are deferred; convergence can be slow near critical points.
- All 23 numerical functions re-exported at the crate root.
- Rust fixture replay and property tests for f64/f32, mpmath routes O/S and independent
  numpy/scipy route X; fixture provenance, spec checks and lint standard v1 in the gate.
- [Validation report](docs/validation-report.json) records route O worst errors, bounds
  and replay counts for every numerical function and float type. The gate compares it
  with `examples/validation_report.rs` output; README and PLAN show its measurements.
- Version 0.1.0 metadata and an [owner release checklist](docs/release-checklist-0.1.md).
  Publishing remains disabled with `publish = false`; no release has been published.
