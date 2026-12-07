# Worker notes demand-12f56ee1

Plan: gate fails on a diff hunk in the tests (assert_eq on wilson_bubble_temperature with Err(missing())).
Run tools/gate.sh, find which check rejects it, fix the test file only, keep mutant doc, commit.
- ran rustfmt on tests/mutants_4_wilson.rs (gate failed on fmt diff only); rerunning gate
