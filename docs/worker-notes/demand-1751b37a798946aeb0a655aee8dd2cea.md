Read the repository rules and plan before changing the benchmark documentation.
Check the available batch API and benchmark support, then add measured results and usage text.
Use no new dependency and preserve scalar result bits.
Run focused Rust checks and the declared project gate.
The batch API has three functions and scalar-force hooks. Added documentation tests first; next run the release benchmark for both float types.
Both documentation tests failed as intended before documentation changes. The timing harness now converts batch errors locally; README and the gate check are added. Measuring AVX2 on Intel Broadwell.
Recorded 18 measured rows with three modes each; SIMD often loses to the scalar loop. Fixed clippy core imports and statement formatting. Focused documentation checks and the full gate are running.
Focused documentation tests pass and SIMD benchmark clippy passes without exceptions. The full gate has passed prerequisite, fixture, page, spec, formatting and workspace clippy checks; waiting for the remaining checks.
