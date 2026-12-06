# Expansion after release 0.1

This is a candidate scope, not a change to PLAN.md, the release API or an authorization to implement.
Inputs read: AGENTS.md, PLAN.md (Scope cuts; Later, not in 0.1), PROVENANCE.md,
all 15 spec files, src/lib.rs exports and docs/sverif/dod.md (D1, D5, D6, D7).

SKIPPED: upstream module names/docstrings, pinned documentation and independent licence-text checks.
This session forbids network access; PROVENANCE.md marks thermo, feos, Clapeyron.jl and the
books/papers as not read. No download was attempted. thermo has no pinned version (version `-`),
so no upstream function inventory or version-specific comparison is claimed. No external code,
component table or reference value was read, copied or generated. Source licences below are the
repository's recorded terms, not newly verified permissions. All external citations remain read: none,
locator: missing. Later research must respect provenance approval before reading a new source.

The current specs already implement stability_test/tangent_plane_distance, pure saturation pressure,
temperature and Z, mixture bubble/dew pressure, Wilson bubble/dew pressure/temperature and flash,
and mixture_d2a_dt2. Their old deferral in PLAN.md does not make them new expansion candidates.
The root exports still list the original scope; re-exporting existing functions is a separate owner decision.
Stability integration into pt_flash is distinct from the existing standalone stability function.

Notation: every signature sketch is generic over T: Float; M means &Mixture<'_, T>, C means
&Component<T>, W means &mut [T], and X means &[T]. Every fallible result uses Error.
New public types, module/export edits and scratch constants need explicit scope in later packets.
All proposed core work preserves no_std, libm only, no allocation, caller-owned storage, SI units,
normalized mole fractions, argument-order errors and f32/f64 coverage. No new tools or lint checkers
are needed for the five drafted candidates. No database, Petri net or runtime state change is proposed.

Source keys (repository attribution, not evidence of reading an upstream text):
- R: PLAN.md and named spec formulas; repository MIT OR Apache-2.0; direct repository reading.
- M: Michelsen and Mollerup, Thermodynamic Models (any edition); copyright; not read.
- E: Soave (1972), Peng and Robinson (1976), Robinson and Peng (1978); copyright; not read.
- V: Peneloux, Rauzy and Freze (1982); copyright; not read.
- N: mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1; BSD-3-Clause per PROVENANCE.md;
  reference tools only, not algorithm implementations to port. Documentation access is skipped.
- U: thermo, version unpinned, MIT per PROVENANCE.md; named context only, never a port source.
No candidate bundles data. Any later component, alpha, interaction or ideal-gas coefficient dataset
needs its own source/terms and owner check; an algorithm licence does not cover property data.

Routes in the table are planned: O = independent 60-digit mpmath formula/solve, checked by S at
80 digits where meaningful; X = independent numpy/scipy float64 computation; P = Rust identities,
inverses, conservation and error tests. References never call the crate. Future generator rows create
fixtures, manifests and per-type float-mirror tolerances before function rows; none is changed here.
Each new test must finish under one minute; use bounded grids and separately scoped benchmarks.

Sizing: numbers count medium rows, each at most 40 minutes of writing plus separate test work.
Core counts include specs, an authorized oracle/fixture row and Rust tests; a one-function wrapper
usually needs 1–2 rows. B means an additional 6–7 binding rows: C 1, wasm/JS 1, Go pure 1,
Go cgo 1, ctypes 1, pyo3 1–2. pyo3 is absent from the done-bar inventory and needs an owner-approved
bootstrap/dependency decision before that estimate applies. No new Rust library dependency is proposed.
Every table size includes B to expose the full done-bar cost, even for candidates owned elsewhere.
Other present adapters (Perl, MATLAB, Excel and XLL) need separate scope and estimates if selected.
Large algorithms must be split into dependent medium rows at useful boundaries before authoring.

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence | Planned oracle routes | Size (medium rows) | Needs / owner and cut assessment |
|---|---|---|---|---|---|---|
| C1 Convenience | molar_volume(mix: M, x: X, t: T, p: T, phase: Phase, work: W) -> Result<T, Error> | Users have T/P/composition rather than A/B/Z; R: roots, mixing and volume specs. | R, E, N | O root then ZRT/P; X solve P(v); P pressure inverse | 1–2 + B | THERMO-4; reuse existing helpers; no shift unless explicitly requested. |
| C2 Convenience | ln_phi_phase(mix: M, x: X, t: T, p: T, phase: Phase, work: W, out: W) -> Result<T, Error> | Users otherwise repeat mixture reduction and root choice before ln_phi; R: fugacity/roots specs. | R, M, N | O chemical potentials; X independent roots/fugacity; P selected-Z equivalence | 1–2 + B | THERMO-4; returns selected Z; agree output-on-error contract. |
| C3 Convenience | residual_properties(mix: M, x: X, t: T, p: T, z: T, work: W) -> Result<[T; 3], Error> | Users needing h,s,g can share mixture and logarithm calculations; R: residual spec. | R, M, N | O Helmholtz derivatives; X plain formulas; P g=h-Ts | 1–2 + B | THERMO-4; fixed order [h,s,g]; benchmark any speed claim separately. |
| C4 Convenience | pressure_batch(mix: M, x: X, t: X, v: X, work: W, out: W) -> Result<(), Error> | State grids should reuse caller storage without per-state API orchestration; frequent use inferred from R: volume spec. | R, E, N | O scalar grid; X vector formulas; P scalar equivalence | 2 + B | THERMO-4; equal-length arrays; decide first failure index and partial writes; no SIMD promise. |
| C5 Convenience | bubble_temperature(mix: M, x: X, p: T, bracket: [T; 2], work: W, y: W) -> Result<T, Error> | EOS users may know pressure rather than temperature; R: mix_saturation and wilson_saturation specs. | R, M, N | O coupled equilibrium; X scipy solve; P inverse on specified branch | 3–4 + B | THERMO-4; bracket policy, retrograde/multiple solutions; dew inverse is a separate row. |
| S1 Sibling | pressure_derivatives(mix: M, x: X, t: T, v: T, work: W) -> Result<[T; 2], Error> | Compressibility and temperature solvers need local pressure slopes; R: volume and mixing derivative formulas. | R, E, N | O analytical slopes + S diff; X finite differences; P dilute/van der Waals limits | 1–2 + B | THERMO-4; not an explicit old cut; no sound-speed or global stability claim. |
| S2 Sibling | saturation_slope(family: Family, comp: C, t: T) -> Result<T, Error> | Saturation tracing needs dPs/dT without differencing repeated solves; R: pure_saturation formula. | R, E, N | O equilibrium + Clapeyron; X finite difference Ps; P Clapeyron identity | 1–2 + B | THERMO-4; pure saturation cut superseded by its spec; critical limit still excluded. |
| S3 Sibling | ph_flash(mix: M, z: X, p: T, h: T, ideal_h: impl Fn(T) -> Result<T, Error>, bracket: [T; 2], work: W, x: W, y: W) -> Result<(T, Flash<T>), Error> | Energy balances specify P/H rather than P/T; R: Later PH flash; M topic. | R, M, N; ideal-gas data terms separate | O coupled energy/equilibrium; X scipy solve; P balance and PT inverse | 5–8 + B | THERMO-4 consumes caller model from THERMO-5; cut still holds: ideal reference, multiphase stability and bracketing unresolved. Split caloric contract, outer solve and difficult cases. |
| S4 Sibling | ps_flash(mix: M, z: X, p: T, s: T, ideal_s: impl Fn(T, T) -> Result<T, Error>, bracket: [T; 2], work: W, x: W, y: W) -> Result<(T, Flash<T>), Error> | Isentropic calculations specify entropy; R: Later PS flash; M topic. | R, M, N; caloric data terms separate | O coupled entropy/equilibrium; X scipy solve; P balance and PT inverse | 5–8 + B | THERMO-4 after S3; cut still holds: reference entropy, ideal mixing and branch handling; define callback composition/reference semantics first. |
| S5 Sibling | pt_flash_accelerated(mix: M, z: X, t: T, p: T, work: W, x: W, y: W) -> Result<Flash<T>, Error> | Near-critical successive substitution may exhaust its iteration budget; R: Scope cut 2; M topic. | R, M, N | O independent equilibrium; X scipy nonlinear solve; P conservation/fallback | 4–6 + B | THERMO-4; cut still holds: no validated acceleration/Newton strategy. Split stability integration, safeguarded acceleration and critical cases; no Petri change. |
| S6 Sibling | alpha_with_coefficients(tr: T, coefficients: &[T; 3]) -> Result<T, Error> | Callers with fitted alpha coefficients need alternatives to m(omega); R: Scope cut 5. | R, U context only; exact paper/licence unresolved | O explicit approved formula; X derivative checks; P alpha(1)=1 | 3–5 + B | THERMO-4; choose Twu or Mathias-Copeman, not both; cut still holds: formula, validity and fitting data require approved research. |
| S7 Sibling | rk_a(comp: C, t: T) -> Result<T, Error> | Legacy comparisons can require original Redlich-Kwong; R: Scope cut 5. | R; original source absent from provenance, licence/reading approval needed | O approved RK formula; X pressure roots; P critical conditions | 3–4 + B | THERMO-4; cut still holds: new family and derivative/root integration need owner scope; sketch alone does not add a Family variant. |
| S8 Sibling | excess_gibbs_params(mix: M, x: X, t: T, ge_rt: T, work: W) -> Result<MixParams<T>, Error> | Strongly nonideal mixtures may need more than geometric mixing; R: Scope cut 4. | R, M; exact rule/source terms unresolved | O independent approved rule; X nonlinear constraints; P selected limiting rule | 5–8 + B | THERMO-4 rule consumes THERMO-7 model; cut still holds: choose Huron-Vidal or Wong-Sandler and derivative contract; no new crate dependency without approval. |
| S9 Sibling | translated_volume_t(x: X, c: X, dc_dt: X, t: T, v: T) -> Result<T, Error> | Temperature-dependent fitted shifts need consistent volume and caloric corrections; R: Scope cuts 3, Later list. | R, V; coefficient data terms separate | O approved translated potential; X derivatives; P constant-shift limit | 4–6 + B | THERMO-4 with caller data; cut still holds: thermodynamic convention and derivatives unresolved; sketch must be revised if t is redundant. |
| S10 Sibling | phase_envelope(mix: M, z: X, start: [T; 2], work: W, points: W) -> Result<usize, Error> | Users need connected phase boundaries rather than isolated saturation points; R: Later phase envelopes; M topic. | R, M, N | O independent continuation; X equilibrium solves; P fugacity and continuity | 6–8 + B | THERMO-4; cut still holds: continuation, retrograde branches and critical termination; define flattened output and bounded point budget. |
| A1 Adjacent | ideal_enthalpy(t: T, reference_t: T, coefficients: X) -> Result<T, Error> | PH flash needs an ideal caloric reference beyond residual h; R: PH cut and THERMO-5 boundary. | R, M; correlation source/licence and data terms unresolved | O quadrature; X scipy integration; P dh/dT=cp | 3–4 + B | THERMO-5 owns correlations/data; choose correlation and reference convention; caller integration keeps this crate data-free. |
| A2 Adjacent | ln_gamma(x: X, t: T, parameters: X, out: W) -> Result<(), Error> | Excess-Gibbs mixing needs activity coefficients; R: Scope cut 4 and THERMO-7 boundary. | R, M; model source/licence and parameter terms unresolved | O excess-Gibbs derivatives; X independent model; P Gibbs-Duhem | 4–6 + B | THERMO-7 owns activity models; choose model and data terms there; no implementation here. |
| A3 Adjacent | pressure_from_bar(p_bar: T) -> Result<T, Error> | SI-only callers may hold engineering pressure units; frequent use inferred from R: SI scope and Later units. | R; no external algorithm or data | O exact unit scaling; X independent arithmetic; P round trip | 1–2 + B | Shared units crate, catalog ID unavailable in this checkout; owner assigns before work; keep EOS API SI and define overflow behavior. |

Drafts below select C1, C2, C3, S1 and S2: existing formulas, bounded scalar work and no new model/data.
They use the spec/ shape with status: proposed; fixture paths and tests are proposed destinations,
not existing files or measured tolerances. Common future acceptance: Given generated independent
O/X rows, when either precision is replayed, then its premeasured mirror bound holds; Given invalid
inputs or short buffers, when called, then documented first-argument errors occur without panics;
Given the proposed property inputs, when the named Rust test runs, then the stated identity holds.
Generator changes require a separate authorized row. No fixture number or tolerance is invented here.

The session-required worker record under docs/worker-notes/ is the sole exception to this row's
requested docs/sverif-only diff. Temporary Rust structural checks run under target/sverif-tmp/
and check the table, proposed-spec keys/routes, links, ranking, line count and changed paths.

Validation: three temporary Rust structural tests passed. Two full gate runs passed every stage
through Excel and XLL build/lint, then stopped at the Wine harness because its system runtime
directory is read-only. Local runtime overrides and shorter local temp aliases did not resolve it.
GATE GREEN was not reached; the XLL harness requires an environment with a writable Wine runtime.

Ranked implementation candidates and decisions before starting (best use/size first):
1. C1 molar_volume — [draft](proposed/molar_volume.yaml); confirm module/export scope and MIX_WORK scratch contract.
2. C2 ln_phi_phase — [draft](proposed/ln_phi_phase.yaml); confirm returned Z and output/error write policy.
3. C3 residual_properties — [draft](proposed/residual_properties.yaml); confirm [h,s,g] ordering and shared evaluation without looser bounds.
4. S1 pressure_derivatives — [draft](proposed/pressure_derivatives.yaml); confirm [dP/dT,dP/dv] order and cancellation-domain policy.
5. S2 saturation_slope — [draft](proposed/saturation_slope.yaml); confirm critical exclusion and conditioning-based acceptance.
6. C4 pressure_batch — decide index-aware errors and partial output semantics before binding design.
7. C5 bubble_temperature — choose bracket/branch semantics; authorize dew-temperature continuation separately.
8. S5 pt_flash_accelerated — choose strategy, permitted stability integration and bounded fallback contract.
9. S3 ph_flash — agree ideal/caloric references, callbacks and physical branch selection with THERMO-5.
10. S4 ps_flash — settle ideal entropy/mixing convention after the PH contract.
11. S10 phase_envelope — define output shape, point budget and critical/retrograde termination.
12. S7 rk_a — approve a provenance entry and new-family scope before reading or coding formulas.
13. S6 alpha_with_coefficients — select one alpha model and approve source/coefficient terms.
14. A1 ideal_enthalpy — assign correlation work to THERMO-5 and approve data/reference terms.
15. S8 excess_gibbs_params — choose mixing rule and THERMO-7 derivative interface.
16. A2 ln_gamma — choose THERMO-7 activity model, parameters and source terms there.
17. S9 translated_volume_t — select consistent translated potential and coefficient derivative contract.
18. A3 pressure_from_bar — owner assigns shared units catalog row and binding scope.
