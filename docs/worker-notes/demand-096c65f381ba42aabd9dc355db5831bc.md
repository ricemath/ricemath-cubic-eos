I will inspect the repository rules and the failing lint-script tests.
I will reproduce and fix the executable-file-busy failure within the lint harness scope.
I will run focused Rust tests and applicable lint checks; the factory will run the full gate.

Inspection: each test has its own temporary directory; the harness copies shell executables immediately before spawning them. I am checking the focused tests before replacing writable executable copies with utility links.
Changed isolated_path to link selected system utilities instead of copying executable bytes; the two initial baseline runs passed, consistent with an intermittent launch failure. Focused tests, repetition, and Rust lint checks are next.
Validation: all six lint_script tests passed with RICEMATH_REPO_TESTS=1; targeted Clippy with warnings denied, rustfmt, and both exact-number checker modes passed. mw-test could not run Rust tests because it supplied --collect-only to Cargo; direct Cargo verification is used.
Finished: the utility-link fix passed 20 additional parallel runs (120 tests); all scoped checks are green. The full gate is deferred to the factory as required.
