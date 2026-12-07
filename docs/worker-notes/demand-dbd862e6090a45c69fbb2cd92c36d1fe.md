# demand-dbd862e6 worker notes
Plan: extend tools/sverif/fresh_points.py to emit fresh oracle rows for saturation/stability/RR functions in f32+f64,
regenerate tests/sverif/generated/fresh_points.tsv, add range/regime coverage + low-pressure limit tests in tests/sverif.rs.
Why: task CUBICEOS-SVERIF-FIX-R3-2 (F2 findings).
- 21:36 patching fresh_points.py: wilson saturation (4 fns) + mixture_d2a_dt2 rows, scale column
- 21:37 generator ok for wilson sat + d2a; next: rust evaluate + scale column
- 21:38 sverif 25 pass (coverage + low-pressure limit tests added); running gate. Remaining: RR, wilson_vapor_fraction, saturation_*, bubble/dew, tpd, stability, vector elements, decreasing-p rows -> continuation
- 2026-12-07T21:40:11Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:41:12Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:42:13Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:43:13Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:44:14Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:45:14Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:46:15Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:47:16Z launcher: no commit for 60 s; 695 s elapsed. Files changed so far: docs/worker-notes/demand-dbd862e6090a45c69fbb2cd92c36d1fe.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 21:47 GATE GREEN. Stopping at module boundary: PARTIAL; continuation needs RR, wilson_vapor_fraction, saturation_pressure/temperature/z, bubble/dew_pressure, tangent_plane_distance, stability_test rows, all vector elements of z_roots/ln_phi/mixture_params, decreasing-pressure fresh rows.
