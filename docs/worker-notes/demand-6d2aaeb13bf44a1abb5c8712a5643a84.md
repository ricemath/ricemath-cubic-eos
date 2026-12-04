Implement the Excel Wilson, fugacity and flash adapters within the named Excel files.
Read repository rules and wrapper signatures, then write failing Node coverage before adapters.
Extend replay coverage to require every f64 member and validate all reference rows.
Run focused Excel checks and the project gate; preserve fixtures and dependency files.
Tests written first: direct member comparisons cover two inputs and range orientations; next build wasm to demonstrate the missing binding failure.
The first test fails naming missing wilson_pressure as intended. The active Rust toolchain lacks wasm; checking installed toolchains while implementing adapters.
All 16 adapters implemented with documented SI inputs and spills. Fixed strict test types and lint; building with installed toolchain 1.100.1 for runtime verification.
Focused part3 Node tests pass: all 16 bindings match direct wrapper members for two valid inputs, including column lists and row structs; module errors map to NUM.
Replay passes all 4097 f64 R rows with equal bits/errors and zero unbound rows; missing-binding negative checks name each wrapper member. Full gate continues.
Formatting and diff checks pass; only the three named Excel files plus the required worker notes differ from the starting checkout. Full gate has passed source lints and reached Rust tests.
Gate passed Rust tests, reports, no_std host tests, Clippy and docs; cross-target and binding checks continue without failures.
Gate stopped at Go staticcheck because its default cache is read-only. Rerun the unchanged gate with XDG_CACHE_HOME under /tmp; no source fix is needed.
Gate retry with writable cache passes Go staticcheck and golangci-lint with zero issues; remaining binding checks continue.
Go tests and race checks pass. Gate is building the Go cross-platform targets; no code changes needed.
- 2026-12-04T06:53:35Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: docs/worker-notes/demand-6d2aaeb13bf44a1abb5c8712a5643a84.md, excel/src/functions.ts, excel/tests/part3.test.ts, excel/tests/replay.test.ts.
