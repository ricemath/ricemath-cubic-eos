Implement Wilson bubble/dew pressure and temperature estimates in the authorized file set.
Start with failing Rust tests, generate independent high-precision references, then implement bracketed inverse-temperature Newton.
Preserve existing fixtures and APIs; run focused tests and the declared gate.
Failing test confirmed: all four new module functions are absent. Oracle environment path is unavailable; seeking offline installed packages.
Four functions implemented; initial pure-component round trip passes and focused clippy passes. Checking offline numerical package availability before generating reference rows.
Generated both reference files offline with installed mpmath/numpy/scipy; all route X values agree with the 60-digit oracle. Adding full replay and input edge cases.
All five saturation tests pass (0.02 seconds), covering f32/f64 oracle replay, scipy/numpy route X, identities, normalization, zero weights and invalid/constant inputs. Spec checker is consistent; resolving strict lint findings.
Strict Rust and Python lint corrections applied; moved the existing unit-test module after implementation. Full gate is running with generated references and unchanged shared fixtures.
Full gate reached GATE GREEN. Final edge review found and reproduced a rounded false root at the omega=-1 bubble-pressure floor; added an explicit floor check and f32/f64 regression.
Finished: six focused tests pass in 0.03 seconds; final tools/gate.sh ends GATE GREEN, including clippy, Python lint, full std/no_std tests, docs and thumb target. Scope check shows only src/wilson.rs, the five requested new files, and this required worker note. References were generated offline using an available Python environment because the requested interpreter path is absent.
