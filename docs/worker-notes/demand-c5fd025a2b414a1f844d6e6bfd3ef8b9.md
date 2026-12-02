Implement the nine remaining C adapters with stack scratch space and existing error-detail handling.
Read the plan and C boundary conventions; add f64/f32 tests before implementation.
Keep changes within the two task files plus this required work record.
Run focused C API tests and the declared gate; leave changes on disk for the launcher.
- 2026-12-02T09:25:21Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/worker-notes/demand-c5fd025a2b414a1f844d6e6bfd3ef8b9.md.
Added all f64/f32 test groups first; confirmed missing C functions and flash types fail compilation. Implemented adapters using existing export and error conventions; running focused tests next.
All 40 C API tests pass in 0.01 s. Gate caught one float comparison in a test; replaced it with an explicit case flag and rerunning the gate.
Gate has passed formatting, Clippy and the counted lint baseline, workspace tests and validation-report comparison; no_std checks are running. Verified 27 paired export declarations and fewer than 400 added lines.
Gate exited 0 with GATE GREEN. Supplemental no-default-features host command cannot build standalone C artifacts without a panic handler; --no-default-features --lib succeeds with all 37 unit tests.
Complete: nine paired adapters, flash constants/layout/converters, all requested test groups and the sole adapter lint exception are implemented; 40 default C API tests pass. No core signature changes or fixture edits; ready for launcher snapshot.
