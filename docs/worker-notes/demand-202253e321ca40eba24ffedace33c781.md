Implement residual phase enthalpy, entropy, and Gibbs energy from the module formulas.
First add Rust replay and property tests and confirm the missing API fails compilation.
Keep changes within the residual module, its tests and spec, plus this required work record.
Use stable Reduced logarithms and caller scratch storage; run focused tests and the project gate.
Added replay and phase-property tests; baseline compilation fails because the three residual APIs are absent, as required. Next implement the documented formulas.
- 2026-12-01T07:47:11Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: docs/worker-notes/demand-202253e321ca40eba24ffedace33c781.md, tests/residual.rs.
Implemented the three functions with shared ordered checks and stable Reduced terms. All five focused tests pass, including 510 fixture rows; next run the full gate.
Final: full tools/gate.sh exited 0 with GATE GREEN; fixtures, specs, lint, std/no_std tests, doctests, docs, and microcontroller build pass. Residual changes complete; required work record is the only additional path.
