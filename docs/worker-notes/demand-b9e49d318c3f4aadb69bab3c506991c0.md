Start: fix gate AUnit step; review says aunit.gpr not found and run_tests.adb not found in sources.
- 2026-12-26T09:41:30Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-b9e49d318c3f4aadb69bab3c506991c0.md.
Cause: -eI3 switch (multi-unit index) in gprbuild line; removed. Next: build+run tests.
Fixed: removed -eI3; fugacity_tests Close scale; 37 Ada tests pass; gate node tests pass. Next: lint_standard test, commit.
