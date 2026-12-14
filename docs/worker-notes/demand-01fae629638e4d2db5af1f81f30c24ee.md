I will read the gate and workflow setup to find missing prerequisites.
I will keep changes in the workflow files unless the gate has an error.
I will add prerequisite checks, then run focused checks and the full gate.
I will record results and any limits here.
The setup omits setuptools, wheel, Python venv support, and the separate pyo3 lockfile fetch. I will test these gaps before changing setup.
The new test failed on setuptools before the fix. Setup now pins pip, setuptools, wheel and Node, installs Python headers and venv support, and fetches both lockfiles. System packages use one dated Ubuntu snapshot. I am checking removal cases for each provider.
All setup removal tests pass. The full gate is running offline. The checker covers installed tools, Perl and JavaScript modules, Rust targets, and both Cargo.lock files. Shell and Node syntax checks pass.
