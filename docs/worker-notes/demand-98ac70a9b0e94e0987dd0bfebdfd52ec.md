# Worker notes: CUBICEOS-SVERIF-FIX-R2-4-RELEASE-SCOPE-DOCS (merge resolution)

Plan: resolve the merge conflict in tests/sverif.rs keeping both sides' tests,
then check that src/lib.rs root docs still match exports, run cargo test and tools/gate.sh.
No numerical code changes. PLAN.md alignment is a separate row (owner hint).

- started: reading conflict markers in tests/sverif.rs
- resolved the one conflict: kept HEAD's two module-path tests and the merged F2 matrix tests; the
  fugacity/mixing imports now live once at file scope (were duplicated in HEAD's fn). Next: cargo test.
