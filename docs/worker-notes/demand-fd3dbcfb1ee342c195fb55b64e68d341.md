I will inspect the existing executable documentation checks and page conventions.
I will add examples with values verified by the crate and a README link.
I will add or adapt focused coverage for displayed results, then run focused checks.
The checkout has `tests/doc_examples.rs`; no document execution script exists. I will use that Rust integration test pattern and `tools/check_pages.py` for page structure.
The page and README link are written. First focused run found Rust code examples differed from test bodies because standalone blocks use `unwrap`; I aligned tests to the displayed code.
The Python runner now executes all three page blocks against the crate C library and checks stdout. Its focused run passed all three.
Focused Rust tests (80), clippy, page checks, Python example execution, Ruff, rustfmt and shell syntax checks pass. The full gate remains for factory review as required by the time limit.
