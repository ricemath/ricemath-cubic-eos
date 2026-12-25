start: reading repo; plan: Cargo features, lib.rs, keep.rs, gen_keep, sdist script, workflow, gate, docs
edited Cargo.toml, lib.rs, keep.rs gen; next build + ctypes + sdist script
maturin sdist works (python/pyo3/pyproject.toml); running sdist_install_check; then workflow, gate, docs
- 2026-12-25T04:38:06Z launcher: no commit for 66 s; 357 s elapsed. Files changed so far: docs/worker-notes/demand-7cb221b5fd2e46ea8817bc81c59bff10.md, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyrmathcubiceos/_native.py, python/tests/test_threads_four.py, tools/gen_keep.py, tools/python/sdist_install_check.sh.
workflow+gate steps added; next docs, README table, CHANGELOG, then run gate parts
fixing pyo3 tests/fmt; then run full gate
- 2026-12-25T04:42:36Z launcher: no commit for 62 s; 628 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-7cb221b5fd2e46ea8817bc81c59bff10.md, python/README.md, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, python/pyrmathcubiceos/_native.py, python/tests/test_threads_four.py.
gate fix: maturin required not skipped; rerunning gate
- 2026-12-25T04:44:52Z launcher: no commit for 63 s; 763 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-7cb221b5fd2e46ea8817bc81c59bff10.md, python/README.md, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_errors.rs, python/pyrmathcubiceos/_native.py, python/tests/test_threads_four.py.
