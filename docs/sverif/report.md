| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | Core replay_f32/replay_f64 tests compile the scope signatures; src/lib.rs exports. |
| D1.2 | yes | Core replay_f32/replay_f64 tests compile the scope signatures; src/lib.rs exports. |
| D1.3 | yes | Core replay_f32/replay_f64 tests compile the scope signatures; src/lib.rs exports. |
| D1.4 | yes | Core replay_f32/replay_f64 tests compile the scope signatures; src/lib.rs exports. |
| D1.5 | yes | Core replay_f32/replay_f64 tests compile the scope signatures; src/lib.rs exports. |
| D1.6 | yes | Core replay_f32/replay_f64 tests compile the scope signatures; src/lib.rs exports. |
| D1.7 | yes | Core replay_f32/replay_f64 tests compile the scope signatures; src/lib.rs exports. |
| D1.8 | yes | Spec module paths are mixing, wilson or fugacity; corresponding tests compile both types. |
| D1.9 | yes | Spec module paths are mixing, wilson or fugacity; corresponding tests compile both types. |
| D1.10 | yes | Spec module paths are mixing, wilson or fugacity; corresponding tests compile both types. |
| D1.11 | yes | Spec module paths are mixing, wilson or fugacity; corresponding tests compile both types. |
| D1.12 | yes | Spec module paths are mixing, wilson or fugacity; corresponding tests compile both types. |
| D1.13 | yes | Spec module paths are mixing, wilson or fugacity; corresponding tests compile both types. |
| D1.14 | yes | Recheck 2: CUBICEOS-SVERIF-FIX-R2-4 classifies the extended functions as module-only exports in the src/lib.rs root docs; tests/sverif.rs root_docs_and_plan_match_module_only_exports and extension_functions_by_module_path pass. |
| D1.15 | SKIPPED | F2 source-access limit: PROVENANCE.md marks thermo, feos and Clapeyron.jl not read. python3 -I tools/sverif/fresh_points.py --upstream-src docs/sources exits 2 with the explicit authorization rejection; no upstream inventory is asserted. This cannot be closed using an unauthorized source. |
| D1.16 | yes | Recheck 2: F3 closed. PLAN.md scope cuts no longer defer stability or saturation; tests/sverif.rs root_docs_and_plan_match_module_only_exports passes. |
| D1.17 | yes | python3 -I tools/check_specs.py: 21 specs, 59 functions, 97 implemented, all consistent (recheck 5). |
| D1.18 | yes | Recheck 5: cargo check --offline --locked -j 2 --no-default-features exits 0. Dependencies are libm and the owner-authorized num_core; src/lib.rs selects no_std and forbids unsafe without simd. Accuracy claims in PLAN.md are explicitly fixture-limited. |
| D2.1 | no | F2: fresh_f64/f32 and pure_parameter_properties_f64/f32 pass. Constants have four family inputs, exhaustively replayed rather than novel. Fresh scalar sampling still lacks a complete range-end matrix for every component field. |
| D2.2 | no | F2: fresh_f64/f32 and fresh_core_vector_coverage pass: 31 mixture_params rows per type include all sampled scalar/cross-sum outputs. Full fresh coverage of each scalar range end remains unproved. |
| D2.3 | no | F2: fresh_f64/f32, fresh_core_vector_coverage and root_transitions_f64/f32 pass; 10 z_roots and 5 z_phase rows per type. Sampled root counts/elements are complete; full fresh range-end coverage remains unproved. |
| D2.4 | no | F2: fresh_f64/f32, fresh_core_vector_coverage and oracle_ln_phi_routes_agree_off_root pass; 15 ln_phi rows per type cover every sampled vector element. Full fresh range-end coverage remains unproved. |
| D2.5 | no | F2: fresh_f64/f32 and low_pressure_limit_f64/f32 pass; 6 rows per residual function per type. A complete fresh multidimensional boundary sweep remains absent. |
| D2.6 | no | F2: fresh_f64/f32, low_pressure_and_volumes_f64/f32 and range_note_endpoints_f64/f32 pass. Fresh pressure/volume/shift references are sampled, not a complete per-scalar range-end matrix. |
| D2.7 | yes | Recheck 5: fresh_f64/f32, fresh_extended_function_coverage and fresh_core_vector_coverage pass: 7 fresh rachford_rice rows (cases 20..26, preserved K extremes) and 50 phase_compositions rows per type, including every sampled x/y element. |
| D2.8 | no | F2: fresh_f64/f32 pass for Wilson K/log K/pressure, 6 rows each per type; a fresh range-end matrix for each component field remains absent. |
| D2.9 | no | F2: fresh_f64/f32, fresh_core_vector_coverage and flash_classes_f64/f32 pass: 64 fresh PT-flash rows per type include v, phase, both Z and all sampled x/y. Full fresh scalar range-end coverage remains unproved. |
| D2.10 | yes | Recheck 3: CUBICEOS-SVERIF-FIX-R3-2 adds 96 O/S-checked mixture_d2a_dt2 rows per type to tests/sverif/generated/fresh_points.tsv; tests/sverif.rs fresh_f64, fresh_f32 and fresh_saturation_and_d2a_coverage (both sides of 150..600 K) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D2.11 | yes | Recheck 3: CUBICEOS-SVERIF-FIX-R3-2 adds 12 O/S-checked rows per type for each of the four Wilson saturation functions; fresh_f64, fresh_f32 and fresh_saturation_and_d2a_coverage (both sides of 200..450 K and 2e4..5e6 Pa) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D2.12 | yes | Recheck 5: fresh_f64/f32, fresh_wilson_flash_coverage and fresh_extended_function_coverage pass: 212 wilson_flash and 84 wilson_vapor_fraction rows per type; v and sampled K/x/y outputs replay within unchanged fixture bounds. |
| D2.13 | no | F2: fresh_f64/f32, fresh_extended_function_coverage and fresh_core_vector_coverage pass: all four families at reduced T 0.37, 0.73, 0.993; pressure/inverse and both Z replay. Full fresh component-field range-end coverage remains absent. |
| D2.14 | no | F2: fresh_f64/f32 and fresh_core_vector_coverage pass: 13 rows each for bubble/dew per type, all sampled incipient elements. Generator mixture_rows selects SRK/PR only; all-family fresh coverage and complete range ends remain open. |
| D2.15 | no | F2: fresh_f64/f32 and fresh_extended_function_coverage pass: 4 fresh scalar rows each for TPD/stability per type, SRK/PR only. Fresh stability trial-vector outputs, other families and a complete range-end matrix remain absent. |
| D2.16 | yes | formulas.py omegas_s solves critical conditions at 80 digits; tests/fixtures.rs the_constants_replay; exact R_TEXT and GAS_CONSTANT agree. |
| D2.17 | yes | Fresh ln_phi changes T while retaining Z; generator calls ln_phi_o and Helmholtz derivative ln_phi_s directly at 80 digits, rejects relative disagreement above 1e-40. |
| D2.18 | yes | gen_fixtures.value_row rejects O/S disagreement; X dropped above 1e-9 relative; SVERIF preserves this and does not widen fixture bounds. |
| D3.1 | yes | Recheck 3: CUBICEOS-SVERIF-FIX-R3-3 tests/sverif.rs extreme_scalar_inputs_f32/_f64 (subnormal and largest finite in each scalar position) and f32_overflow_and_underflow, with special_values_and_order_f32/_f64 and the R2-2 element matrices, pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.2 | yes | Recheck 2: tests/sverif.rs mixture_new_matrix, mixture_function_matrix (bad_fraction_first, bad_scalar_order) and pure_saturation_matrix, f32 and f64, pass: paired bad inputs give the first error in signature order. |
| D3.3 | yes | Recheck: tests/sverif.rs special_values_and_order_f32 and _f64 accept omega -1 and 3 and reject next_down(-1), next_up(3), NaN and both infinities for m_factor, alpha and pure_b in all four families; omega_endpoints_and_neighbors covers f64. |
| D3.4 | yes | eos::tests::pr78_switches_above_0_491 and fixture m_factor/alpha replays exercise switch; coefficient-rounding violation separately F1. |
| D3.5 | yes | tests/mutants_2_eos_residual.rs alpha_rejects_root_factor_exactly_zero plus eos input_checks exercise accepted/rejected root factors. |
| D3.6 | yes | tests/mixing.rs replays and src/mixing.rs input_checks/kij_rules cover invalid fractions/matrices and composition_scale_and_sum checks normalization. |
| D3.7 | yes | tests/mixing.rs replays and src/mixing.rs input_checks/kij_rules cover invalid fractions/matrices and composition_scale_and_sum checks normalization. |
| D3.8 | yes | Recheck 2: tests/sverif.rs mixture_function_matrix_f32/_f64 (slice_lengths) pass: short slices give the documented error, exact and longer slices give equal outputs. |
| D3.9 | yes | tests/roots.rs replays A/B grid, ideal_gas_root, cubic_residual_and_order and small_liquid_roots_f32; fixtures explicitly exclude near ties. |
| D3.10 | yes | Recheck 3: tests/sverif.rs root_transitions_f32/_f64 (discriminant transitions bisected from both sides, G8 phase choice, Gibbs tie) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.11 | yes | Recheck 3: tests/sverif.rs low_pressure_and_volumes_f32/_f64 (low pressure and 1.0001b, 2b, 100b volumes) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.12 | yes | tests/rachford_rice.rs replays, reciprocal_k_and_negative_flash, invalid_inputs_and_precedence; mutants_1 binary_both_poles checks both sides. |
| D3.13 | yes | Recheck 3: tests/sverif.rs flash_classes_f32/_f64 (flash phase classes and 500-step exhaustion) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.14 | yes | Recheck 3: tests/sverif.rs f32_overflow_and_underflow and extreme_scalar_inputs_f32/_f64 pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.15 | yes | Public witnesses: eos input_checks InvalidInput; stability pure_and_zero_support NoValue; stability convergence_limit NoConvergence. |
| D3.16 | yes | Recheck 2: tests/sverif.rs pure_critical_f32/_f64 pass: pure saturation at the critical limit gives NoValue in both types. |
| D3.17 | yes | Recheck 3: finding closed. CUBICEOS-SVERIF-FIX-R3-1 changes src/fugacity.rs; tests/sverif.rs mixture_critical_f64 and mixture_critical_f32 have no #[ignore] and pass in `cargo test --offline --test sverif` (44 passed, 0 ignored): one-component bubble_pressure and dew_pressure at t = tc give NoValue. |
| D3.18 | yes | Recheck 3: tests/sverif.rs wilson_saturation_degeneracy_f32/_f64 (zero fractions ignored, empty x/y named, omega=-1 degeneracy NoValue) and range_note_endpoints_f32/_f64 pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.19 | yes | tests/mix_saturation.rs, wilson_saturation.rs, stability.rs and wilson_flash.rs replays/errors/properties; stability convergence_limit forces 500-step exhaustion; mixing_d2a derivative/work tests. |
| D3.20 | yes | Recheck 3: tests/sverif.rs stability_thresholds_f32/_f64 (500-step limit, log and trivial thresholds) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.21 | yes | Recheck 3: tests/sverif.rs stability_thresholds_f32/_f64 and flash_classes_f32/_f64 pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D3.22 | yes | Recheck 3: tests/sverif.rs range_note_endpoints_f32/_f64 (each range_note endpoint and its adjacent representable input) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D4.1 | yes | Recheck 5: pure_parameter_properties_f64/f32 pass for all four families: alpha=1 at Tc and exact van der Waals da/dT=0. Existing eos property tests cover van der Waals alpha. |
| D4.2 | yes | Recheck 5: pure_parameter_properties_f64/f32 pass: increasing m with omega and decreasing alpha with reduced T on the positive-m interval, in each nonconstant family; constant van der Waals is excluded from strict monotonicity. |
| D4.3 | yes | Recheck 5: pure_parameter_properties_f64/f32 pass for all families: doubling Tc doubles b, doubling Pc halves b, exactly. |
| D4.4 | yes | Recheck 2: tests/sverif.rs permutation_and_split_f32/_f64 pass: reversed component order with kij and a component split in two equal parts give equal mixture results within the existing bounds. |
| D4.5 | yes | tests/mixing_d2a.rs independent derivatives and vdW zero; thermo_identities differentials checks first and second temperature derivatives. |
| D4.6 | yes | tests/thermo_identities.rs algebra: polynomial backward error, root choices, weighted fugacity and g=h-Ts in both precisions. |
| D4.7 | yes | tests/thermo_identities.rs algebra: polynomial backward error, root choices, weighted fugacity and g=h-Ts in both precisions. |
| D4.8 | yes | Recheck 3: tests/sverif.rs low_pressure_limit_f32/_f64 (decreasing pressures on a vapor branch: ln_phi and the three residual quantities tend to zero) pass in `cargo test --offline --test sverif` (44 passed, 0 ignored). |
| D4.9 | yes | tests/volume.rs pressure round trip, translated_volume_zero_and_uniform_shift and shift identity; thermo_identities tests. |
| D4.10 | yes | tests/rachford_rice.rs material_balance_and_phase_sums and reciprocal_k_and_negative_flash, plus thermo_identities balance. |
| D4.11 | yes | tests/rachford_rice.rs material_balance_and_phase_sums and reciprocal_k_and_negative_flash, plus thermo_identities balance. |
| D4.12 | yes | tests/wilson.rs K/log/pressure identities and monotonic replay groups; exponent zero at Tc unit test. |
| D4.13 | yes | tests/wilson_saturation.rs inverse/pure/normalized identities; tests/wilson_flash.rs endpoint/pressure/composition properties. |
| D4.14 | yes | tests/wilson_saturation.rs inverse/pure/normalized identities; tests/wilson_flash.rs endpoint/pressure/composition properties. |
| D4.15 | yes | tests/flash.rs equilibrium_balance_and_scale checks phase sums, fugacity equality and feed conservation. |
| D4.16 | yes | tests/pure_saturation.rs equilibrium_f64/f32; mix_saturation equilibrium/pure helpers; stability pure_and_zero_support and split_feed. |
| D4.17 | yes | tests/pure_saturation.rs equilibrium_f64/f32; mix_saturation equilibrium/pure helpers; stability pure_and_zero_support and split_feed. |
| D4.18 | yes | tests/pure_saturation.rs equilibrium_f64/f32; mix_saturation equilibrium/pure helpers; stability pure_and_zero_support and split_feed. |
| D5.1 | yes | Capi replay has core/extended dispatch; details and smoke check both types; gate links declared symbols and C smoke passes 304 checks. Rust comparison is ABI evidence; numerical correctness uses the core oracle tests. |
| D5.2 | yes | Recheck 2: capi/tests/witness.rs no_convergence_detail_end_to_end, panic_and_unknown_kinds and malformed_shapes pass in the gate. |
| D5.3 | yes | Recheck 3: CUBICEOS-SVERIF-FIX-R3-4 wasm/tests/raw.mjs calls the ten raw rm_cubiceos_wasm_ exports directly and replays every fixture row through call and call_f32; tools/gate.sh runs it and the gate ends GATE GREEN. |
| D5.4 | yes | Recheck 2: wasm/tests/methods.mjs calls the JavaScript convenience methods with fixture inputs and compares them with dispatch; the gate runs it and it passes. |
| D5.5 | yes | Recheck 3: wasm/tests/raw.mjs maps each status through rm_cubiceos_wasm_status_name to CubicEosError with status, code, input and reason; tools/gate.sh runs it and the gate ends GATE GREEN. |
| D5.6 | yes | Recheck 5: go test -p 2 ./... passes. go/sverif_extended_test.go TestSverifExtendedF64/F32 replay all seven extended saturation/stability functions, including fixture error rows, under unchanged scalar fixture bounds. |
| D5.7 | yes | Recheck 2: go/cgo TestAgreement now calls stabilityAgreement (TangentPlaneDistance and StabilityTest) for f64 and f32; go/cgo/witness_test.go passes in the gate. |
| D5.8 | yes | Recheck 2: go/cgo/witness_test.go TestStabilityNoConvergence returns the public NoConvergence error; capi witness and python/tests/test_shapes.py test_no_convergence_detail pass in the gate. |
| D5.9 | yes | python test_replay SPEC inventories all 37 calls and both precisions; test_every_function_covered guards omissions; test_error_details maps all six kinds using synthetic details (not forced panics). |
| D5.10 | yes | python test_replay SPEC inventories all 37 calls and both precisions; test_every_function_covered guards omissions; test_error_details maps all six kinds using synthetic details (not forced panics). |
| D5.11 | no | F2: C witness tests (4 passed), Go TestSverifMalformedShapes and node tools/sverif/python_shapes.mjs target/debug/libricemath_cubic_eos_capi.so pass. Round-trip/malformed-shape coverage is partial: Go witness uses f64, C added code/kij cases use f64, and no exhaustive every-binding/both-precision matrix is checked. |
| D5.12 | yes | C, wasm, Go pure/cgo and Python ctypes present. Absent pyo3/SIMD excluded from findings per owner scope; no absent future binding is graded. |
| D6.1 | no | F2: binding_doc_audit_records_gaps_and_rejects_incomplete_comments and python3 -I tools/sverif/binding_docs.py pass. binding-doc-audit.md records missing adjacent unit labels; shared-document links and noncallable items lack semantic audit. |
| D6.2 | no | F2: the binding documentation inventory is current and its incomplete-comment witness passes. Missing range/error labels remain recorded; lexical inventory does not prove each callable documents normalization, sizes and output meaning. |
| D6.3 | yes | 15 specs use recalled formulas, locator missing, read none; PROVENANCE.md declares sources not read. No invented citation locator found. |
| D6.4 | yes | Recheck: F1 closed. src/eos.rs and src/wilson.rs module docs state the D45 rule (published coefficient formulas in f64, rounded once to T); tests/sverif.rs published_coefficients_round_once runs without ignore and passes. |
| D6.5 | no | F2: current binding-doc-audit.md records missing adjacent examples. The audit does not execute examples or track example use of every public item; a complete per-item execution matrix remains open. |
| D6.6 | yes | Recheck 2: F3 closed. PLAN.md scope cuts and src/lib.rs root docs agree with the module exports; tests/sverif.rs root_docs_and_plan_match_module_only_exports passes. |
| D6.7 | yes | Recheck 5: cargo check --offline --locked -j 2 --no-default-features exits 0. Dependencies are libm and the owner-authorized num_core; src/lib.rs selects no_std and forbids unsafe without simd. Accuracy claims in PLAN.md are explicitly fixture-limited. |
| D7.1 | yes | Recheck: F4 closed. tools/oracle/formulas.py vector_cached passes (t,p) as one tuple; tests/sverif.rs oracle_ln_phi_routes_agree_off_root ran routes O and S with mpmath installed (no SKIPPED line): 4 fixture rows bit-equal on the root, relative O/S difference at most 1e-40 on and off the root. References do not call Rust. |
| D7.2 | no | F2: fresh_bounds_do_not_widen_fixture_bounds and replay_rejects_nonzero_for_zero_reference pass. This checks fresh per-function fixture ceilings and exact-zero rejection, not every numeric comparison in every spec test or row-specific scale. |
| D7.3 | yes | tests/replay_guard.rs deliberately wrong values/errors/directions fail; module replays and property tests use actual Rust results. Binding bit replay proves adapter consistency only. |
| D7.4 | yes | Recheck 5: mw-test --full tests/sverif.rs tests/replay_guard.rs exits 0; sverif has 52 passed, 0 failed, 0 ignored in 1.01 s after documentation/test updates. oracle_ln_phi_routes_agree_off_root executes with installed mpmath; no missing-reference skip. |
| D7.5 | yes | Recheck 5 focused sverif suite takes 1.10 s; C witness suite 0.03 s and Go package 1.892 s. No service access, board reads or Petri changes. |
| D7.6 | yes | dod.md unchanged: 102 unique statements, 114 lines, dated base header; mandatory worker record acknowledged. |
| D7.7 | SKIPPED | Current-head full gate is reserved for the factory by this work packet. It was not run in this session; earlier GATE GREEN claims are historical, not evidence for this head. Focused command results are recorded below. |

F1 — D — closed. Recheck 5 reruns `published_coefficients_round_once` successfully, without ignore: all SRK/PR/PR78 f32 polynomial samples and the Wilson factor follow the documented f64 evaluation and single rounding rule. This closes the precision defect; it does not authenticate recalled coefficients against an unread paper.

F2 — B — open. Fresh references now cover 35 nonconstant functions, with 787 rows per type, and all sampled core vector elements. The table retains `no` for unproved complete boundary/family coverage, stability output vectors, the full malformed-binding matrix, semantic binding documentation/examples, and an audit of every numeric comparison. D1.15 is a source-access limit: no authorized upstream EOS inventory is present, and the upstream-source command explicitly rejects it. It cannot be closed using sources that the provenance rules do not permit. That limit retains B. D7.7 awaits the factory gate; no present-head GATE GREEN is asserted. Historical missing public-api/LLVM/Wine prerequisites are not current findings or correctness evidence; the current checks neither require nor certify those tools.

F3 — B — closed. Recheck 5 reruns `root_docs_and_plan_match_module_only_exports` and `extension_functions_by_module_path` successfully: the verified extension functions are documented and callable at their module paths. This confirms the earlier scope-documentation repair within the fixed checklist, rather than changing the plan.

F4 — B — closed. Recheck 5 reruns `oracle_ln_phi_routes_agree_off_root` with `python3 -I` and installed mpmath, without a SKIPPED result. Four stored on-root ln_phi values are bit-equal and the O/S relative discrepancy is at most 1e-40 on and off the root. The tuple wrapper executes successfully.

## Recheck 5 evidence

Checked base: `f23958a1e908b3f68d59b01f14bbfb65ca738fb8`, 2026-12-31. The definition of done is unchanged. Earlier rechecks are historical; this table supersedes their status claims. No implementation code, fixture value, numerical bound or source authorization was changed.

The installed reference packages import with `python3 -I`: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3. These differ from the artifact header versions; regeneration is checked separately below rather than assuming equivalence. No interpreter fallback was needed.

| Command | Observed result |
|---|---|
| `mw-test --full tests/sverif.rs tests/replay_guard.rs` | Exit 0; final rerun: sverif 52 passed, zero failed/ignored, 1.01 s after report and ledger updates. Includes F1/F3/F4 witnesses, fresh replays, vector coverage, pure properties, binding gap detection and bound guards. |
| `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-cubic-eos-capi --test witness` | Exit 0; 4 passed, zero failed/ignored, 0.03 s. |
| `nice -n 10 go test -p 2 ./...` in `go/` | Exit 0; pure package passes in 1.892 s. This command does not enable the cgo test tag. |
| `node tools/sverif/python_shapes.mjs target/debug/libricemath_cubic_eos_capi.so` | Exit 0; Python malformed shapes and codes: both precisions passed, using the freshly built debug C library. |
| `python3 -I tools/check_fixtures.py` | Exit 0; 7 files match MANIFEST. |
| `python3 -I tools/check_specs.py` | Exit 0; 21 specs, 59 functions, 97 implemented, all consistent. |
| `python3 -I tools/check_basics.py` | Exit 0; basics: ok. |
| `python3 -I tools/sverif/binding_docs.py` | Exit 0; declaration inventory matches; gaps are recorded, not waived. |
| `python3 -I tools/sverif/fresh_points.py --upstream-src docs/sources` | Expected exit 2; PROVENANCE.md authorizes no external EOS source code. No source is read. |

The fresh generator was rerun without writing any reference file, using the installed
reference versions. All 1,574 numerical rows and the non-version header lines
were byte-identical; only the date/version header was excluded. This reruns
its high-precision agreement assertions without consulting the crate. Reproduce
that check from the repository root with:

```sh
python3 -I - <<'PY'
import runpy
from pathlib import Path
from unittest.mock import patch
s = runpy.run_path('tools/sverif/fresh_points.py')
g = s['load']('gen_fixtures')
for name in ('gen_mix_saturation', 'gen_mixing_d2a', 'gen_pure_saturation',
             'gen_stability', 'gen_wilson_flash', 'gen_wilson_saturation'):
    s['load'](name)
p = Path('tests/sverif/generated/fresh_points.tsv').resolve()
original = p.read_text()
def check(path, text, *args, **kwargs):
    assert path.resolve() == p
    assert text.splitlines()[1:] == original.splitlines()[1:]
    print('Fresh regeneration: 1574 numerical rows byte-identical; header versions excluded')
    return len(text)
with patch.object(Path, 'write_text', check):
    s['generate'](g, '2026-12-31')
PY
```

Additional focused checks: `mw-test --full tests/eos.rs` exits 0 (6 passed,
0 failed/ignored, 0.16 s); `cargo check --offline --locked -j 2
--no-default-features` exits 0. The current-ledger regression test checks exact
set equality and absence of duplicate open rows, replacing its historical
minimum-row count, and derives the final grade from the open findings.

Final focused lint and structure checks also exit 0: `cargo clippy --offline --locked -j 2 -p ricemath-cubic-eos --test sverif -- -D warnings`, `cargo fmt --all -- --check`, `git diff --check`, and `python3 -I tools/parts.py --check`. The report has 102 statements: 84 yes, 16 no, 2 SKIPPED.

The lowest grade of the open findings is B (F2). Source limits remain explicit; passing sampled checks do not prove an untested boundary or documentation claim.

SVERIF: B 2026-12-31 f23958a1e908b3f68d59b01f14bbfb65ca738fb8
