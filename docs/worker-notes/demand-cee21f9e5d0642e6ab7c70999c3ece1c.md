I will inspect the existing Ada mixing and Rachford-Rice changes and their tests.
The task is to reduce the reported 1692 lines to the 1200-line budget without losing behavior.
I will reuse existing Ada helpers, preserve fixture replay, and run focused tests and the gate.
The task adds 1051 Ada lines; the reported total also includes merged SIMD changes. I will leave those merged changes intact and reduce the Ada implementation and test adapters.
A broad test-adapter shortening caused a compile error and was reverted. I will use targeted shared helpers and verify each change against the baseline AUnit suite.
The baseline suite passes all 12 tests. The reduction will centralize repeated assertion handling and component setup, then simplify the fixture adapter and preserve every fixture count.
I restored the original assertions and now share only repeated outcome conversion and test component setup. Next I will check the rebuilt suite and reduce replay duplication.
- 2026-12-15T05:34:27Z launcher: no commit for 60 s; 437 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-float_ops.adb, ada/tests/eos_tests.adb, ada/tests/mixing_rr_tests.adb, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md.
All 12 AUnit tests pass. The full gate stopped at an unwritable external staticcheck cache; I restarted it with caches and runtime files under target/. Ada additions against the declared dependency now total 1029 lines.
- 2026-12-15T05:37:38Z launcher: no commit for 60 s; 628 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-float_ops.adb, ada/tests/mixing_rr_tests.adb, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-cee21f9e5d0642e6ab7c70999c3ece1c.md.
I separated material-balance properties from scalar fixture dispatch, so mixing replay no longer reads feed cases by family number. Assertions retain call-site file and line diagnostics, and no fixture rows or property checks were removed.
The cleaned test file is 540 lines, down from 569. All fixture counts and 12 AUnit tests still pass. The task-only Ada diff totals 1022 added lines; I cannot reproduce the external 1692-line measurement with the available checker.
The full gate has passed Rust and C checks and is building the Go checks with writable caches. The external bloat-budget finding is not yet established as resolved; only the 29-line reduction is verified on disk.
Go lint checks pass with the relocated cache. I restored fixture path and first-fault row diagnostics in replay failures. Further reduction against the external bloat metric remains outstanding.
