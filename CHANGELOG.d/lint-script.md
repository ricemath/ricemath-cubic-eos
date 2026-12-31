# Lint script

- `tools/lint.sh` lints the languages other than Rust and Python; with no argument only the languages that the branch changed. The gate runs `sh tools/lint.sh --all`.
- Ada gate regression tests check `gnatcheck` through the lint script, including successful checks, findings, and a missing tool on an isolated PATH.
