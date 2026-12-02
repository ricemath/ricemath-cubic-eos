Implement the Go float helpers, EOS API, and reusable fixture replay in four Go files.
Start with tests that fail against the base, then preserve Rust checks and operation order.
Validate both precisions, saturation identities, deliberate mutation detection, and the project gate.
Keep fixture and seed files unchanged; the launcher owns commits.
Read Rust EOS, float, error, replay and saturation sources; CodeGraph index has zero files, so used direct reads. Saturation APIs are outside this row; test EOS identities using supplied saturation references.
Tests failed on missing base APIs before implementation. Implemented float checks, EOS operations, and O/X/P replay; all 456 rows pass in each precision with exact Rust error counts and worst errors. Adding property and guard coverage next.
Added critical-point, derivative, co-volume, validation-order, PR78 switch, reduced-term, and float-helper tests. Asked whether unavailable saturation APIs belong in this row; awaiting scope clarification.
