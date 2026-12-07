# Worker notes: CUBICEOS-PYTHON-PYO3-PYRMCUBICEOS-1
Plan: new cargo package python/pyo3 (cdylib, pyo3 0.30.1 from the offline cache, abi3-py311), module pyrmcubiceos._native_pyo3.
Exception classes built at module init with the same names/bases/fields as python/pyrmcubiceos/_errors.py; one Rust fn maps crate Error to class+status as capi does.
Root Cargo.toml: workspace exclude only. gate.sh: one pyo3 step (build, clippy, tests).
Project rules: no pytest files; criteria proved by Rust tests in python/pyo3/tests/ that run python3.
- module builds; wrote python/pyo3/tests/pyo3_errors.rs (Rust tests that run python3); next: run them and add gate step
- 6 Rust tests pass (about 1 s); added gate pyo3 step; next: full gate run
- check_lints needs [lints] workspace=true: pyo3 Cargo.toml now has its own [workspace] with copied lint tables; rerunning gate
- 2026-12-07T20:07:15Z launcher: no commit for 60 s; 400 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
- 2026-12-07T20:08:17Z launcher: no commit for 60 s; 461 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
- 2026-12-07T20:09:23Z launcher: no commit for 62 s; 527 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
- 2026-12-07T20:10:29Z launcher: no commit for 61 s; 593 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
- 2026-12-07T20:11:34Z launcher: no commit for 60 s; 659 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
- 2026-12-07T20:12:40Z launcher: no commit for 64 s; 724 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
- 2026-12-07T20:13:44Z launcher: no commit for 60 s; 788 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
- 2026-12-07T20:14:46Z launcher: no commit for 60 s; 850 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bb9ce734f6fc4525b01bec527f7c48a7.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, tools/gate.sh.
