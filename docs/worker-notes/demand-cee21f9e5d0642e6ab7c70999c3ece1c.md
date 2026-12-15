This attempt addresses the reported Ada mixing and Rachford-Rice line budget.
I will inspect the existing packages and tests, then reduce duplication without changing behavior.
I will run the focused Ada checks and the configured project gate.
Baseline Ada AUnit suite passed all 12 tests; the line count includes the EOS dependency (about 1666 added lines).
Next: simplify shared validation and test assertions while retaining all fixture rows and properties.
Merged EOS fixture dispatch into the existing mixing/RR replay harness; retained fixture counts and property assertions.
The compiler required prior helper specs; restored them and corrected assertion refactoring before rerunning tests.
Combined EOS properties with the shared numeric harness; all prior assertion cases remain, and shared fraction/error checks replace duplication.
- 2026-12-15T05:52:59Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
Focused Ada suite passes; the first full gate stopped because staticcheck tried to write its cache outside the sandbox.
Next gate run uses temporary writable cache locations. Further line reduction is still required.
Review: EOS fixture replay and EOS property checks now live in ada/tests/mixing_rr_tests.adb; the separate EOS test wrappers were removed.
Current additions are 1363 lines against the supplied base, down from the reported 1666; the 1200-line finding is not yet resolved.
Formatting and whitespace checks pass. Focused AUnit tests pass for both real types; the full gate is progressing with writable caches.
Final review preserved all error discriminants in the shared wrapper, including non-input error records.
The full gate has reached Go lint checks. No fixture, Rust, Go, gate configuration, or dependency changes were made.
The Go lint and tests passed; the gate is now checking cross builds. The remaining task is to remove about 170 more added lines without dropping required coverage.
- 2026-12-15T05:58:33Z launcher: no commit for 60 s; 787 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
The full gate passed Go cross builds and Python fixture replay; remaining language gates are still running.
Perl tests and MATLAB checks passed. The full gate continues; the line-budget finding remains open.
- 2026-12-15T06:00:35Z launcher: no commit for 60 s; 909 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
- 2026-12-15T06:01:37Z launcher: no commit for 60 s; 970 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
Excel tests and build passed. The gate is now on XLL checks before the final Ada steps.
The gate stopped at Wine: its runtime directory was read-only. Rerunning with XDG_RUNTIME_DIR under /tmp; no source fix is needed.
- 2026-12-15T06:03:39Z launcher: no commit for 60 s; 1093 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
The gate rerun uses writable cache and runtime directories and has resumed successfully. No further code changes are planned in this boundary.
- 2026-12-15T06:05:13Z launcher: no commit for 61 s; 1187 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
- 2026-12-15T06:06:14Z launcher: no commit for 60 s; 1248 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
The rerun reached Ada: compilation and formatting passed; GNATcheck is unavailable, and SPARK proof is running.
- 2026-12-15T06:07:47Z launcher: no commit for 61 s; 1341 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
- 2026-12-15T06:08:48Z launcher: no commit for 60 s; 1402 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.md, Cargo.toml, README.md, ada/src/ricemath_cubic_eos-eos.adb, ada/src/ricemath_cubic_eos-eos.ads, ada/src/ricemath_cubic_eos-float_ops.adb, ada/src/ricemath_cubic_eos-mixing.adb, ada/src/ricemath_cubic_eos-rachford_rice.adb, ada/tests/eos_tests.adb, ada/tests/eos_tests.ads, ada/tests/mixing_rr_tests.adb.
The final gate rerun has reached Excel and XLL checks after the Ada build, format, proof and AUnit steps.
The second complete gate run again stopped at Wine, which still used /run/user/1000 despite the temporary runtime setting; the failure is a sandbox write restriction.
Ada build, formatting, SPARK proof and AUnit tests passed. Stop boundary: shared checks and EOS test consolidation are complete; further line-budget reduction remains.
