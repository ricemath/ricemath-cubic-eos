# Release notes

## 0.1.2 — Rust and Python — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. Read the [function reference](docs/pages/functions.md).
- Rust: new module `batch` with `m_factor_batch`, `alpha_batch` and `ln_phi_shift_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch call gives `BatchError` and does not write the output. `batch_kernel` gives the name of the code that the batch functions use.
- No change to the other functions or their results. The Python package has no batch functions.
- Use four f32 lanes or two f64 lanes in the ARM64 NEON batch kernels.
- Require ARM64 cross tools and run NEON tests in the gate.

- Turn on the cargo feature `simd` for AVX2 kernels of the batch functions. They give the same bits as the scalar kernels. The feature is off by default.
- The feature `simd` also has NEON kernels for ARM64. They give the same bits as the scalar kernels.
- Read the new [function reference](docs/pages/functions.md) for plain explanations,
  input limits, units, results and errors.
- Find the planned language interfaces on the [language status page](docs/pages/under-construction.md).

## 0.1.1 — Python — 2026-12-13

- Install the Python package as `pyrmathcubiceos` from PyPI.
- Call the C library from Python through ctypes, with f64 and f32 calculations.
- Receive error details for invalid inputs and failed calculations.
- Build the C static or shared library directly from a checkout for f64 and f32
  calculations with caller-owned error details; see the [C guide](docs/c-api.md).
- See the [Python guide](docs/python.md) for installation and examples.

## 0.1.1 — JavaScript — 2026-12-10

- Install `@ricemath/cubic-eos` from npm.
- Call the library from JavaScript or TypeScript through WebAssembly.
- Use f64 or f32 calculations with caller-owned arrays.
- See the [WebAssembly guide](docs/wasm.md) for examples.

## 0.1.1 — Rust — 2026-12-08

- Use the Rust crate at version 0.1.1 from crates.io.
- The Rust API continues to provide the gas, liquid and phase-split calculations below.

## 0.1.0 — Rust — 2026-12-07

- Calculate gas and liquid properties with four cubic equations of state:
  van der Waals, Soave-Redlich-Kwong (SRK), Peng-Robinson (PR), and PR78.
- Supply your own substance properties and pair interaction values.
  The crate includes no substance data table.
- Calculate pure-fluid and mixture attraction and co-volume values.
- Find liquid and vapor volume states, or select the root with the least residual Gibbs energy.
- Calculate fugacity coefficients to compare components between phases.
- Calculate enthalpy, entropy and Gibbs energy differences from an ideal gas.
- Calculate pressure from molar volume and apply caller-supplied volume shifts.
- Estimate vapor-to-liquid ratios with Wilson correlations.
- Solve the Rachford-Rice balance for phase amounts and compositions.
- Run a pressure-temperature flash by successive substitution.
  Convergence can be slow near a critical point.
- Use f32 or f64 numbers, including builds without the Rust standard library.
  The core allocates no memory and uses caller-owned work slices.
- Choose either the MIT licence or Apache Licence 2.0.
