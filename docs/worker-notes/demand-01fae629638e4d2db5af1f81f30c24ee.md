I will read the gate and workflow setup to find missing prerequisites.
I will keep changes in the workflow files unless the gate has an error.
I will add prerequisite checks, then run focused checks and the full gate.
I will record results and any limits here.
The setup omits setuptools, wheel, Python venv support, and the separate pyo3 lockfile fetch. I will test these gaps before changing setup.
The new test failed on setuptools before the fix. Setup now pins pip, setuptools, wheel and Node, installs Python headers and venv support, and fetches both lockfiles. System packages use one dated Ubuntu snapshot. I am checking removal cases for each provider.
All setup removal tests pass. The full gate is running offline. The checker covers installed tools, Perl and JavaScript modules, Rust targets, and both Cargo.lock files. Shell and Node syntax checks pass.
Version inventory: Rust 1.100.1 (cargo, rustfmt, clippy; thumbv7em-none-eabihf, wasm32-unknown-unknown, x86_64-pc-windows-gnu), Node 22.22.1, Go 1.26.11.
Python installs: pip 25.1.1, setuptools 78.1.1, wheel 0.46.3, ruff 0.17.6, pytest 9.2.0, miss_hit 0.9.44 (mh_style, mh_lint, mh_metric).
JavaScript installs: TypeScript 5.9.3, ESLint 9.39.1, Prettier 3.6.2, typescript-eslint 8.48.1, @types/node 22.19.1.
Go installs: gofumpt 0.8.0, goimports 0.31.0, staticcheck 0.8.2, golangci-lint 2.15.0.
System package versions come from Ubuntu snapshot 20261201T000000Z: binutils, build-essential, clang-tidy, cppcheck, gcc-mingw-w64-x86-64, libffi-platypus-perl, octave-dev, libperl-critic-perl, libtest2-suite-perl, octave, perltidy, wine, wine64, python3-dev, python3-pip, python3-venv.
Runner tools: bash and shell builtins; Perl, podchecker, prove, Python; git, find, sort, cmp, sed, diff, awk, grep, tar, mktemp, basename, wc, mkdir, cp, rm, nice. No added cargo tool is needed. Cargo.lock and python/pyo3/Cargo.lock are fetched.
The checker also finds tracked Cargo.lock files, so a new lockfile needs a setup fetch. All 114 prerequisite tests pass in about six seconds. The full gate has reached the Rust tests.
Final focused checks pass: bash syntax, Node syntax, prerequisite regressions, and git diff --check. No library or gate step was changed. The full gate is still compiling Rust tests.
Rust workspace tests are passing. The first full gate run continues through the examples and language bindings. The focused suite remains green after the final checker edits.
The full offline gate continues. No failing check has been reported.
The full offline gate continues. No failing check has been reported.
The full offline gate continues. No failing check has been reported.
The full offline gate continues. No failing check has been reported.
The first gate run stopped at staticcheck because the shared home cache is read-only. I will rerun the unchanged gate with XDG_CACHE_HOME under target/. This is a local sandbox limit, not a setup error.
The gate rerun continues with a writable local cache. No new fault has been reported.
The gate rerun continues with a writable local cache. No new fault has been reported.
The gate rerun continues with a writable local cache. No new fault has been reported.
The gate rerun continues with a writable local cache. No new fault has been reported.
Go lint, race tests and cross builds passed. The gate stopped when git archive produced input that tar rejected. I will check the command wrapper and rerun with the system git if that is the cause.
The Git wrapper truncates the binary archive to 12 KB; system Git returns the complete 1 MB archive. The unchanged gate is rerunning with system Git for the read-only archive operation and a writable cache.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
The gate continues with local environment fixes. No gate step is skipped or weakened.
Every gate section passed through XLL lint. Wine could not create its socket directory under the read-only runtime path. I am checking a writable XDG_RUNTIME_DIR under target/ before the final gate rerun.
- 2026-12-14T19:08:35Z launcher: no commit for 60 s; 1159 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-01fae629638e4d2db5af1f81f30c24ee.md.
The Python package tests passed (214), including the clean-build hook. Wheel build/install/replay, pyo3 build/lint/tests, Perl (709), MATLAB/Octave, Excel (22), and XLL cross build/lint all passed.
Wine selects /run/user/1000/wine even with writable XDG_RUNTIME_DIR and TMPDIR. That directory is read-only in this sandbox. The final Wine harness cannot run here, so no GATE GREEN result is claimed.
Final result: all requested code and prerequisite tests are written. The 114 Node prerequisite tests and syntax checks pass. Ubuntu 24.04 setup installation needs network access and the final Wine harness needs a writable runtime directory. No library file, fixture, or gate step changed. The launcher handles commits.
