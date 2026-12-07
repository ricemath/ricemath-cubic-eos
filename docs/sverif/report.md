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
| D1.14 | no | src/lib.rs: Float/Error/VERSION support; all 37 functions classified by 15 implemented specs; later APIs are module exports. F2: additional scratch constants and support methods need a complete item inventory. |
| D1.15 | SKIPPED | F2: upstream EOS sources disallowed/unavailable in PROVENANCE.md; no external package inventory asserted. |
| D1.16 | no | F3: PLAN.md excludes stability, while spec/stability.yaml and fugacity public APIs implement it; SI units are included, not excluded. |
| D1.17 | yes | python3 -I tools/check_specs.py: 15 specs, 37 functions, 37 implemented, all consistent; rg stub search has no hits. |
| D1.18 | yes | Cargo.toml: libm only; src/lib.rs forbids unsafe and selects no_std; Float uses libm; gate checks host and thumb builds. Accuracy table explicitly limits measurements to fixtures. |
| D2.1 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.2 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.3 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.4 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.5 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.6 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.7 | no | F2: fresh phase_compositions only; rachford_rice fixture replays and binary property tests exist, but no new oracle RR feed was generated. |
| D2.8 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.9 | no | F2: sverif fresh_f64/fresh_f32 pass 117 points each, O/S checked; sample selection does not cover all range ends or vector outputs; constants cannot have novel family inputs. |
| D2.10 | no | F2: existing tests/data replay and module properties cover these functions; fresh generator imports their backends but does not yet emit their points. |
| D2.11 | no | F2: existing tests/data replay and module properties cover these functions; fresh generator imports their backends but does not yet emit their points. |
| D2.12 | no | F2: existing tests/data replay and module properties cover these functions; fresh generator imports their backends but does not yet emit their points. |
| D2.13 | no | F2: existing tests/data replay and module properties cover these functions; fresh generator imports their backends but does not yet emit their points. |
| D2.14 | no | F2: existing tests/data replay and module properties cover these functions; fresh generator imports their backends but does not yet emit their points. |
| D2.15 | no | F2: existing tests/data replay and module properties cover these functions; fresh generator imports their backends but does not yet emit their points. |
| D2.16 | yes | formulas.py omegas_s solves critical conditions at 80 digits; tests/fixtures.rs the_constants_replay; exact R_TEXT and GAS_CONSTANT agree. |
| D2.17 | yes | Fresh ln_phi changes T while retaining Z; generator calls ln_phi_o and Helmholtz derivative ln_phi_s directly at 80 digits, rejects relative disagreement above 1e-40. |
| D2.18 | yes | gen_fixtures.value_row rejects O/S disagreement; X dropped above 1e-9 relative; SVERIF preserves this and does not widen fixture bounds. |
| D3.1 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D3.2 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D3.3 | yes | Recheck: tests/sverif.rs special_values_and_order_f32 and _f64 accept omega -1 and 3 and reject next_down(-1), next_up(3), NaN and both infinities for m_factor, alpha and pure_b in all four families; omega_endpoints_and_neighbors covers f64. |
| D3.4 | yes | eos::tests::pr78_switches_above_0_491 and fixture m_factor/alpha replays exercise switch; coefficient-rounding violation separately F1. |
| D3.5 | yes | tests/mutants_2_eos_residual.rs alpha_rejects_root_factor_exactly_zero plus eos input_checks exercise accepted/rejected root factors. |
| D3.6 | yes | tests/mixing.rs replays and src/mixing.rs input_checks/kij_rules cover invalid fractions/matrices and composition_scale_and_sum checks normalization. |
| D3.7 | yes | tests/mixing.rs replays and src/mixing.rs input_checks/kij_rules cover invalid fractions/matrices and composition_scale_and_sum checks normalization. |
| D3.8 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D3.9 | yes | tests/roots.rs replays A/B grid, ideal_gas_root, cubic_residual_and_order and small_liquid_roots_f32; fixtures explicitly exclude near ties. |
| D3.10 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D3.11 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D3.12 | yes | tests/rachford_rice.rs replays, reciprocal_k_and_negative_flash, invalid_inputs_and_precedence; mutants_1 binary_both_poles checks both sides. |
| D3.13 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D3.14 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D3.15 | yes | Public witnesses: eos input_checks InvalidInput; stability pure_and_zero_support NoValue; stability convergence_limit NoConvergence. |
| D3.16 | no | F2: pure_saturation equilibrium/replay and mutants_3 near-critical tests exist; exact both-type critical rejection coverage not established. |
| D3.17 | no | F2: complete endpoint/error/threshold matrix not established; partial evidence:  tests/mix_saturation.rs, wilson_saturation.rs, stability.rs and wilson_flash.rs replays/errors/properties; stability convergence_limit forces 500-step exhaustion; mixing_d2a derivative/work tests. |
| D3.18 | no | F2: complete endpoint/error/threshold matrix not established; partial evidence:  tests/mix_saturation.rs, wilson_saturation.rs, stability.rs and wilson_flash.rs replays/errors/properties; stability convergence_limit forces 500-step exhaustion; mixing_d2a derivative/work tests. |
| D3.19 | yes | tests/mix_saturation.rs, wilson_saturation.rs, stability.rs and wilson_flash.rs replays/errors/properties; stability convergence_limit forces 500-step exhaustion; mixing_d2a derivative/work tests. |
| D3.20 | no | F2: complete endpoint/error/threshold matrix not established; partial evidence:  tests/mix_saturation.rs, wilson_saturation.rs, stability.rs and wilson_flash.rs replays/errors/properties; stability convergence_limit forces 500-step exhaustion; mixing_d2a derivative/work tests. |
| D3.21 | no | F2: complete endpoint/error/threshold matrix not established; partial evidence:  tests/mix_saturation.rs, wilson_saturation.rs, stability.rs and wilson_flash.rs replays/errors/properties; stability convergence_limit forces 500-step exhaustion; mixing_d2a derivative/work tests. |
| D3.22 | no | F2: existing invalid-input, root, volume, flash and mutant tests give partial evidence, but exhaustive both-type position/boundary/neighbor matrix is absent. |
| D4.1 | no | F2: eos properties are largely f64; common replay monotonic groups cover both types, but complete fresh both-type property matrix is absent. |
| D4.2 | no | F2: eos properties are largely f64; common replay monotonic groups cover both types, but complete fresh both-type property matrix is absent. |
| D4.3 | no | F2: eos properties are largely f64; common replay monotonic groups cover both types, but complete fresh both-type property matrix is absent. |
| D4.4 | no | F2: mixing composition scale/sum and pure limits tested; component splitting/permutation matrix not established. |
| D4.5 | yes | tests/mixing_d2a.rs independent derivatives and vdW zero; thermo_identities differentials checks first and second temperature derivatives. |
| D4.6 | yes | tests/thermo_identities.rs algebra: polynomial backward error, root choices, weighted fugacity and g=h-Ts in both precisions. |
| D4.7 | yes | tests/thermo_identities.rs algebra: polynomial backward error, root choices, weighted fugacity and g=h-Ts in both precisions. |
| D4.8 | no | F2: dilute fixtures and ideal_gas tests exist; fresh pressure sequences for all four residual quantities are absent. |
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
| D5.2 | no | F2: details tests success/invalid/NoValue/null; smoke checks all kind names; forced panic/unknown and end-to-end NoConvergence detail paths are not demonstrated. |
| D5.3 | no | F2: wasm replay covers each dispatch id/type and three convenience methods; wasm unit tests explicitly cover BAD_CALL and core error code/field; most JS convenience methods lack direct tests. |
| D5.4 | no | F2: wasm replay covers each dispatch id/type and three convenience methods; wasm unit tests explicitly cover BAD_CALL and core error code/field; most JS convenience methods lack direct tests. |
| D5.5 | no | F2: wasm replay covers each dispatch id/type and three convenience methods; wasm unit tests explicitly cover BAD_CALL and core error code/field; most JS convenience methods lack direct tests. |
| D5.6 | no | F2: Go core fixture replay and per-module tests exist; extended saturation/stability numerical checks are sparse rather than full independent f32/f64 replay. |
| D5.7 | no | F2: go/cgo TestAgreement dispatches original 23 fixture functions; TPD/Stability entry points are present but not dispatched by that replay. Exhaustion errors need public-call witnesses. |
| D5.8 | no | F2: go/cgo TestAgreement dispatches original 23 fixture functions; TPD/Stability entry points are present but not dispatched by that replay. Exhaustion errors need public-call witnesses. |
| D5.9 | yes | python test_replay SPEC inventories all 37 calls and both precisions; test_every_function_covered guards omissions; test_error_details maps all six kinds using synthetic details (not forced panics). |
| D5.10 | yes | python test_replay SPEC inventories all 37 calls and both precisions; test_every_function_covered guards omissions; test_error_details maps all six kinds using synthetic details (not forced panics). |
| D5.11 | no | F2: bitwise replay checks shapes/types, but fresh and malformed shape coverage is not exhaustive across all bindings. |
| D5.12 | yes | C, wasm, Go pure/cgo and Python ctypes present. Absent pyo3/SIMD excluded from findings per owner scope; no absent future binding is graded. |
| D6.1 | no | F2: core docs section checker passes and 51 doctests run; exhaustive item-by-item binding units/ranges/examples audit is not complete. |
| D6.2 | no | F2: core docs section checker passes and 51 doctests run; exhaustive item-by-item binding units/ranges/examples audit is not complete. |
| D6.3 | yes | 15 specs use recalled formulas, locator missing, read none; PROVENANCE.md declares sources not read. No invented citation locator found. |
| D6.4 | yes | Recheck: F1 closed. src/eos.rs and src/wilson.rs module docs state the D45 rule (published coefficient formulas in f64, rounded once to T); tests/sverif.rs published_coefficients_round_once runs without ignore and passes. |
| D6.5 | no | F2: core docs section checker passes and 51 doctests run; exhaustive item-by-item binding units/ranges/examples audit is not complete. |
| D6.6 | no | F3: PLAN scope cuts say stability is deferred; implemented specs and module exports include stability and saturation. Root docs claim all release functions are root-exported. |
| D6.7 | yes | Cargo.toml: libm only; src/lib.rs forbids unsafe and selects no_std; Float uses libm; gate checks host and thumb builds. Accuracy table explicitly limits measurements to fixtures. |
| D7.1 | yes | Recheck: F4 closed. tools/oracle/formulas.py vector_cached passes (t,p) as one tuple; tests/sverif.rs oracle_ln_phi_routes_agree_off_root ran routes O and S with mpmath installed (no SKIPPED line): 4 fixture rows bit-equal on the root, relative O/S difference at most 1e-40 on and off the root. References do not call Rust. |
| D7.2 | no | F2: SVERIF preserves per-function/type k and exact-zero bounds; common replay checks O/X/P. Exhaustive tolerance audit of every independent property comparison remains incomplete. |
| D7.3 | yes | tests/replay_guard.rs deliberately wrong values/errors/directions fail; module replays and property tests use actual Rust results. Binding bit replay proves adapter consistency only. |
| D7.4 | yes | Recheck: tests/sverif.rs has no #[ignore]; cargo test --offline --test sverif: 9 passed, 0 failed, 0 ignored. Open checks are disclosed in F2 and F3. |
| D7.5 | yes | New focused tests finish under one second total; no service access, whole-board reads or Petri changes. |
| D7.6 | yes | dod.md unchanged: 102 unique statements, 114 lines, dated base header; mandatory worker record acknowledged. |
| D7.7 | yes | Recheck: `bash tools/gate.sh` exits 0; the Wine XLL harness runs (37 registrations, 0 failures; XLL replay 4097 f64 rows, 0 differences) and the last line is GATE GREEN. |

F1 — D — closed (recheck 1). D6.4/D45: SRK m_factor with f32 omega=-0.3 evaluated published coefficients in f32 (independent f64 polynomial rounded once: -0.00804002; old result -0.008040041). Evidence of the fix: CUBICEOS-SVERIF-FIX-1-COEFFICIENT-PRECISION computes the formulas in f64 and rounds once; tests/sverif.rs published_coefficients_round_once has no #[ignore] and passes in `cargo test --offline --test sverif` (9 passed, 0 ignored).
F2 — B — All SKIPPED and incomplete validation grouped here. Upstream EOS sources are not authorized by PROVENANCE.md; --upstream-src rejects them explicitly. cargo public-api unavailable (pub use fallback used). cargo llvm-cov 0.9.1 installed but llvm-tools-preview absent; command failed trying installation with read-only filesystem, so coverage SKIPPED, never correctness evidence. Gate execution is also SKIPPED at its Wine runtime prerequisite: wineserver reports mkdir under read-only runtime directory even with a task-local XDG_RUNTIME_DIR. No exhaustive all-position special-value, regime-transition or binding-method matrix exists; fresh sampling currently covers 20 of 37 functions, up to six scalar rows per type, spanning the stored grid, not an exhaustive boundary sweep. This audit does not certify unchecked items.
F3 — B — D1.16/D6.6: PLAN.md scope cuts defer stability while spec/stability.yaml is implemented; src/lib.rs root docs promise root exports but extended functions are module-only. Resolve release classification/documentation without treating unfinished binding rows as defects.
F4 — B — closed (recheck 1). D7.1: formulas.py vector_cached passed t,p separately instead of (t,p), so ln_phi_o raised TypeError. Evidence of the fix: CUBICEOS-SVERIF-FIX-3-ORACLE-WRAPPER passes (t,p) as one tuple; tests/sverif.rs oracle_ln_phi_routes_agree_off_root runs routes O and S and vector_cached with mpmath installed and passes (no SKIPPED line in `-- --nocapture` output).
Recheck 1 (base fcb665f6d20311218441962df4e4bde262dc7fa0): F2 remains open at B. The fix row added special_values_and_order_f32/_f64 and pressure_order_and_storage_f32/_f64 (all-position special values and error order for the scalar functions and pressure), which closes D3.3. Still open: tests/sverif/generated/fresh_points.tsv has 117 rows per type for 20 of 37 functions (no fresh rows for the 17 extended functions, rachford_rice or vector outputs), no regime/endpoint matrix for flash, saturation and stability, and no new binding witnesses (capi forced panic/NoConvergence, wasm convenience methods, Go TPD/Stability dispatch). F3 remains open at B: the owner deferred the release-scope classification (followups.md of FIX-1, Option 3); src/lib.rs and PLAN.md are unchanged. Upstream EOS sources, cargo public-api and llvm-tools remain unavailable; those parts of F2 stay SKIPPED with the reasons above. The gate part of F2 is closed: tools/gate.sh now exits 0 with GATE GREEN, including the Wine harness (D7.7).
Ignored run: none; tests/sverif.rs has no #[ignore].
Reference environment: mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 installed in target/sverif-venv after local package/cache search found none, in one bounded dependency attempt. Fresh artifact contains 234 generated rows, O/S agreement checked before Rust, 17 significant digits; X is repository numpy/scipy, not upstream EOS. No fixture/reference value was typed. Constants have only four possible family inputs, all already in fixtures, so novelty is impossible for those functions. Completion limitation: the requested all-function fresh/boundary/binding audit is not complete; F2 lists outstanding work rather than claiming that missing verification proves a defect.
SVERIF: B 2026-12-07 fcb665f6d20311218441962df4e4bde262dc7fa0
