I will inspect the number-form index, C generator, and existing binding checks.
I will preserve existing signatures and fixtures and generate any missing C forms.
I will run focused Rust/C/generator/lint checks; the full gate belongs to the factory.

Initial coverage test added; it must fail before the C form generator exists. Scalar-only form exports will use the existing panic guard and detail writer.

Implemented generated scalar ratio/i64 exports, exact checked ratio output, null handling, and an index-derived exception page. Next: edge/example tests and language coverage integration.

The first compile exposed the alpha-derivative adapter tuple signature and redundant qualification lint; the generator now follows both.

Added scalar examples for every newly generated form and native float counterparts, plus invalid denominators, large integers, exact output overflow, nulls, and float overflow tests.

Language generators now omit new ratio/i64 forms with a named reason, and PHP declarations and Python linker exports are regenerated. Corrected an invalid b=0 test input to b=1.

Documented number types and executable C examples on both C pages. Running focused clippy, formatting and generator checks next.

Focused number-form tests now pass. Addressed strict wildcard-import and generator lints; language parity needs no Python/COBOL exception because their existing source scans already see the exported names.

Added an independent Rust coverage test: every non-dash indexed form must be declared or have a named reason, and dash forms may not be exported. Running original fixture replay alongside edge tests.

Removed an unused generated Float import found by strict compilation; continuing focused fixture, coverage, and lint checks.

All new scalar examples and integer edge cases are tested; checking every header-reading generator and all 13 language coverage scans.

Strict clippy required one unsafe operation per block and shorter tests. Split the example checks by function and use the existing style of a documented test-call macro.

Generator checks and the language parity self-test pass for all 13 language folders. Checking repository API-name/coverage tests and fixture integrity.

Split exact-result and single-precision overflow into their own test to meet the 80-line limit. Running the required workspace clippy check.

Shared number-form index remains current and unchanged; all fixture checks pass. No full gate was run under the session restriction.

Workspace clippy passed with warnings denied. Checking C99/C++ header syntax, actual dynamic exports, PHP coverage, and no_std C compilation.

All generated number-form artifacts now carry @generated on their first line. Final generator checks, ruff, rustfmt and lint-standard checks pass. Waiting for C page-example verification.

Running all C page examples, existing f32/f64 fixture replay, and the eight focused number-form tests after strict test-lint fixes.

A host no_std cdylib check requires a panic handler and is not the supported firmware route. Running the gate's thumbv7em-none-eabihf static-library check instead; no source change is needed for the host-only error.

The C page examples passed, including the new Number types example; the former section-name failure was fixed and its focused test passes. Nine numeric-form tests, original fixture replays, API-name and language-parity tests, generator checks and lint checks pass. Full gate is deferred to the factory by instruction.

Final: generated ten C ratio/i64 exports, retained native float forms, documented indexed exceptions, updated downstream coverage, and verified focused tests and all requested lint commands. The firmware staticlib check passed. Factory must run the complete gate.

The C page coverage test treated new forms as separate functions needing repeated sections. Updated it to share the plain section only when the plain declaration exists, as required by the task.

Final whitespace check is clean; C page section coverage passes after the form-aware adjustment.
