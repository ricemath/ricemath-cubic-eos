# Release workflows run to their end

- `cpan.yml`: each job that calls `cpanm` now installs it first and sets `PERL5LIB`.
- `maven.yml`: each job that uses Java now has the `actions/setup-java` step (Temurin 25). The script `java/use-jdk.sh` is removed.
- `c-release.yml`: the names `LIB_WASM_PACKAGE` and `LIB_REPLAY_EXAMPLE` are now defined.
- The other release workflows (`release.yml`, `npm.yml`, `wheels.yml`, `nuget.yml`) were read: no further fault found.
- New test `tests/workflow_programs.rs` checks these rules.
