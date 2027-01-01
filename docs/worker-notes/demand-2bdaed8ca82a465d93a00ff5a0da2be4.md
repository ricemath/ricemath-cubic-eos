Continue the existing uncertainty implementation and preserve its acceptance criteria.
Check the retained bibliography and PHP generator findings against the current checkout.
Fix only the relevant source parts and generated documentation, then run focused checks.
The full gate is reserved for the factory under the session rules.
The bibliography check passes with the existing four Wilson missing-citation entries; PHP generator check reproduces the retained README mismatch. Next regenerate its page and verify the focused Rust/PHP checks.
Regenerated php/README.md; the only content change restores the generator's missing-name list. Bibliography, PHP generation, pages, specs, number forms and PHP coverage pass. The PHP page example needs the C shared library path; next build the library and rerun it.
The mw-test wrapper fails on Cargo's unsupported --collect-only option; focused tests are running directly with offline locked Cargo and two jobs. Lint standard checks and cargo fmt pass; no Rust implementation or fixture changes are needed for these findings.
All 156 focused core tests passed, including uncertainty forms, unchanged plain results, README user checks, sverif and documentation examples. The C library build passed; rerunning PHP page validation with its explicit library path and checking C page examples next.
Clippy with warnings denied passed. PHP generator and executable page checks, bibliography, specs, number forms, pages, lint and formatting all pass; the factory snapshot has saved the regenerated page. C page example validation is still running.
Completed: regenerated the PHP page; all 158 focused Rust/C page tests passed, PHP coverage and executable page passed, and bibliography/generator/docs/specs/number-forms/lint/fmt/clippy checks passed. The full gate was deliberately left to the factory as required; no implementation, fixture, dependency or test behavior changed.
