Plan: read src/envelope.rs, add critical-point solver + joined envelope in it; new generator tools/oracle_cp/, new fixtures; tests/envelope_critical.rs.
- 2026-12-23T01:51:39Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-430bab598df74fbea02f25af4e88e437.md.
- 2026-12-23T01:52:40Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-430bab598df74fbea02f25af4e88e437.md.
- 2026-12-23T01:53:41Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-430bab598df74fbea02f25af4e88e437.md.
- critical point in (T,V) via mu derivatives (Jacobi eigen + cubic condition), joined envelope in src/envelope.rs; fixtures tests/data/critical.tsv from tools/oracle/gen_critical.py (new). Next: write code, test.
- critical_point works (pure PR gives tc,pc to 1e-9; binary 389.6K 81.6bar). Next: full_phase_envelope joined branches + maxima refinement, generator, tests, spec, provenance.
