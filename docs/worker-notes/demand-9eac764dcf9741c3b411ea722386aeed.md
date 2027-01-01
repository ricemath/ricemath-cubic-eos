Inspect the nine named language gaps against existing bindings and coverage documentation.
Add only missing wrappers, replay coverage, or precise existing-name/technical-reason rows.
Regenerate gap lists and run focused language and page checks; the factory runs the full gate.
Checked existing calls and gap detection; next add size and mixture-check interfaces with focused replay coverage.
- 2027-01-01T02:16:01Z launcher: no commit for 66 s; 253 s elapsed. Files changed so far: cobol/tests/energy.cob, csharp/tests/EnergyTests.cs, docs/worker-notes/demand-9eac764dcf9741c3b411ea722386aeed.md, fortran/test/energy.f90.
Added C# and Fortran native size bindings, COBOL replay checks and call documentation, plus technical rows for the two wasm-only Excel gaps.
Nine gaps are removed by the unchanged checker; C# builds. Running page/generator checks, parity tests and native language replays next.
Page check required helper notes before the final Technical notes section; corrected. mw-test is incompatible with Rust arguments here, using the same focused cargo test directly.
Coverage and page checks and self-tests pass; C# format passes. Native builds and language syntax/replay checks are in progress.
Fortran replay passed 157 rows; COBOL energy replay passed 756 rows and error checks. Fixed an XLL test helper name caught by strict compilation; rerunning the cross build.
Parity tests pass (5); native replays pass. Strict XLL checking found a documentation array bound that must grow with the two added registrations; fixing and rerunning.
C# replay suite all passed; Fortran now checks size per envelope data row, including rejected counts/capacity. XLL documentation counts and page order corrected; final replay and page regressions running.
All Rust page regressions pass (9). XLL numeric/replay checks matched; fixed the harness expected signature for the new zero-argument VERSION registration and reran it.
Final: all nine named gaps removed with no additions; C#, COBOL and Fortran energy/error tests, Rust parity/page tests and generators checked. Full gate deliberately reserved for the factory.
Final XLL result: 78 registrations, 4097 f64 replay rows, 384 uncertain rows and 151 energy rows; zero failures. Strict cross compilation, clang-tidy and gate-configured cppcheck pass. Running all Fortran package tests after correcting unsupported fpm directory syntax.
Finished: all Fortran package tests pass (8194 replay rows, 1147 reference rows, 157 energy rows, zero failures); all focused checks pass. Only the factory full gate remains unrun, as required.
