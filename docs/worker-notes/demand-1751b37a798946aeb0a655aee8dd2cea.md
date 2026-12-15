Read the repository rules and plan before changing the benchmark documentation.
Check the available batch API and benchmark support, then add measured results and usage text.
Use no new dependency and preserve scalar result bits.
Run focused Rust checks and the declared project gate.
The batch API has three functions and scalar-force hooks. Added documentation tests first; next run the release benchmark for both float types.
Both documentation tests failed as intended before documentation changes. The timing harness now converts batch errors locally; README and the gate check are added. Measuring AVX2 on Intel Broadwell.
Recorded 18 measured rows with three modes each; SIMD often loses to the scalar loop. Fixed clippy core imports and statement formatting. Focused documentation checks and the full gate are running.
Focused documentation tests pass and SIMD benchmark clippy passes without exceptions. The full gate has passed prerequisite, fixture, page, spec, formatting and workspace clippy checks; waiting for the remaining checks.
- 2026-12-15T06:02:14Z launcher: no commit for 61 s; 275 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
The gate reached workspace Rust tests after passing all lint steps. No failure reported; waiting for compilation and the remaining platform checks.
The gate found the README absolute-link rule. Changed the benchmark link to the repository URL; rerunning the affected README and benchmark tests before restarting the gate.
- 2026-12-15T06:04:15Z launcher: no commit for 60 s; 397 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
- 2026-12-15T06:05:17Z launcher: no commit for 60 s; 458 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
- 2026-12-15T06:06:18Z launcher: no commit for 60 s; 520 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
The README link fix passes all 10 README checks and both new documentation checks. The restarted gate passed core Rust tests and is checking C interface examples.
Workspace, C interface examples, doctests and SIMD host tests passed. The gate is now checking AArch64 SIMD with clippy and QEMU; the long C example test was pre-existing.
AArch64 clippy and all NEON tests passed under QEMU. The validation report matches; the gate moved to no_std and remaining interface checks.
- 2026-12-15T06:09:54Z launcher: no commit for 60 s; 735 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
No_std host tests, rustdoc, microcontroller builds and generated C header checks passed. Waiting for C exports and the remaining language gates; no additional edits needed.
The gate passed C checks and stopped at staticcheck because its default cache is read-only. Restarting the unchanged gate with XDG_CACHE_HOME under /tmp to permit tool cache writes.
- 2026-12-15T06:11:29Z launcher: no commit for 60 s; 831 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
The cache-adjusted gate is progressing through the existing C documentation example test. Implementation and focused checks remain complete; waiting for the full gate result.
The cache-adjusted gate reached staticcheck again after passing Rust, SIMD, no_std and C steps. Waiting for Go lint and the later interfaces.
The writable cache resolved staticcheck. Go lint reports zero issues and Go race tests passed; cross-platform builds are running.
Go cross-platform builds passed. The gate is checking the isolated Go module; no new failure or implementation change.
Isolated Go, Ada build/proof, WebAssembly checks and 214 Python interface tests passed. The gate is checking packaging and later bindings; Ada gnatcheck and AUnit were skipped by the declared gate.
Python wheel and PyO3 checks passed. Perl syntax, lint and formatting passed; Perl tests are running.
- 2026-12-15T06:18:08Z launcher: no commit for 60 s; 1230 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
Perl tests and standalone package checks passed. MATLAB lint, builds and replay passed with zero differences; waiting for final interface checks.
MATLAB full replay passed. Excel type, lint, formatting and manifest checks passed; Node custom-function tests are running.
All 22 Excel Node tests passed, including 4097 replay rows. Windows XLL cross-build passed and its lint/tests are the final gate checks.
The final XLL Wine harness hit a second sandbox path: /run/user/1000 is read-only. Restarting the gate with a private writable XDG_RUNTIME_DIR as well as the writable cache; no source or gate weakening.
The final rerun is passing the existing checks again. Running the XLL harness directly with the writable runtime directory to verify the sandbox fix early.
- 2026-12-15T06:23:13Z launcher: no commit for 60 s; 1535 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
Wine ignores both writable runtime and temporary directory overrides and still selects read-only /run/user/1000/wine. All task code and tests are complete; the final XLL harness requires a writable Wine runtime outside this sandbox. Letting the current gate report its final result.
The last gate rerun again passed Go, Ada, WebAssembly and Python. Direct Wine retries confirm that the final harness remains blocked by the sandbox runtime path; no test assertions failed.
The final rerun passed Perl and reached MATLAB again. The only known blocker remains Wine runtime directory creation; benchmark, README and document tests are complete.
- 2026-12-15T06:26:48Z launcher: no commit for 61 s; 1750 s elapsed. Files changed so far: README.md, benches/batch.rs, docs/benchmarks.md, docs/worker-notes/demand-1751b37a798946aeb0a655aee8dd2cea.md, tools/gate.sh.
Finished: dependency-free benchmark, 18 measured rows, README SIMD instructions and two gate-enforced documentation tests are complete. Focused tests, benchmark and clippy passed. Full gate passed every preceding required step, then exited 1 at XLL Wine runtime creation in read-only /run/user/1000/wine; GATE GREEN could not be obtained in this sandbox. No fixture, dependency or lockfile changes.
