Continue the existing uncertainty implementation and preserve its acceptance criteria.
Check the retained bibliography and PHP generator findings against the current checkout.
Fix only the relevant source parts and generated documentation, then run focused checks.
The full gate is reserved for the factory under the session rules.
The bibliography check passes with the existing four Wilson missing-citation entries; PHP generator check reproduces the retained README mismatch. Next regenerate its page and verify the focused Rust/PHP checks.
Regenerated php/README.md; the only content change restores the generator's missing-name list. Bibliography, PHP generation, pages, specs, number forms and PHP coverage pass. The PHP page example needs the C shared library path; next build the library and rerun it.
The mw-test wrapper fails on Cargo's unsupported --collect-only option; focused tests are running directly with offline locked Cargo and two jobs. Lint standard checks and cargo fmt pass; no Rust implementation or fixture changes are needed for these findings.
