# Worker notes: CUBICEOS-MUTANTS-6
Plan: read the named functions, write tests in tests/mutants_6_float_rachford_rice.rs (and cfg(test) modules for private functions),
document equivalent mutants in docs/mutants/6-float-rachford-rice.md, rerun cargo mutants if available, then tools/gate.sh.
- baseline cargo mutants started; wilson 4 mutants = equivalents already argued in 4-wilson.md (lines shifted +10)
- wrote 3 tests (float NaN bits, d2a_dt2 high-T error); all pass. Next: hand-mutate float 159 and mixing 405, then doc.
- doc written; running gate next
- 2026-12-07T17:51:47Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/6-float-rachford-rice.md, docs/worker-notes/demand-80ebf8e2dd464dbbba79a298e5c6cc14.md, tests/mutants_6_float_rachford_rice.rs.
- 2026-12-07T17:52:48Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/mutants/6-float-rachford-rice.md, docs/worker-notes/demand-80ebf8e2dd464dbbba79a298e5c6cc14.md, tests/mutants_6_float_rachford_rice.rs.
- 2026-12-07T17:53:48Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/mutants/6-float-rachford-rice.md, docs/worker-notes/demand-80ebf8e2dd464dbbba79a298e5c6cc14.md, tests/mutants_6_float_rachford_rice.rs.
- 2026-12-07T17:54:49Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/mutants/6-float-rachford-rice.md, docs/worker-notes/demand-80ebf8e2dd464dbbba79a298e5c6cc14.md, tests/mutants_6_float_rachford_rice.rs.
- 2026-12-07T17:55:49Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/mutants/6-float-rachford-rice.md, docs/worker-notes/demand-80ebf8e2dd464dbbba79a298e5c6cc14.md, tests/mutants_6_float_rachford_rice.rs.
- 2026-12-07T17:56:49Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/mutants/6-float-rachford-rice.md, docs/worker-notes/demand-80ebf8e2dd464dbbba79a298e5c6cc14.md, tests/mutants_6_float_rachford_rice.rs.
- gate GREEN after rustfmt; src unchanged vs base; cargo-mutants rerun needs approval here, not run. Done.
