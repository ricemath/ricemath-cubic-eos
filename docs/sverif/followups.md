# Open verification follow-ups

Recheck 5, 2026-12-31, base `f23958a1e908b3f68d59b01f14bbfb65ca738fb8`.
Grade B remains because F2 is open. No implementation repair is made by this recheck.
The definition of done remains unchanged.

1. **Fresh coverage (D2.1–D2.6, D2.8–D2.9, D2.13–D2.15).**
   Given the spec ranges and the fresh generator, when coverage is extended,
   then both types cover each applicable scalar range end, every returned
   element and all four families, or explicitly record mathematical exclusions.
   Prove it with `tests/sverif.rs` fresh replay and coverage tests. In particular,
   mixture saturation currently samples SRK/PR; stability samples SRK/PR and
   omits fresh stationary trial-vector outputs. Existing bounds must not widen.
   Constants have only four family inputs; exhaustive existing replay is the
   applicable check, since novel family inputs do not exist.
2. **Binding matrix (D5.11).** Given all five checklist bindings and both
   precisions, when code/field/version and malformed-shape tests execute,
   then each documented protocol error and round trip has named coverage.
   Existing C witness, Go malformed-shape and Python shape checks pass, but
   their presence is not a complete cross-binding matrix. Prove remaining
   cases in the bindings' existing test language and files, without Python tests.
3. **Binding documentation and examples (D6.1, D6.2, D6.5).** Given each
   public item, when shared manuals, adjacent comments and executed examples
   are checked, then units, valid ranges, normalization, slice sizes, output
   meaning and reachable errors are accurate, and a successful example uses it.
   `binding-doc-audit.md` is a current lexical inventory of callable gaps;
   it neither resolves shared links nor inventories fields/types/constants nor
   executes examples. Prove completeness through `tests/sverif.rs` and the
   existing language example checks; an inventory passing is not completion.
4. **Comparison audit (D7.2).** Given every numeric comparison in the spec
   tests, when its tolerance and scale are checked, then it does not exceed
   the applicable per-type bound, and exact-zero references reject nonzero
   results. Prove it in `tests/sverif.rs`. Current guards check fresh function
   ceilings and zero replay only; a source-level audit remains open.
5. **Source-access limit (D1.15, F2 B).** No authorized upstream EOS
   inventory is present. `PROVENANCE.md` records thermo, feos and Clapeyron.jl
   as not read, and the upstream-source option rejects access. This cannot be
   closed using a source the repository rules do not permit. Keep SKIPPED and
   grade B unless an owner-authorized, licence-compatible source becomes
   available. Do not fetch or infer an upstream inventory in this offline task.
6. **Factory validation (D7.7).** Given this head, when the factory runs
   `tools/gate.sh`, then it exits zero and ends `GATE GREEN`. This session is
   expressly limited to focused tests. Current-head gate execution remains open;
   earlier gate claims are historical evidence only.

All new checks must finish in under one minute, use indexed/task-scoped reads
if applicable, and preserve the Petri net. No source, numerical bound, fixture
or implementation is changed to make a verification check pass.

## Repair evidence from CUBICEOS-SVERIF-FIX-OPEN-FINDINGS

This is the current open-statement ledger. Each `no`/`SKIPPED` report row occurs
exactly once below. Closed statement evidence is in the report table.

| Finding / statement | Evidence and remaining limit |
|---|---|
| F1 | Closed: published_coefficients_round_once passes without ignore. |
| F2 | B remains open for the coverage, documentation, comparison and source limits below. |
| F3 | Closed: root_docs_and_plan_match_module_only_exports and extension_functions_by_module_path pass. |
| F4 | Closed: oracle_ln_phi_routes_agree_off_root runs with mpmath and passes without SKIPPED. |
| D1.15 | F2 source-access limit: PROVENANCE.md marks thermo, feos and Clapeyron.jl not read. python3 -I tools/sverif/fresh_points.py --upstream-src docs/sources exits 2 with the explicit authorization rejection; no upstream inventory is asserted. This cannot be closed using an unauthorized source. |
| D2.1 | F2: fresh_f64/f32 and pure_parameter_properties_f64/f32 pass. Constants have four family inputs, exhaustively replayed rather than novel. Fresh scalar sampling still lacks a complete range-end matrix for every component field. |
| D2.2 | F2: fresh_f64/f32 and fresh_core_vector_coverage pass: 31 mixture_params rows per type include all sampled scalar/cross-sum outputs. Full fresh coverage of each scalar range end remains unproved. |
| D2.3 | F2: fresh_f64/f32, fresh_core_vector_coverage and root_transitions_f64/f32 pass; 10 z_roots and 5 z_phase rows per type. Sampled root counts/elements are complete; full fresh range-end coverage remains unproved. |
| D2.4 | F2: fresh_f64/f32, fresh_core_vector_coverage and oracle_ln_phi_routes_agree_off_root pass; 15 ln_phi rows per type cover every sampled vector element. Full fresh range-end coverage remains unproved. |
| D2.5 | F2: fresh_f64/f32 and low_pressure_limit_f64/f32 pass; 6 rows per residual function per type. A complete fresh multidimensional boundary sweep remains absent. |
| D2.6 | F2: fresh_f64/f32, low_pressure_and_volumes_f64/f32 and range_note_endpoints_f64/f32 pass. Fresh pressure/volume/shift references are sampled, not a complete per-scalar range-end matrix. |
| D2.8 | F2: fresh_f64/f32 pass for Wilson K/log K/pressure, 6 rows each per type; a fresh range-end matrix for each component field remains absent. |
| D2.9 | F2: fresh_f64/f32, fresh_core_vector_coverage and flash_classes_f64/f32 pass: 64 fresh PT-flash rows per type include v, phase, both Z and all sampled x/y. Full fresh scalar range-end coverage remains unproved. |
| D2.13 | F2: fresh_f64/f32, fresh_extended_function_coverage and fresh_core_vector_coverage pass: all four families at reduced T 0.37, 0.73, 0.993; pressure/inverse and both Z replay. Full fresh component-field range-end coverage remains absent. |
| D2.14 | F2: fresh_f64/f32 and fresh_core_vector_coverage pass: 13 rows each for bubble/dew per type, all sampled incipient elements. Generator mixture_rows selects SRK/PR only; all-family fresh coverage and complete range ends remain open. |
| D2.15 | F2: fresh_f64/f32 and fresh_extended_function_coverage pass: 4 fresh scalar rows each for TPD/stability per type, SRK/PR only. Fresh stability trial-vector outputs, other families and a complete range-end matrix remain absent. |
| D5.11 | F2: C witness tests (4 passed), Go TestSverifMalformedShapes and node tools/sverif/python_shapes.mjs target/debug/libricemath_cubic_eos_capi.so pass. Round-trip/malformed-shape coverage is partial: Go witness uses f64, C added code/kij cases use f64, and no exhaustive every-binding/both-precision matrix is checked. |
| D6.1 | F2: binding_doc_audit_records_gaps_and_rejects_incomplete_comments and python3 -I tools/sverif/binding_docs.py pass. binding-doc-audit.md records missing adjacent unit labels; shared-document links and noncallable items lack semantic audit. |
| D6.2 | F2: the binding documentation inventory is current and its incomplete-comment witness passes. Missing range/error labels remain recorded; lexical inventory does not prove each callable documents normalization, sizes and output meaning. |
| D6.5 | F2: current binding-doc-audit.md records missing adjacent examples. The audit does not execute examples or track example use of every public item; a complete per-item execution matrix remains open. |
| D7.2 | F2: fresh_bounds_do_not_widen_fixture_bounds and replay_rejects_nonzero_for_zero_reference pass. This checks fresh per-function fixture ceilings and exact-zero rejection, not every numeric comparison in every spec test or row-specific scale. |
| D7.7 | Current-head full gate is reserved for the factory by this work packet. It was not run in this session; earlier GATE GREEN claims are historical, not evidence for this head. Focused command results are recorded below. |
