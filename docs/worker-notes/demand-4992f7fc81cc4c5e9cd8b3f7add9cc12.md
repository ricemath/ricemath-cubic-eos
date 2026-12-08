# Worker notes demand-4992f7fc81cc4c5e9cd8b3f7add9cc12
Plan: recheck open SVERIF findings after R3 fix rows; un-ignore tests, run cargo test --test sverif,
update docs/sverif/report.md (statements, findings, last SVERIF line), rewrite followups.md, run gate.
- read report/followups; no #[ignore] left in tests/sverif.rs; running sverif tests and listing R3 changes
- cargo test --offline --test sverif: 44 passed, 0 ignored (1.10s). Checking coverage of fresh tsv and binding tests
