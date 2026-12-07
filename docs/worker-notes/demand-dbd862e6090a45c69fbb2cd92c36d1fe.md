# demand-dbd862e6 notes
Fix pyright reportArgumentType at tools/sverif/fresh_points.py:231 (object passed to d2a_scale(case: dict)).
Plan: narrow type of the value, run pyright and gate.
- 2026-12-07T21:50:01Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:51:02Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- switched to assert isinstance (ruff TRY003/EM102 on raise); gate GREEN; done
