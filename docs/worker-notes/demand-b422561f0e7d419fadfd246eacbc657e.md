I will inspect the plan and expansion note, then port the named flash functions in language order.
I will preserve the Rust implementation and reference data, using existing language conventions.
I will add focused reference and invalid-input tests and update the user pages.
I will run the project gate and record any remaining scope or blockers here.
Read the three expansion notes and Rust caloric solver; added reference and invalid-input tests first. The tests should fail until the Go caloric types and functions exist.
The new tests failed on missing Go API symbols as expected. Implemented the Rust polynomial integration, pure saturation lever rule, validation and bracketed caloric inversion in Go; running focused references next.
Focused Go tests pass: all 64 generated rows in each precision, including pure dome endpoints, scaling, output tails and named invalid-input errors (0.131 s). Preparing tested user examples and availability checks.
Go reference tests passed without tolerance changes. Corrected a lint invocation to run from the Go module directory; integrating PH/PS into the existing callable coverage map and documentation example harness.
The PH/PS examples ran and printed 300.872 K Vapor and 256.047 K Vapor; the existing documentation harness now checks both. Page coverage recognizes Rust-and-Go availability, without omissions or lint exceptions. Full gate started; this run will preserve a tested Go caloric boundary, with the remaining ports explicitly outstanding.
Go focused checks and golangci-lint pass with zero issues. The first full gate stopped at the Python lint-baseline comparison after the page-checker change; diagnosing that checker rather than changing any baseline or weakening a rule.
The gate's lint failure was a single overlong page-checker signature; fixed it without changing the baseline. Rust caloric/stable suites pass (12 tests), Go lint has zero issues, and both Go user pages now carry the exact runnable example code and output. A fresh full gate is running.
Fixed the documentation map's required backticked Rust/Go names after replacing the linked examples with full examples. Go package tests and page checks rerun; the full gate is progressing beyond lint and C build checks.
The completed scope is the native Go PH/PS API and its documentation; remaining work is Go stable flash/envelope, then all four APIs in Ada, wasm/JavaScript and Excel. No core or reference-data file changed. Awaiting gate completion before the final handoff.
Added the zero-feed-component saturation edge case: huge inactive enthalpy and entropy references must not change the lever-rule split. Running race-enabled Go tests while the gate continues through Rust tests.
Gate continues through the existing Rust workspace tests. Race-enabled Go checks include the additional inactive-component case; no test tolerance, dependency, lint baseline or Rust solver was changed.
Go race tests passed (4.324 s); golangci-lint reports zero issues. Added explicit polynomial coefficient and reference units to both user pages. Full gate remains running in the existing C page-example tests.
