Implement residual phase enthalpy, entropy, and Gibbs energy from the module formulas.
First add Rust replay and property tests and confirm the missing API fails compilation.
Keep changes within the residual module, its tests and spec, plus this required work record.
Use stable Reduced logarithms and caller scratch storage; run focused tests and the project gate.
Added replay and phase-property tests; baseline compilation fails because the three residual APIs are absent, as required. Next implement the documented formulas.
