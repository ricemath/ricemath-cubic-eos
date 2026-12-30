# Release notes

- Add Rust `mixing_ge`: asymmetric, temperature-dependent `kij` (A + B T + C / T), Huron-Vidal and Wong-Sandler mixing from a caller excess Gibbs energy and ln gamma, and `ln_phi_ge`; no change to `Mixture`.
- Add Rust `flash_stable::pt_flash_stable` with stability screening, dominant-eigenvalue acceleration and safeguarded Newton steps.

## Unreleased

<!-- parts -->
- The workflow `.github/workflows/nuget.yml` builds and tests the NuGet package `RiceMath.CubicEos` and uploads it as the artifact `nuget-package`; it publishes nothing and holds no NuGet key. It starts on a `v*` tag, a push to `nuget/**` or a manual run. The package is not on nuget.org yet; the upload is done by `ricemath/ricemath-publish`.

- Pages for Kotlin, PHP, Swift and Visual Basic say the package is in preparation; the Languages line links them, and the gate has a step for each.
- Feature `simd`: the AVX2 kernels are removed. Measured, none was faster than the plain loop (up to 2.6 times slower). On x86-64 the batch functions use the scalar kernel and `batch_kernel()` returns `"scalar"`; NEON kernels on ARM64 stay. Results do not change.
- C library: the shared library names itself (`libricemath_cubic_eos_capi.so` on Linux, `@rpath/libricemath_cubic_eos_capi.dylib` on macOS), so a program linked with it starts on another machine; the release archives are checked for this and run from a folder with no build folder.
- Release wheels: every wheel build step of `wheels.yml` stages LICENSE-MIT, LICENSE-APACHE and NOTICE first (`tools/python/stage_licences.sh`), and each wheel job checks its wheels for the licence files before the upload (`tools/python/check_wheel_licences.py`); `tests/wheel_licences.rs` refuses a workflow without them.
- Gate and release CI test the crate package as a user gets it: `include` leaves out the tests that read repository files or start python3 (they still run in the repository), the gate unpacks the package and runs `cargo test --offline` there with no python3, node or git, and `release-ci.yml` does the same on each platform.
- Gate: the Ada `gnatcheck` step puts `$HOME/.local/opt/gnatcheck/gate-bin` first on `PATH` when the folder exists (SKIPPED stays only when the tool is still missing), uses absolute rule and output paths, and fails with the findings on any non-zero exit. `ada/gnatcheck.rules` spells `+RGoto_Statements`. Seven subprograms (`Critical.Residuals`, `Flash.Pt_Flash_Stable`, `Fugacity.Saturation_Pressure`, `Fugacity.Mix_Pressure`, `Uncertain_Alpha.Compute`, `Uncertain_Eos.Compute`, `Wilson.Saturation_Temperature`) are split into private helpers to meet the limit 20; no result, tolerance or public name changed.
- Rust API change (for release 0.2.0): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `uncertain` are now the shared types of `ricemath-core` (`ricemath_core::measured`), so a measured value can go into another ricemath library; `Fraction` is exported too, for `Measured::from_fraction`. `Measured::new` returns the shared `ricemath_core::measured::UncertainError`; `?` changes it into this library's `UncertainError` with the same texts. Results, warnings and C, wasm and Python outputs do not change.
- Ada tests: `run_tests.adb` split from its multi-unit layout into `foundation_tests.ads/.adb` so gprbuild compiles it (the AUnit suite now runs: 37 tests); no Ada library result changed. `Fugacity_Tests` f32 (`amount scaling`, `weighted sum at arbitrary Z`) now measures the error against the size of the summands (rounding at Z=0.3 cancels digits; the 16/64 eps factors stay); no library function was wrong.
- Gate: the Ada AUnit step finds `aunit.gpr` through `GPR_PROJECT_PATH`, runs from the repository root, keeps the test exit status, and fails (no SKIPPED) when gprbuild or AUnit is missing; no Ada library function changed.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests, not on every task branch push; it cancels superseded runs except for tags and release branches.
- Go: add `CriticalPoint`, `CriticalPointFrom`, `PhaseEnvelope`, `PhaseEnvelopeWithOptions` and `FullPhaseEnvelope` (`PhFlash` and `PsFlash` were there) with replay tests from `tests/data/critical_replay.tsv` and `tests/data/envelope.tsv`; Ada and Excel are still open for these functions.
- WebAssembly: add `phFlash`, `psFlash`, `phaseEnvelope`, `phaseEnvelopeWithOptions`, `criticalPoint`, `criticalPointFrom` and `fullPhaseEnvelope` (module calls 49 to 55), replayed against `tests/data/flash_energy.tsv`, `flash_energy_f32.tsv`, `critical_replay.tsv` and `envelope.tsv`.
- Ada: add `Ph_Flash`, `Ps_Flash` (package `Flash_Energy`), `Critical_Point`, `Critical_Point_From` (package `Critical`), `Phase_Envelope` and `Phase_Envelope_With_Options` (package `Envelope`) with replay tests from `tests/data/flash_energy.tsv`, `flash_energy_f32.tsv`, `critical_replay.tsv` and `envelope.tsv`. `full_phase_envelope` is still open for Ada (named on the functions page with the reason).
- C library: export `ph_flash`, `ps_flash`, `critical_point`, `critical_point_from`, `phase_envelope`, `phase_envelope_with_options` and `full_phase_envelope` for `double` and `float`, with status code, error detail, caller buffers and a length function (`rm_cubiceos_phase_envelope_size`). None of these Rust functions has an uncertainty, so there is no `_u` or `_propagate` form. The wrappers for C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and the Excel XLL are added, each tested against the reference data.
- Ada: add `Pressure_Alpha`, `Z_Alpha`, `Ln_Phi_Alpha`, `Mixture_Pressure_Alpha`, `Mixture_Z_Alpha`, `Mixture_Ln_Phi_Alpha`, `Tangent_Plane_Distance`, `Stability_Test`, `Saturation_Pressure`, `Saturation_Z` and `Saturation_Temperature`, each replayed against its reference data.
- Ada: add `Bubble_Pressure`, `Dew_Pressure` and `Pt_Flash_Stable` with f64 and f32 replay tests; the Ada coverage test now lists only `ge_params` and `ge_ln_phi` as open.
- Ada: add `Wilson_Bubble_Pressure`, `Wilson_Dew_Pressure`, `Wilson_Vapor_Fraction` and `Wilson_Flash` with replay tests from `tests/data/wilson_saturation*.tsv` and `tests/data/wilson_flash*.tsv`.
- C#: methods accept `Measured` numbers under the same name and give an `UncertainResult` with the gradient and warnings; the `Propagate` methods take spans and a correlation matrix. Plain calls do not change.
- Ada: add `Uncertain_Alpha` with measured overloads of `Alpha_Derivs` and `Pure_A_Derivs` (output `Which`: value, `D1`, `D2`; Mathias-Copeman seam); tested against the Rust core in `tests/ada_uncertain_alpha.rs`, which the gate runs. The coverage test lists the six functions without a plain Ada form, each with its reason. Plain calls do not change.
- Ada: add `Uncertain_Roots` with measured overloads of `Z_Roots` (root `Index`), `Z_Phase` and `Ln_Phi_Shift`; the plain calls do not change.
- Ada: the gate runs `tests/ada_uncertain_gate.rs`, which fails when a C `_u` or `_propagate` function has no Ada form (and no reasoned entry); `docs/ada.md` lists the Ada uncertainty forms.

- Python: `wheels.yml` builds a source package (no built C library; `tools/gen_keep.py` keeps the C exports in the pyo3 module) and wheels for free-threaded Python 3.14t; the artifacts are named `extra-*` and are not published.
- Ada: `Alpha_Derivs` and `Pure_A_Derivs` in the new `Alpha` package, tested against the rows of `tests/data/alpha.tsv` (f64 and f32).
- Ada: `Wilson_Bubble_Temperature` and `Wilson_Dew_Temperature` in the `Wilson` package, tested against `tests/data/wilson_saturation.tsv` and its f32 file.
- C release: add an archive for Windows on ARM64 and x86-64-v3 and x86-64-v4 archives for Linux and Windows, replayed against the baseline results.

- COBOL: tests of the 16 mixture, saturation, stability and Wilson functions (`cobol/tests/functions.cob`) against the reference data, `cobol/examples/saturation.cob`, and a gate step that runs all COBOL tests and fails when `cobc` is missing; `run.sh` links the C library statically.
- Go: uncertainty forms (`U` and `Propagate`) of `PureB`, `AlphaDerivations`, `PureADerivations`, `PressureAlpha`, `ZAlpha`, `LnPhiAlpha`, `LnPhiShift`, `WilsonK`, `WilsonLnK` and `WilsonPressure`, with the types and seams of `go/uncertain.go`; plain calls do not change.
- MATLAB and Octave: the 19 functions with a C `_propagate` form accept scalar structs with `value` and `std_dev` mixed with plain numbers under the same names; the result has `value`, `std_dev` and `gradient`, and `near_limit` is a warning. The plain path does not change.

- Java: regression tests for plain `double` and `float` calls (same result bits, same types and errors), a replay of `tests/data/uncertain_reference.tsv` through the measured overloads, and an Uncertainty section in `java/README.md` with both calls side by side; plain calls do not change.
- COBOL: copybooks `RMUNCERT.cpy` and `RMUNCERTP.cpy` with `RM-<NAME>-U` paragraphs for the 19 functions with a C `_propagate` form (arrays by reference, correlation, gradient, notes, `RM-NOTE-TEXT-U`), and `cobol/examples/uncertain.cob`; the plain copybooks and calls do not change. The code is written by `tools/gen_cobol_uncertain.py`.
- Fortran: same-name measured generics for the 19 functions with a C `_propagate` form, in double and single precision, with `rm_cubiceos_measured`, `rm_cubiceos_measured_out` (value, `std_dev`, gradient, `note`), an optional `corr` matrix, `cubiceos_note_text` and `cubiceos_exact`; the specific procedures and plain calls do not change. The code is written by `tools/gen_fortran_uncertain.py`.
- R: the 19 functions with a C `_propagate` form accept S3 objects of class `uncertain` (accessors `$nominal`, `$std_dev`, optional `$covariance(other)`) mixed with numbers under the same names; results are built with the caller's operators as value + gradient * (input - nominal). A `near_limit` warning names the input; an unavailable field is `NA` with an `unavailable` attribute. The plain path does not change. `r/tools/gen_wrappers.py` now also wraps the alpha-form functions and gives the output buffers of `saturation_z` the size that C writes.

- Ada: add `Ricemath_Cubic_Eos.Uncertain` with `Measured`, `Result` (gradient and `Note`), `Image` and same-name measured overloads of `Wilson_K`, `Wilson_Ln_K` and `Wilson_Pressure`; the plain calls do not change.
- Python: the 19 functions with a C `_propagate` form accept measured scalar inputs (objects with `nominal` and `std_dev`) under the same name; the plain path does not change. New `NearLimitWarning`, `UncertainTuple` and `UncertainRoots`.
- The WebAssembly module and the JavaScript package accept `{ value, stdDev }` records mixed with numbers under the existing names of 19 functions, and give `value`, `stdDev` and `gradient`; the plain calls do not change. `docs/wasm.md` and `wasm/js/README.md` have the section "Numbers with an uncertainty".
- Ada: the tolerance `Epsilon` is now `Real'Model_Epsilon`, the machine epsilon as in Rust (it was `Real'Epsilon / 2.0`, which is 4 times too large for Float and 2 times for Long_Float). Stop rules and checks that use it are tighter, so a root, flash or Rachford-Rice result can differ in the last digits.
- The C release archive holds `ricemath_cubic_eos_uncertain.h` beside the plain header. `docs/c-api.md` has the section "Numbers with an uncertainty", and `capi/examples/example.c` shows note handling.

- Add Rust `_u` and `_propagate` forms of `z_roots`, `z_phase`, `saturation_pressure`, `saturation_z` and `saturation_temperature`; the plain calls do not change.
- Add the NuGet package `RiceMath.CubicEos` with the C library in `runtimes/<rid>/native/`, and the workflow `.github/workflows/nuget.yml`.

- Add COBOL calls for the alpha, mixing-rule, `kij` and stable-flash functions (12 functions, with a test against `tests/data/alpha.tsv` and `tests/data/mixing_ge.tsv`).
- Add twelve Excel XLL functions: `ALPHA_DERIVS`, `PURE_A_DERIVS`, `PRESSURE_ALPHA`, `Z_ALPHA`, `LN_PHI_ALPHA`, `MIXTURE_PRESSURE_ALPHA`, `MIXTURE_Z_ALPHA`, `MIXTURE_LN_PHI_ALPHA`, `GE_PARAMS`, `GE_LN_PHI`, `KIJ_VALUE` and `PT_FLASH_STABLE`.

- Add the Excel XLL function `REDUCED` (`rm_cubiceos_reduced`): inputs mixture `a`, `b`, `T`, `P`; result `A` and `B`, dimensionless. Perl has its 9 missing functions with tests against `tests/data/alpha.tsv` and `tests/data/flash_stable.tsv`; the R testthat tests run in `tools/gate.sh`.

- Add native Go `PhFlash` and `PsFlash` with caller polynomial heat capacities and pure saturation splits.

- Add Go Redlich-Kwong 1949, Twu and Mathias-Copeman alpha functions (`PressureAlpha`, `ZAlpha`, `LnPhiAlpha`, mixture calls).

- Fix Rust `mixing_ge::KijModel::value`: an index outside the matrix now gives 0, as documented.

- Add C and Java stability-screened PT flash calls in both precisions and generated MATLAB/Octave wrappers.

- Add Rust caller-supplied RK1949, Twu and Mathias-Copeman alpha derivatives and pure/mixture pressure, Z and fugacity functions.

- Add Rust regular bubble/dew branch continuation with caller buffers and sampled maxima; critical points and global extrema remain deferred.
- Add Rust PH and PS flashes with caller polynomial heat capacities and pure-component phase splits.

- Use four f32 lanes or two f64 lanes in the ARM64 NEON batch kernels.
- Require ARM64 cross tools and run NEON tests in the gate.

- Turn on the cargo feature `simd` for kernels of the batch functions. They give the same bits as the scalar kernels. The feature is off by default.
- The feature `simd` also has NEON kernels for ARM64. They give the same bits as the scalar kernels.

## 0.1.2 — Rust and Python — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. Read the [function reference](docs/pages/functions.md).
- Rust: new module `batch` with `m_factor_batch`, `alpha_batch` and `ln_phi_shift_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch call gives `BatchError` and does not write the output. `batch_kernel` gives the name of the code that the batch functions use.
- No change to the other functions or their results. The Python package has no batch functions.
- Find the planned language interfaces on the [language status page](docs/pages/under-construction.md).
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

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

- C library: measured `_u` and `_f32_u` forms of the 19 functions with a propagation form, in `ricemath_cubic_eos_uncertain.h`.
