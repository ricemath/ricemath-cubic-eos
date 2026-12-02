I will inspect the existing Go residual, roots, and volume port and its tests.
This attempt addresses the post-check finding: reduce the change to 400 added lines.
I will preserve the public API, fixture replays, and input validation coverage.
I will run focused Go tests and the declared project gate after the reduction.
The six Go files total 624 lines; shared replay adapters and the authorized property-test scope cut will bring them below 400.
Reduced duplicated mixture replay setup and root branches; retained every fixture replay and residual error-order test.
The initial focused rerun used the repository root instead of the Go module; corrected with go -C go and started full verification.
Focused race tests passed; the gate reached Go lint but hit a read-only staticcheck cache, so I am rerunning with temporary writable caches.
Finished: focused race tests and the full gate passed (GATE GREEN); 391 Go lines plus 9 required note lines meet the 400-line budget.
