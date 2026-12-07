KEY_TAIL: SVERIF-FIX-R3-1-MIXTURE-CRITICAL-REJECTION
TITLE: Reject mixture saturation of a pure component at its critical point
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D3.17). Turns on the ignored tests mixture_critical_f64 and mixture_critical_f32 in tests/sverif.rs. One-component bubble_pressure and dew_pressure at t = tc return Ok(pc) in f32 and f64; saturation_pressure gives NoValue for the same state. Make the mixture saturation functions give the documented NoValue rejection, as spec/mix_saturation.yaml states, and remove the two #[ignore] lines. Change no other numerical result.
Files it may change: src/fugacity.rs, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a one-component mixture at t = tc in each family, when bubble_pressure and dew_pressure are called in f32 and f64, then each returns NoValue; tests/sverif.rs mixture_critical_f64 and mixture_critical_f32 prove this without #[ignore].
2. Given the existing mixture saturation fixtures, when tests/mix_saturation.rs runs, then every replay passes with unchanged bounds.
3. Given the head, when `cargo test --offline --test sverif` runs, then no test is ignored and all pass.
KEY_TAIL: SVERIF-FIX-R3-2-FRESH-SATURATION-STABILITY
TITLE: Fresh oracle points for saturation, stability and Rachford-Rice
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D2.1 to D2.15, D4.1 to D4.3, D4.8). No ignored test to turn on. CUBICEOS-SVERIF-FIX-R2-1 added fresh rows only for wilson_flash. Extend tools/sverif/fresh_points.py to emit fresh rows, O/S agreement checked before a row is written, for rachford_rice, wilson_vapor_fraction, the four Wilson saturation functions, saturation_pressure, saturation_temperature, saturation_z, bubble_pressure, dew_pressure, tangent_plane_distance, stability_test and mixture_d2a_dt2, and for every vector element of z_roots, ln_phi and mixture_params, in both types. Add decreasing-pressure rows for ln_phi and the three residual quantities. Keep the existing bounds; type no reference value.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with mpmath installed, then tests/sverif/generated/fresh_points.tsv has rows for all 37 spec functions except omega_a and omega_b, in f32 and f64.
2. Given the generated rows, when tests/sverif.rs fresh_f64 and fresh_f32 run, then every output element agrees with its reference within the unchanged fixture bound.
3. Given the generated inputs, when tests/sverif.rs lists them, then each spec range end and each regime side of each function has at least one row.
4. Given decreasing pressures on a vapor branch, when ln_phi, residual_enthalpy, residual_entropy and residual_gibbs are evaluated, then they tend to zero; a tests/sverif.rs test proves this in both types.
5. Given the new tests, when `cargo test --offline --test sverif` runs, then each test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R3-3-ROOT-AND-THRESHOLD-MATRIX
TITLE: Root transitions, f32 limits and stability thresholds
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D3.1, D3.10, D3.11, D3.13, D3.14, D3.18, D3.20 to D3.22). No ignored test to turn on. Add both-type tests for subnormal and largest finite inputs in each position, root discriminant transitions and Gibbs ties, low pressure and 1.0001b, 2b and 100b volumes, flash phase classes and 500-step exhaustion, f32 overflow and underflow, Wilson saturation degeneracy, stability convergence and trivial thresholds, and each range_note endpoint with its neighbor. If a test shows wrong code, mark it #[ignore] with the finding and do not fix src/.
Files it may change: tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each scalar input position, when subnormal and largest finite values are passed, then the documented result or error occurs in f32 and f64.
2. Given a root discriminant transition and a Gibbs tie, when approached from both sides, then root count and phase follow G8 and a tie chooses the first root.
3. Given stability and flash inputs near their thresholds, when evaluated, then the 500-step limit, log thresholds and trivial threshold follow the spec.
4. Given each spec range_note endpoint and its adjacent representable input, when evaluated, then the documented acceptance or error holds.
5. Given the new tests, when `cargo test --offline --test sverif` runs, then each test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R3-4-BINDING-SURFACE-AND-DOCS
TITLE: Wasm raw surface, Go pure replay and documentation audit
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D5.3, D5.5, D5.6, D5.11, D6.1, D6.2, D6.5, D7.2). No ignored test to turn on. Add tests for each raw wasm export and the CubicEosError mapping of every status, a Go pure replay of the extended saturation and stability functions in f32 and f64, malformed-shape calls in each binding not yet covered, and a test that checks units, ranges, errors and an example for each public item and that no comparison exceeds its spec bound. Exclude absent or unfinished binding APIs.
Files it may change: wasm/tests/, go/ test files, capi/tests/, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each raw wasm export, when a Node script in wasm/tests/ calls it, then its result agrees with the public protocol, and each status maps to CubicEosError with code, input and reason.
2. Given the Go pure binding, when its tests run, then the extended saturation and stability functions replay the fixtures in f32 and f64.
3. Given a malformed shape, when each present binding is called, then it returns its documented protocol error.
4. Given each public core item, when a tests/sverif.rs test reads its documentation, then units, valid range, errors and an example are present.
