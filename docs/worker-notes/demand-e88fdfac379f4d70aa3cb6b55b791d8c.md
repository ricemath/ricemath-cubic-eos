Read repository rules and reproduce the binding documentation audit failure.
Inspect the audit generator and update the stale inventory through its supported writer.
Run the failing Rust test and focused checks for changed files; the whole gate is excluded by the session instructions.
Reproduced the exact failure in the named Rust test: the checked-in binding inventory is stale. Regenerated docs/sverif/binding-doc-audit.md using the existing --write command; next verify the inventory and all sverif tests.
The generated diff adds only the missing Go GeLnPhi inventory entry and records its actual missing labels. The audit checker and git diff --check pass. mw-test failed because its collection step passes pytest's --collect-only to Cargo; used the project's focused cargo test commands instead.
