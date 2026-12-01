# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source rules, the fixture rule, the one-file-set-per-row rule,
the citation rule and the lint standard. They apply to every task here and override convenience.

Short form: never type a fixture value; port no code of `thermo`, `feos` or another EOS library; copy no
component data table; a function row edits only its own module, test and spec files; put a new file in a folder,
never in the repository root; never write a citation locator you did not read; this crate follows lint
standard v1 (`tools/lint/`), no `#[allow]`, no `# noqa`; this repository has no Python tests (prove each
criterion with Rust tests); do not publish or push; keep `tools/gate.sh` green (`GATE GREEN`).
