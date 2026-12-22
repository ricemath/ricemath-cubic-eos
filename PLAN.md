# PLAN: ricemath-cubic-eos

Status: all rows of release 0.1 are done. Version 0.1.0 is ready for the owner, who does the first
publish. Nothing is published; the crate keeps `publish = false`. See `docs/release-checklist-0.1.md`.

Plan row: THERMO-4 (`ricemathplan/domains/thermo-thermo-chem.md`): "PR, SRK, PR78, volume translation, mixing
rules, fugacity, stability test, PT/PH flash (Michelsen)", source `thermo` (MIT) and Michelsen & Mollerup,
size L, note "Complements `feos` (SAFT); check overlap". THERMO-5 (property correlations and data) and
THERMO-7 (activity models) are other crates; this crate holds no property data and no activity model.

## Overlap check (why the crate is still worth it)

1. `feos` (Rust and Python) is a SAFT library; as the seed author recalls, it also has a Peng-Robinson model,
   built on `ndarray` and dual numbers with allocation (not checked: no network, no source read).
2. `thermo` (Python, MIT) and Clapeyron.jl (Julia) have cubic EOS and flashes, but not in Rust.
3. This crate is `no_std`, allocates nothing (caller work slices), runs in `f32` and `f64`, and gives the
   same bits on every platform (`libm`): it fits embedded, WebAssembly and C ABI use.
4. Every function has fixtures from a 60-digit mpmath oracle with an independent second route, a float
   mirror that sets each tolerance, and plain forms that the fixtures reject; provenance is written down.
5. Small and checkable: four families, one mixing rule, one flash method. No data tables, so no data licence.

## Scope of release 0.1

Cubic equations of state for `f32` and `f64`, `no_std`, no allocation, no unsafe code. SI units: `T` in K,
`P` in Pa, `v` in m^3/mol, `a` in Pa m^6/mol^2, `b` in m^3/mol, `h` and `g` in J/mol, `s` in J/(mol K).
Mole fractions are slices; every function uses `x_i / sum(x)`.

| Module | Functions and types | Row |
|---|---|---|
| `eos` | `Family`, `Phase`, `Component`, `Reduced` (`log_term`, `ln_z_minus_b`), `GAS_CONSTANT`, `omega_a`, `omega_b`, `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b` | seed |
| `mixing` | `Mixture`, `MixParams` (`reduced`), `MIX_WORK`, `mixture_params` | seed |
| `roots` | `Roots`, `z_roots`, `z_phase` | CUBIC-ROOTS-AND-PHASE-SELECTION |
| `fugacity` | `ln_phi` | FUGACITY-COEFFICIENTS |
| `residual` | `residual_enthalpy`, `residual_entropy`, `residual_gibbs` | RESIDUAL-ENTHALPY-ENTROPY-GIBBS |
| `volume` | `pressure`, `translated_volume`, `ln_phi_shift` | PRESSURE-AND-VOLUME-TRANSLATION |
| `rachford_rice` | `rachford_rice`, `phase_compositions` | RACHFORD-RICE |
| `wilson` | `wilson_k`, `wilson_ln_k`, `wilson_pressure` | WILSON-K-VALUES |
| `flash` | `FLASH_WORK`, `FlashPhase`, `Flash`, `pt_flash` | PT-FLASH-SUCCESSIVE-SUBSTITUTION |

The table lists the crate-root re-exports. The module-only extensions are listed in scope cut 1.

## Scope cuts (decisions the owner can change)

1. PH and PS flashes with caller heat capacities are implemented in `flash_energy`. The stability test (Michelsen tangent plane
   distance: `fugacity::tangent_plane_distance`, `fugacity::stability_test`), the pure-component
   saturation functions (`fugacity::saturation_pressure`, `saturation_z`, `saturation_temperature`), the
   mixture bubble and dew pressures (`fugacity::bubble_pressure`, `dew_pressure`, `SATURATION_WORK`), the
   Wilson estimates (`wilson::wilson_bubble_pressure`, `wilson_dew_pressure`, `wilson_bubble_temperature`,
   `wilson_dew_temperature`, `wilson_vapor_fraction`, `wilson_flash`) and `mixing::mixture_d2a_dt2` are
   implemented as module-only extensions: they are not re-exported at the crate root. `pt_flash` does not
   call the stability test: it decides a single phase only from the signs of the Wilson K values, from a
   vapor fraction outside (0, 1), or reports `FlashPhase::Single` for the trivial solution.
2. The original `pt_flash` uses successive substitution only and preserves its release 0.1 results.
   The Rust extension `flash_stable::pt_flash_stable` calls the existing stability test first, then
   uses safeguarded dominant-eigenvalue acceleration and a Newton stage. Both retain a 500-step cap.
3. Volume translation takes the shifts `c_i` from the caller (Peneloux form, constant `c_i`). No correlation
   for `c_i` (that needs data, THERMO-5) and no temperature-dependent shift.
4. One mixing rule: the van der Waals one-fluid rule with a geometric mean and a symmetric `kij`. No
   asymmetric or temperature-dependent `kij`, no excess-Gibbs (Huron-Vidal, Wong-Sandler) rules: they need
   activity models (THERMO-7).
5. The Redlich-Kwong (1949) family, Twu or Mathias-Copeman alpha functions and other cubic forms are not
   in 0.1. The `Family` enum is `#[non_exhaustive]`, so they can come later.
6. No component database: component data are caller inputs. The test components of the fixtures are
   recalled values near methane, ethane, propane, n-butane, n-decane, n-hexadecane, CO2, N2 and water; they
   are test inputs, not property data.

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`. All transcendental math goes
  through `libm` (`sqrt`, `cbrt`, `exp`, `ln`, `ln_1p`, `cos`, `acos`, `fma`), so results are the same bits
  on every platform. Constants are `T::from_f64` of a decimal literal.
- G2. `no_std` without the default feature `std`. No allocation: a function that needs scratch space takes
  a caller `work` slice (`MIX_WORK = 3` entries per component for the mixture, `FLASH_WORK = 6` for the
  flash) and writes vector results into caller slices. `#![forbid(unsafe_code)]`. Only dependency: `libm`.
- G3. Errors: one `#[non_exhaustive]` enum. `Error::InvalidInput { name, reason }` names the first bad
  argument in the order of the signature (or the component field `tc`, `pc`, `omega`, or `kij`, `work`);
  `Error::NoValue` when a result is not finite (or no root `> B`); `Error::NoConvergence` for Rachford-Rice
  (200 steps) and the flash (500 steps). The checks are crate-internal helpers of `src/error.rs`.
- G4. Input rules: `tc`, `pc`, `t`, `p`, `v`, `z` finite and `> 0`; `omega` finite in `[-1, 3]`; `kij`
  empty or `n x n`, finite, `< 1`, symmetric, 0 on the diagonal; fractions finite, `>= 0`, sum `> 0`; the
  alpha root factor `1 + m (1 - sqrt(T/Tc)) > 0` (else `InvalidInput` `t`: far above the critical point
  the PR alpha function turns back). Validity ranges of the models are not checked.
- G5. Constants: `Omega_a`, `Omega_b` from the triple root of the critical cubic (fixtures check them
  against the critical conditions at 80 digits); `d1 - d2` is its own constant (`2 sqrt(2)` for PR); the
  gas constant is exact (`N_A k`, 8.314 462 618 153 24 J/(mol K)).
- G6. Stable forms: `Reduced::log_term` is `ln_1p((d1 - d2) B / (Z + d2 B)) / (d1 - d2)` and
  `Reduced::ln_z_minus_b` is `ln_1p((Z - 1) - B)` near the ideal gas; the roots use backward deflation
  (`e0 = -c0 / z1`, `e1 = (e0 - c1) / z1`) and Newton polish; Rachford-Rice forms its denominators with
  one `fma`. The fixtures hold low-pressure rows (1 kPa) that reject the plain logarithms (count in the
  fixture header).
- G7. The fugacity coefficient is the derivative form `d(n A_res / RT)/dn_i - ln Z`, valid at any given
  `Z > B` (on a root it equals the classic closed form with `Z - 1`). So the function value at a rounded
  root is well defined, and route S (numerical derivative of the residual Helmholtz energy) agrees with
  route O to 1e-40.
- G8. Roots: the real roots `> B`, ascending. `Phase::Stable` takes the root with the least
  `g_res / RT = (Z - 1) - ln(Z - B) - (A / B) L` (the first on a tie).
- G9. Flash: Wilson start, successive substitution on `ln K` with the unconstrained (negative-flash)
  Rachford-Rice root, stop when `max |d ln K| <= 4096 eps` (in `f32` about 5e-4, in `f64` about 9e-13).

## Sources and validation routes

- Route O: mpmath at 60 digits of the method form (`tools/oracle/formulas.py`), rounded to f64. For the
  flash: Newton on `ln K` at 60 digits from the float result.
- Route S: a second, independent computation at 80 digits: the critical conditions by `findroot` (the
  constants), `mpmath.diff` of the residual Helmholtz energy (fugacity, residual properties, pressure,
  `da/dT`), `findroot` of another form of the equation (roots, Rachford-Rice), Newton on `(x, y, V)` with
  the route S fugacities (flash). The generator stops when O and S differ by more than `1e-40 |o|`.
- Route X: numpy and scipy plain forms in float64 (`tools/oracle/routex.py`): `numpy.roots`, matrix
  products, `brentq`, `optimize.root`. No independent package with cubic EOS is installed (`thermo` is not
  in the oracle environment), so route X is a coarse check of the same mathematics. A value that differs
  from O by more than `1e-9 |o|` is dropped.
- Route P: the column `mono` of the fixtures (monotonic groups: `m` in omega, alpha in `tr`,
  `wilson_pressure` in `t`) and the property tests of each test file (named in each spec).
- The bound of each row: `|y - o| <= k eps |o|` (a row with `o = 0` must give exactly 0). `k` is the
  smallest power of two at least 4 times the largest error of a float mirror of the stated method
  (`tools/oracle/mirror.py`) over the rows of the function, and at least 16.

## Hard cases (rows in the fixtures; `tests/fixtures.rs` checks that they exist)

| Case | What the test compares |
|---|---|
| Small `B` (1e-6) with three roots: liquid roots near `B` | the roots to `k eps` relative; the forward deflation loses them in f32 |
| Ideal-gas limit (1 kPa): `ln phi`, `s_res` near 0 | relative error; the plain `ln(Z - B)` and log ratio are rejected (header count) |
| Liquid volumes (pressure as a small difference of large terms, `v = 1.0001 b`) | relative error of `P`; `k` is large (2^20 in f64): the cancellation is in the method |
| `g_res` of liquids (cancellation of `Z - 1`, `ln(Z - B)` and `(A/B) L`) | relative error; `k` 2^16 in f64 |
| Near-double roots and Gibbs ties | left out of the fixtures (gaps below 1e-4 relative): the root count and the stable root are ill-conditioned there |
| Rachford-Rice: K within 1e-6 of 1 (case 21), K from 1e-8 to 1e5 (case 22), roots near 0 and 1, a negative root | relative error of `V` |
| PR78 switch at `omega = 0.491` and a heavy component (`omega` 0.717) in the flash | exact switch; flash values |
| f32: fourth powers do not occur; `a` of a component is near 1 Pa m^6/mol^2 | f32 rows of every function, with their own `k` |

## Accuracy table

Largest route O errors and largest fixture bounds `k`, copied at the report precision from
`docs/validation-report.json`. Errors use units of `eps * scale`, where `scale = |oracle|`;
each fixture bound is `k * eps * scale`. These measurements cover the fixtures, not every valid input.

| Function | f64 worst | f32 worst | k f64 | k f32 |
|---|---:|---:|---:|---:|
| `omega_a` | 0.000e0 | 2.532e-1 | 1.600e1 | 1.600e1 |
| `omega_b` | 0.000e0 | 2.303e-1 | 1.600e1 | 1.600e1 |
| `m_factor` | 5.830e0 | 2.161e1 | 3.200e1 | 1.280e2 |
| `alpha` | 2.263e1 | 2.915e1 | 1.280e2 | 1.280e2 |
| `pure_a` | 2.766e0 | 2.367e0 | 1.600e1 | 1.600e1 |
| `pure_da_dt` | 2.716e0 | 2.332e0 | 1.600e1 | 1.600e1 |
| `pure_b` | 9.738e-1 | 5.475e-1 | 1.600e1 | 1.600e1 |
| `mixture_params` | 3.554e0 | 3.153e0 | 1.600e1 | 1.600e1 |
| `z_roots` | 2.395e0 | 5.197e0 | 1.600e1 | 3.200e1 |
| `z_phase` | 2.059e0 | 2.332e0 | 1.600e1 | 1.600e1 |
| `ln_phi` | 1.064e2 | 1.053e2 | 5.120e2 | 5.120e2 |
| `residual_enthalpy` | 1.766e0 | 2.387e0 | 1.600e1 | 1.600e1 |
| `residual_entropy` | 1.607e0 | 2.352e0 | 1.600e1 | 1.600e1 |
| `residual_gibbs` | 8.756e3 | 2.356e3 | 6.554e4 | 1.638e4 |
| `pressure` | 1.527e5 | 6.189e4 | 1.049e6 | 2.621e5 |
| `translated_volume` | 0.000e0 | 2.870e-1 | 1.600e1 | 1.600e1 |
| `ln_phi_shift` | 7.795e-1 | 3.000e-1 | 1.600e1 | 1.600e1 |
| `rachford_rice` | 9.921e1 | 2.273e1 | 5.120e2 | 1.280e2 |
| `phase_compositions` | 9.811e-1 | 1.084e0 | 1.600e1 | 1.600e1 |
| `wilson_k` | 4.559e0 | 4.038e0 | 3.200e1 | 3.200e1 |
| `wilson_ln_k` | 4.902e1 | 1.906e1 | 2.560e2 | 2.560e2 |
| `wilson_pressure` | 4.108e0 | 3.966e0 | 3.200e1 | 3.200e1 |
| `pt_flash` | 1.354e3 | 2.109e3 | 8.192e3 | 8.192e3 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions come from a float mirror of the stated method in the generator, not from the code of the row. If
a row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `CUBICEOS-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, eos, mixing, oracle, fixtures, stubs, specs, gate | - |
| CUBIC-ROOTS-AND-PHASE-SELECTION | `roots`: `Roots`, `z_roots`, `z_phase` | - |
| FUGACITY-COEFFICIENTS | `fugacity`: `ln_phi` | - |
| RESIDUAL-ENTHALPY-ENTROPY-GIBBS | `residual`: three functions | - |
| PRESSURE-AND-VOLUME-TRANSLATION | `volume`: three functions | - |
| RACHFORD-RICE | `rachford_rice`: two functions | - |
| WILSON-K-VALUES | `wilson`: three functions | - |
| PT-FLASH-SUCCESSIVE-SUBSTITUTION | `flash`: `pt_flash` and its types | roots, fugacity, Rachford-Rice and Wilson rows |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -8 | C library `capi/`: 25 core functions in f64 and f32 with stateless error codes and error details, generated header, no_std build, fixture replay (not the stability data), thread test, C smoke test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | Private WebAssembly module, JavaScript wrapper, type checks, native-bit fixture replay, docs/wasm.md and checked Node example | C-LIBRARY-1 to -8 |
| PYTHON-1 to -4 | Private Python package `python/` (ctypes over the C library), fixture replay, thread test, docs/python.md and checked example | C-LIBRARY-1 to -8 |

Each function row edits only its own module file and spec file and makes its own test file, so the six
rows without a dependency run in parallel on disjoint files. Only the seed and the report row edit
`src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit `Cargo.toml`, `README.md` and
`CHANGELOG.md`.

Rust regular phase-envelope segments are implemented in `envelope`; see
`docs/expansion/x62-phase-envelope.md`. Critical-point location, branch joining
and global envelope extrema remain unfinished, as documented there.

## Later, not in 0.1

Other alpha functions and families; excess-Gibbs mixing
rules; temperature-dependent volume shifts; component data (THERMO-5); the Python package,
WebAssembly and calculator pages; units.

## Not measured or not done in the seed

- No book or paper was read: every citation is `read: none` with locator `missing`. The `m(omega)`
  polynomials, the Wilson constant 5.373 and the PR78 switch are as the seed author recalls them; a reader
  of Soave (1972), Peng and Robinson (1976, 1978) and Wilson (1968) must confirm them.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses numpy's `sqrt`, `cbrt`, `exp`, `log`, `log1p`, `cos`, `arccos` and `math.fma`; the crate uses
  `libm`; the factor 4 covers the difference. No Rust code of a stub function was written to try the
  tolerances.
- The flash tolerance (`k` 8192) holds the stop rule of the successive substitution (`4096 eps`); an
  implementation that stops one step earlier or later stays inside it when the contraction is not slow.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
