Implement the Go PtFlash port in the two assigned Go files, preserving Rust validation and arithmetic order.
Write failing Go tests first, then add implementation and fixture replay coverage.
Verify public Rust function coverage, run focused Go tests and tools/gate.sh.
Keep source and fixture files unchanged; this required worker note records progress.
Read Rust flash and existing Go helpers; wrote fixture, equilibrium, input-order and function-coverage tests first. Running them to confirm the missing API fails before implementing.
Confirmed tests fail on missing PtFlash and phase types. Added the allocation-free Go port with Rust validation and iteration order; focused race tests are compiling/running.
Focused race tests passed: 293 rows per precision, 13 error rows and 233 route-X comparisons each; all Rust property-test ports and the 37-function map pass. Full gate is running.
