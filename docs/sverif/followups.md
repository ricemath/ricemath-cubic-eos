KEY_TAIL: SVERIF-FIX-R2-1-FRESH-EXTENDED-FUNCTIONS
TITLE: Fresh oracle points for the extended functions and vector outputs
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D2.1 to D2.15, D4.1 to D4.3, D4.8). No ignored test to turn on. Extend tools/sverif/fresh_points.py to emit fresh rows for the 17 functions without fresh rows (rachford_rice, saturation, stability, Wilson flash and saturation, mixing derivatives) and for every element of vector and root outputs, in both types, with O/S agreement checked before a row is written. Spread the inputs over every spec range end and regime side. Keep the existing bounds; type no reference value; document the constant functions (omega_a, omega_b) as having no novel input.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with mpmath installed, then tests/sverif/generated/fresh_points.tsv has rows for all 37 spec functions except the two constants, in f32 and f64.
2. Given the generated rows, when tests/sverif.rs fresh_f64 and fresh_f32 run, then every output element agrees with its reference within the unchanged fixture bound.
3. Given the spec range of each function, when the generated inputs are listed, then each range end and each regime side has at least one row; tests/sverif.rs asserts this coverage.
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R2-2-EXTENDED-ERROR-MATRIX
TITLE: Special-value and error-order matrix for flash, saturation and stability
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D3.1, D3.2, D3.8, D3.10, D3.11, D3.13, D3.14, D3.16 to D3.18, D3.20 to D3.22, D4.4). No ignored test to turn on. Add both-type tests that put NaN, infinities, zero, negative values and range neighbors in every input position of the mixture, flash, saturation and stability functions, check the documented error name and order, check critical-point rejection, and check component splitting and permutation. If a test shows wrong code, mark it #[ignore] with the finding and do not fix src/.
Files it may change: tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each mixture, flash, saturation and stability function, when a special value is put in each input position, then the documented error and input name are returned in f32 and f64; tests/sverif.rs proves this.
2. Given two bad inputs at once, when the function is called, then the error names the input that the spec checks first.
3. Given a pure component at its critical point, when pure and mixture saturation are called, then both types return the documented rejection.
4. Given a mixture whose components are permuted or one component is split in two equal parts, when the properties are computed, then the results agree within the existing bounds.
KEY_TAIL: SVERIF-FIX-R2-3-BINDING-WITNESSES
TITLE: Named binding witnesses for errors and direct methods
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D5.2 to D5.8, D5.11). No ignored test to turn on. Add tests for the binding gaps in report.md: C forced panic and unknown error details and an end-to-end NoConvergence detail; direct tests of the wasm JavaScript convenience methods; Go cgo replay dispatch of the TPD and Stability entry points with public NoConvergence witnesses; malformed-shape calls in each binding. Exclude absent or unfinished binding APIs.
Files it may change: capi/tests/, wasm/tests/, go/ test files, python/tests/.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the C API, when a forced panic, an unknown kind and a NoConvergence call run, then each detail record has the documented kind and fields.
2. Given each wasm convenience method, when it is called with a fixture input, then its result equals the dispatch result; a Node script in wasm/tests/ proves this.
3. Given the Go cgo binding, when TestAgreement runs, then the TPD and Stability entry points are dispatched and a NoConvergence call returns the documented error.
4. Given a malformed shape (wrong length or wrong type), when each binding is called, then it returns its documented protocol error.
KEY_TAIL: SVERIF-FIX-R2-4-RELEASE-SCOPE-DOCS
TITLE: Classify release scope and align root docs with module exports
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D1.14, D1.16, D6.6). No ignored test to turn on. This row needs the owner's release-scope classification first (deferred in CUBICEOS-SVERIF-FIX-1-COEFFICIENT-PRECISION, Option 3): root re-export or module-only for the stability, saturation and Wilson bubble, dew and flash functions. Then make the src/lib.rs root docs and the PLAN.md scope cuts agree with the exports. Change no numerical code.
Files it may change: src/lib.rs, PLAN.md (owner authorization), tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the owner's classification, when src/lib.rs root docs are read, then every statement about root exports agrees with the actual exports; a Rust doctest or tests/sverif.rs test calls each function by the documented path.
2. Given PLAN.md scope cuts, when compared with spec/ and the module exports, then no implemented function is listed as deferred.
3. Given the head, when `cargo test --offline` runs, then all doctests pass.
