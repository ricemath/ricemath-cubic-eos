Recheck the independent verification report against current tests and commands.
Read the plan, source rules, verification criteria, report, and follow-ups first.
Record reproducible evidence, preserve source limits, and update the grade without changing implementation code.
Run focused verification checks; the factory owns the full gate run.
Read the prior report and repair ledger; fresh vectors and new binding tests need reruns, while documentation and full comparison audits remain explicitly incomplete. Started focused Rust checks.
Focused baseline passed: sverif 52 tests, C witness 4 tests, Go pure package tests, fixture/spec/basic checks, and binding documentation inventory. Inventory confirms 787 fresh rows per precision but fresh stability rows cover only SRK/PR; checking generator reproducibility next.
Updated report statements from measured checks: closed six numerical/property/binding rows; retained B for 18 incomplete or skipped statements including the current-head factory gate. Replacing the obsolete historical follow-ups with current open work and an exact ledger check.
- 2027-01-01T05:26:16Z launcher: no commit for 61 s; 335 s elapsed. Files changed so far: CHANGELOG.d/sverif-5-recheck.md, docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-cec83f99b14c4af8b2e82d30a7a05e6e.md.
Fresh regeneration reproduced all 1574 numerical rows without writing fixtures despite different installed reference-package versions. eos tests and no_std check passed. Historical ledger test failed as expected after report status changes; replaced its obsolete minimum count with exact open-row set equality and grade consistency checks. Corrected a heredoc delimiter collision before applying the edit.
