Implement the Go float helpers, EOS API, and reusable fixture replay in four Go files.
Start with tests that fail against the base, then preserve Rust checks and operation order.
Validate both precisions, saturation identities, deliberate mutation detection, and the project gate.
Keep fixture and seed files unchanged; the launcher owns commits.
Read Rust EOS, float, error, replay and saturation sources; CodeGraph index has zero files, so used direct reads. Saturation APIs are outside this row; test EOS identities using supplied saturation references.
Tests failed on missing base APIs before implementation. Implemented float checks, EOS operations, and O/X/P replay; all 456 rows pass in each precision with exact Rust error counts and worst errors. Adding property and guard coverage next.
Added critical-point, derivative, co-volume, validation-order, PR78 switch, reduced-term, and float-helper tests. Asked whether unavailable saturation APIs belong in this row; awaiting scope clarification.
Race tests pass. Deliberately multiplied OmegaA by 1+2^-40: TestReplayF64 failed O/X checks (OmegaA worst about 4096 eps); restored immediately. Lint identified function size, complexity, and required Rust-style wrapper spellings; split helpers and documented naming exceptions.
First gate stopped at exception-baseline enforcement for Rust-style underscore wrapper names. Kept Go lint standard intact by using unexported ln1p/mulAdd names; rerunning lint and gate. Full requested scope also conflicts with the 400-line cap and absent saturation API.
Named EOS API and typed replay adapters now pass race tests and golangci-lint (0 issues); full gate rerun in progress. Current four Go files total 676 lines; owner decision needed on fixed 400-line budget versus complete replay/property coverage and on saturation scope.
Full gate has passed lint, Rust tests (including existing saturation tests), no_std tests and docs; remaining build/Go steps are running. Wrote NEEDS_OWNER.json with three scope/budget options; recommend named EOS API with saturation deferred and a 700-line budget.
Gate reached Go staticcheck, then failed because its default cache is read-only. Re-running unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp; no source or configuration workaround.
