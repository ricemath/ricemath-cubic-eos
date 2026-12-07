# Release 0.1.0 owner checklist

Version 0.1.0 is prepared but not published. The owner performs the first publish.
This preparation keeps `publish = false` and runs no publish command or tag command.

1. Remove `publish = false` from `Cargo.toml` when ready to publish.
2. Run `nice -n 10 tools/gate.sh`; require exit 0 and final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the package contents.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish` for the first release.
6. Tag the published release `v0.1.0` with `git tag v0.1.0`.

## Package contents from the preparation run

Command: `cargo package --offline --locked --list` (with `publish = false` still set).
The exact command above refused the uncommitted working tree. Because this preparation
cannot commit, the successful capture used `cargo package --offline --locked --list --allow-dirty`.
The list below is that command's stdout; warnings are not package entries.
Both `tests/fixtures/` and `tools/` are included, as shown by their entries below.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-c96049488b4846f99f1708fb7eb028a0.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/eos.yaml`
- `spec/flash.yaml`
- `spec/fugacity.yaml`
- `spec/mixing.yaml`
- `spec/rachford_rice.yaml`
- `spec/residual.yaml`
- `spec/roots.yaml`
- `spec/volume.yaml`
- `spec/wilson.yaml`
- `src/eos.rs`
- `src/error.rs`
- `src/flash.rs`
- `src/float.rs`
- `src/fugacity.rs`
- `src/lib.rs`
- `src/mixing.rs`
- `src/rachford_rice.rs`
- `src/residual.rs`
- `src/roots.rs`
- `src/volume.rs`
- `src/wilson.rs`
- `tests/common/mod.rs`
- `tests/eos.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/flash.rs`
- `tests/fugacity.rs`
- `tests/mixing.rs`
- `tests/rachford_rice.rs`
- `tests/replay_guard.rs`
- `tests/residual.rs`
- `tests/roots.rs`
- `tests/volume.rs`
- `tests/wilson.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`
- `tools/oracle/routex.py`

## crates.io package

The `include` key of `Cargo.toml` now sets the package contents. The list in the previous
section was made before that key existed; this section replaces it.

Output line of the gate step `crates.io package: file list and size`:

    crates.io package: 65 files, archive 227352 bytes

Extra paths (tuple `EXTRA` of the gate step): none. Each data file that a packed test reads
is under `tests/`.

Left-out files (`"!/..."` entries at the end of `include`). Each one checks the repository,
not the functions of the crate, and does not build or pass in the packed copy:

- `tests/doc_examples.rs`: reads `docs/metadata.toml` and `docs/guide/`, and checks that the
  link targets of the README and the guide exist.
- `tests/fn_docs.rs`: runs `tools/lint/check_fn_docs.py` and reads `tools/gate.sh`.
- `tests/lint_standard.rs`: reads `tools/lint/baseline.txt` and `tools/gate.sh`, and runs
  `tools/lint/*.py`.
- `tests/sverif.rs`: runs the oracle generators in `tools/oracle`.
- `examples/validation_report.rs`: its test reads `docs/validation-report.json`.

Trusted publishing, after the owner publishes the first version by hand:

1. crates.io: open the crate settings of `ricemath-cubic-eos`, section Trusted Publishing, and
   add: repository `ricemath/ricemath-cubic-eos-rust`, workflow `release.yml`, environment
   `crates-io`.
2. GitHub: in the repository settings, make the environment `crates-io` with required
   reviewers.
3. Later versions: push a tag `v<version>` that equals the version of `Cargo.toml`. The
   workflow `.github/workflows/release.yml` publishes nothing for a version that is on
   crates.io.

Proof of the packed files (run once, 2026-12-07, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.80s``
- `cargo test --offline` in a copy of `package/ricemath-cubic-eos-0.1.0/` (extracted from the
  `.crate` file of the cargo target folder) in a new temporary folder outside the repository,
  last line: `all doctests ran in 0.94s; merged doctests compilation took 0.87s`
  (exit 0; every `test result` line is `ok`). The temporary folder is removed.
