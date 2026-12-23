I will inspect the plan and expansion note, then port the named flash functions in language order.
I will preserve the Rust implementation and reference data, using existing language conventions.
I will add focused reference and invalid-input tests and update the user pages.
I will run the project gate and record any remaining scope or blockers here.
Read the three expansion notes and Rust caloric solver; added reference and invalid-input tests first. The tests should fail until the Go caloric types and functions exist.
The new tests failed on missing Go API symbols as expected. Implemented the Rust polynomial integration, pure saturation lever rule, validation and bracketed caloric inversion in Go; running focused references next.
Focused Go tests pass: all 64 generated rows in each precision, including pure dome endpoints, scaling, output tails and named invalid-input errors (0.131 s). Preparing tested user examples and availability checks.
Go reference tests passed without tolerance changes. Corrected a lint invocation to run from the Go module directory; integrating PH/PS into the existing callable coverage map and documentation example harness.
