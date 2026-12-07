# Worker notes: CUBICEOS-PYTHON-PYO3-PYRMCUBICEOS-1
Plan: new cargo package python/pyo3 (cdylib, pyo3 0.30.1 from the offline cache, abi3-py311), module pyrmcubiceos._native_pyo3.
Exception classes built at module init with the same names/bases/fields as python/pyrmcubiceos/_errors.py; one Rust fn maps crate Error to class+status as capi does.
Root Cargo.toml: workspace exclude only. gate.sh: one pyo3 step (build, clippy, tests).
Project rules: no pytest files; criteria proved by Rust tests in python/pyo3/tests/ that run python3.
- module builds; wrote python/pyo3/tests/pyo3_errors.rs (Rust tests that run python3); next: run them and add gate step
- 6 Rust tests pass (about 1 s); added gate pyo3 step; next: full gate run
- check_lints needs [lints] workspace=true: pyo3 Cargo.toml now has its own [workspace] with copied lint tables; rerunning gate
