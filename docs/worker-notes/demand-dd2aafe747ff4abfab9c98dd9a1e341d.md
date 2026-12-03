Implement the Go PtFlash port in the two assigned Go files, preserving Rust validation and arithmetic order.
Write failing Go tests first, then add implementation and fixture replay coverage.
Verify public Rust function coverage, run focused Go tests and tools/gate.sh.
Keep source and fixture files unchanged; this required worker note records progress.
Read Rust flash and existing Go helpers; wrote fixture, equilibrium, input-order and function-coverage tests first. Running them to confirm the missing API fails before implementing.
