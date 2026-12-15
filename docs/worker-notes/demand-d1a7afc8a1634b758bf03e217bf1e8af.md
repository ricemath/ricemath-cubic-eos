Port the residual, roots, and volume public API to the native Ada generic library.
Read the plan and Ada conventions, write failing tests first, replay both precisions, and preserve Rust checks and arithmetic order.
Keep changes in ada/ except this required progress record; finish with the project gate.
Added replay tests first for all eight functions in both precisions; build is expected to fail until the three Ada packages exist.
- 2026-12-15T06:31:43Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: ada/tests/residual_roots_volume_tests.adb, ada/tests/residual_roots_volume_tests.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-d1a7afc8a1634b758bf03e217bf1e8af.md.
Confirmed the tests fail for missing Ada packages. Added the three generic packages with Rust formulas, ordered checks, and formula/unit/error comments; compiling the replay now.
Added cubic residual/order/stability, zero-attraction, residual identities/composition scaling/ideal limits, and pressure properties. Checking the combined AUnit build before trimming to the row line budget.
Both precision replays and property tests pass (11 AUnit tests, 0.35 seconds). Simplified repeated checks without changing their order and split pressure properties into a short subprogram.
Reused the existing mixing/RR suite fixture adapters to avoid duplicate test infrastructure and meet the row size limit. All eight new function replays remain required in each precision.
Added exact error-text and precedence checks plus zero/uniform volume shifts and pressure scaling of the fugacity shift. Preparing the full project gate after the focused rebuild.
Moved new test routines beside the existing routines to satisfy Ada access-level rules, and split error checks from phase properties to keep each routine short. Rebuilding before the full gate.
Focused build and the full AUnit suite pass in 0.5 seconds; the project gate is running. Reviewing the final scope, line budget, and short subprograms while it completes.
Final Ada rebuild, format check, and AUnit replay pass, including the direct small-root comparison; the gate has passed Rust/SIMD and is checking no_std and bindings. The first gate stopped at the read-only Go staticcheck cache; retrying with writable caches under target/.
- 2026-12-15T06:43:20Z launcher: no commit for 60 s; 848 s elapsed. Files changed so far: ada/src/ricemath_cubic_eos-residual.adb, ada/src/ricemath_cubic_eos-residual.ads, ada/src/ricemath_cubic_eos-roots.adb, ada/src/ricemath_cubic_eos-roots.ads, ada/src/ricemath_cubic_eos-volume.adb, ada/src/ricemath_cubic_eos-volume.ads, ada/tests/mixing_rr_tests.adb, ada/tests/run_tests.adb, docs/worker-notes/demand-d1a7afc8a1634b758bf03e217bf1e8af.md.
