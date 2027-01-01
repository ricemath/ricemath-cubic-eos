KEY_TAIL: SVERIF-FIX-R4-1-FRESH-SATURATION-STABILITY-RR
TITLE: Fresh oracle rows for Rachford-Rice, saturation and stability
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D2.1 to D2.9, D2.12 to D2.15, D4.1 to D4.3). No ignored test to turn on. tests/sverif/generated/fresh_points.tsv has no row for rachford_rice, wilson_vapor_fraction, saturation_pressure, saturation_temperature, saturation_z, bubble_pressure, dew_pressure, tangent_plane_distance and stability_test. Extend tools/sverif/fresh_points.py to emit rows for these functions in f32 and f64, with O/S agreement checked before a row is written. Add a coverage test that each fresh function has rows on both sides of each spec range and for each vector element, and a both-type test for alpha = 1 at Tc, van der Waals da/dT = 0, the m and alpha monotonic groups and the b scaling with Tc/Pc. Keep the existing bounds; type no reference value.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with mpmath installed, then tests/sverif/generated/fresh_points.tsv has rows for rachford_rice, wilson_vapor_fraction, the three pure saturation functions, bubble_pressure, dew_pressure, tangent_plane_distance and stability_test in f32 and f64.
2. Given the generated rows, when tests/sverif.rs fresh_f64 and fresh_f32 run, then every output element agrees with its reference within the unchanged fixture bound.
3. Given the fresh rows of each function, when a tests/sverif.rs coverage test reads them, then each spec range end and each vector element has at least one row in each type.
4. Given pure parameters in f32 and f64, when a tests/sverif.rs test evaluates alpha, pure_da_dt, m_factor and pure_b, then alpha = 1 at Tc, van der Waals da/dT = 0, m rises with omega, alpha falls with tr and b scales with Tc/Pc.
5. Given the new tests, when `cargo test --offline --test sverif` runs, then each test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R4-2-GO-REPLAY-AND-MALFORMED-SHAPES
TITLE: Go pure extended replay and malformed shapes in each binding
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D5.6, D5.11). No ignored test to turn on. The Go pure binding has no full f32 and f64 fixture replay of SaturationPressure, SaturationZ, SaturationTemperature, BubblePressure, DewPressure, TangentPlaneDistance and StabilityTest. Add that replay, and malformed-shape tests (wrong slice lengths, wrong kij size, bad family or phase code) in the C API, Go and Python bindings where they are not yet covered. Exclude absent or unfinished binding APIs.
Files it may change: go/ test files, capi/tests/, python/tests/.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the Go pure binding, when its tests run, then the extended saturation and stability functions replay the fixtures in f32 and f64 within the fixture bounds.
2. Given a malformed shape, when each present binding is called, then it returns its documented protocol error and does not panic.
3. Given family and phase codes, component fields and the precision choice, when they round-trip through each present binding, then they agree with the core values.
4. Given the new tests, when the gate runs them, then each test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R4-3-BINDING-DOCS-AND-TOLERANCE-AUDIT
TITLE: Binding documentation, examples and tolerance audit
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D6.1, D6.2, D6.5, D7.2). No ignored test to turn on. tests/sverif.rs public_core_docs_have_units_range_errors_and_example audits only the core functions. Add an audit test for the public items of the C header, the wasm .d.ts, the Go packages and the Python .pyi: units, valid range, reachable errors and an example for each item, or an explicit not-applicable. Add a test that reads the bound of each numeric comparison in the named spec tests and checks that none exceeds its spec or generated per-type bound and that zero references use exact-zero replay. If an audit finds a gap, mark the test #[ignore] with the finding and do not fix the documentation in this row.
Files it may change: tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each public binding item, when a tests/sverif.rs test reads its documentation, then units, valid range, errors and an example are present or marked not applicable.
2. Given an incomplete binding doc comment, when the audit reads it, then the audit reports the gap.
3. Given each numeric comparison in the spec tests, when a tests/sverif.rs test reads its tolerance, then none exceeds the spec or generated per-type bound and zero references use exact-zero replay.
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each test finishes in under 5 seconds.

## Repair evidence from CUBICEOS-SVERIF-FIX-OPEN-FINDINGS

This is an evidence ledger, not a new verification grade. The report above is historical.
No ignored test remains in `tests/sverif.rs`, `capi/tests/` or `wasm/tests/`.
The rows below distinguish repairs from validation still required; an inventory of gaps
is not proof that the documentation is complete.

| Finding / statement | Repair, evidence and remaining limit |
|---|---|
| F1, F3, F4 | repaired previously; `published_coefficients_round_once`, `root_docs_and_plan_match_module_only_exports`, `oracle_ln_phi_routes_agree_off_root`, and both `mixture_critical` tests run without ignore in `cargo test --offline --locked -j 2 --test sverif`. No grade is assigned here. |
| F2 | repaired in part by the numerical and binding tests below. The full documentation and comparison audit remains open. Historical missing-tool statements do not replace current test results. |
| D1.15 | Reason this cannot be closed in this offline repository: no authorized upstream EOS source inventory is present. `PROVENANCE.md` marks thermo, feos and Clapeyron.jl not read. No external source was fetched or inferred. The local O/S equations and numpy/scipy are not an independent upstream EOS implementation. |
| D2.1 | repaired: `pure_parameter_properties_f64/f32`, `published_coefficients_round_once`, and `fresh_f64/f32`. Constants have only four family inputs: existing replay covers every input, so a novel constant input cannot exist. Fresh samples do not establish an error bound over the entire finite domain. |
| D2.2 | repaired for sampled states: `fresh_core_vector_coverage` now requires all mixture parameters and every cross-sum element for each sampled state; `fresh_f64/f32` replay them. A complete range-end matrix for every scalar dimension remains open. |
| D2.3 | repaired for sampled states: fresh rows contain count and every returned root; `fresh_core_vector_coverage` checks every sampled root state. Both `root_transitions` tests cover ill-conditioned transitions separately. |
| D2.4 | repaired for sampled states: every ln_phi element is emitted and replayed; `fresh_core_vector_coverage`, `fresh_f64/f32` and `oracle_ln_phi_routes_agree_off_root`. No upstream implementation is claimed. |
| D2.5 | repaired for sampled states: `fresh_f64/f32` replay all three residual functions; both `low_pressure_limit` tests check the limiting behavior. A full multidimensional fresh boundary sweep remains open. |
| D2.6 | repaired for sampled states: `fresh_f64/f32`, both `low_pressure_and_volumes` and both `range_note_endpoints` tests. The cancellation near v=b is intrinsic; existing fixture bounds were retained. |
| D2.7 | repaired: fresh Rachford-Rice rows perturb the first feed amount in cases 20 through 26, preserving the original K extremes, and check the rational equation against its pole-cleared equation at 80 digits. All phase-composition elements are emitted. `fresh_f64/f32`, `fresh_extended_function_coverage`, `fresh_core_vector_coverage`. |
| D2.8 | repaired for sampled states: fresh Wilson K, log K and pressure replay in `fresh_f64/f32`; coefficient precision and both-type properties remain tested. A fresh range-end matrix for every component field remains open. |
| D2.9 | repaired for sampled states: fresh PT flash rows now include v, phase, both Z and every x/y element. `fresh_core_vector_coverage` and `fresh_f64/f32`; both `flash_classes` tests separately exercise phase classes and exhaustion. |
| D2.12 | repaired: generated Wilson vapor-fraction rows include v and every K, in both types, checked by `fresh_extended_function_coverage` and `fresh_f64/f32`. Scalar k=32 and component k=64 use the existing Wilson fixture-test bounds, with max(abs(o),1) scaling. |
| D2.13 | repaired for sampled states: all families at fresh reduced temperatures 0.37, 0.73 and 0.993; both saturation roots and the independently inverted rounded pressure are replayed. `fresh_extended_function_coverage`, `fresh_core_vector_coverage`, `fresh_f64/f32`. Equal-Gibbs references agree at 60/90 digits before writing. These are precision checks of the authorized equations, not independent published saturation data. |
| D2.14 | repaired for sampled states: all four existing mixture subsets have fresh T, pressure and every incipient composition output in both types. `fresh_core_vector_coverage`, `fresh_extended_function_coverage`, `fresh_f64/f32`. References solve coupled fugacity and normalization equations, not the Rust successive-substitution code. |
| D2.15 | repaired in part: fresh TPD and stability scalars in both types for SRK/PR and two feeds; `fresh_extended_function_coverage` and `fresh_f64/f32`. The stationary references agree at 60/90 digits with the existing 500-step cap. Fresh stability minimizer-vector bounds and every family/range endpoint remain open. |
| D4.1 | repaired: `pure_parameter_properties_f64/f32` check alpha=1 at Tc and exact van der Waals da/dT=0. |
| D4.2 | repaired: `pure_parameter_properties_f64/f32` check m increasing with omega and alpha decreasing with reduced temperature in the documented positive-m interval. No monotonicity outside that interval is asserted. |
| D4.3 | repaired: `pure_parameter_properties_f64/f32` check doubling Tc doubles b and doubling Pc halves b exactly. |
| D5.6 | repaired: `go/sverif_extended_test.go` `TestSverifExtendedF64/F32` replay pure saturation, mixture saturation and stability tables with unchanged scalar fixture bounds, including table error rows. Existing stability-vector comparisons are not newly certified. `go test -p 2 ./...` passes in go/. |
| D5.11 | repaired in part: C `witness::invalid_codes_and_kij_shape` and `malformed_shapes`; Go `TestSverifMalformedShapes`; `node tools/sverif/python_shapes.mjs` checks Python short feed/trial, malformed kij, invalid family/phase, component fields and both precisions through the built C library. Go NewMixture previously accepted invalid family codes; it now returns InvalidInputError naming family. The new Go test failed before this code repair. Complete per-entry malformed-shape and round-trip coverage remains open. |
| D6.1 | repaired audit inventory only: `binding_doc_audit_records_gaps_and_rejects_incomplete_comments` checks the reproducible declaration inventory in `binding-doc-audit.md`. Adjacent unit labels are missing from many declarations. Semantic review of shared manuals and runtime docstrings, plus type/field/constant coverage, remains open; the audit does not waive these gaps. |
| D6.2 | repaired audit inventory only: the same test detects missing range/error labels and rejects an incomplete comment. Actual per-callable documentation completion remains open. |
| D6.5 | repaired audit inventory only: the same inventory records missing adjacent examples. Execution and per-item coverage of binding examples remain open. |
| D7.2 | repaired in part: `fresh_bounds_do_not_widen_fixture_bounds` compares each fresh k against the unchanged per-type fixture ceiling. `replay_rejects_nonzero_for_zero_reference` proves exact-zero replay rejects nonzero values. A source-level audit of every numerical comparison in the spec tests remains open; these tests certify only fresh-reference bounds and the common zero rule. |

Focused validation commands: `cargo test --offline --locked -j 2 --test sverif --test replay_guard
-p ricemath-cubic-eos -p ricemath-cubic-eos-capi --test witness`; `go test -p 2 ./...` in go/;
`node tools/sverif/python_shapes.mjs`; `python3 -I tools/check_fixtures.py`;
`python3 -I tools/check_specs.py`; `ruff check --config tools/lint/ruff.toml tools/sverif`;
`GOLANGCI_LINT_CACHE="$PWD/target/golangci-sverif" sh tools/lint.sh go`.
The whole gate is reserved for the factory by the work packet; no GATE GREEN is asserted here.

Author post-check repair: repaired the 29 Pyright diagnostics in
`tools/sverif/extended_points.py` by typing loaded oracle modules as `ModuleType`
and serialized numeric values as `SupportsFloat`, following the existing loader
contract in `fresh_points.py`. Repaired the three Refurb findings with
`itemgetter(0)` and `row.copy()`. No lint exception or numerical bound changed.
Proof: `pyright tools/sverif/extended_points.py tools/sverif/fresh_points.py`
reports zero errors, warnings and informations; `refurb` on the same two files
exits 0, and `ruff check --config tools/lint/ruff.toml` on them passes.
The original files fail those checks with 29 type errors and three Refurb findings.
Focused Rust regression proof for this repair:
`mw-test --full tests/sverif.rs tests/replay_guard.rs` exits 0;
`sverif` reports 52 passed, zero failed and zero ignored (1.15 seconds).
Fixture manifest and spec checks pass as well. The full gate remains for the factory.
Regenerating with the existing artifact date through `fresh_points.generate`
produces byte-identical `tests/sverif/generated/fresh_points.tsv`; the post-check
repairs change no reference input, output or bound.
