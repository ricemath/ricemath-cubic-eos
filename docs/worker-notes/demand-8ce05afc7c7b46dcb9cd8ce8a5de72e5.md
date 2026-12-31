Investigate missing_tool_fails and the Perl gate failure after the base merge.
Keep the task scope to gate prerequisite detection and its regression tests.
Run focused Rust tests and affected gate checks; the full gate is reserved for the factory.
The failing test retains system PATH entries, allowing a real perlcritic to replace its removed fake; checking a fully isolated test PATH next.
Changed the regression fixture to copy only required shell utilities into its PATH; added present-tools and multiple-missing-tools cases. Running focused tests.
Focused Rust tests pass (6/6). The mw-test default selector passed an unsupported --collect-only to cargo; --full works. Node prerequisite checks found two setup-trace failures caused by the worker shell shim; investigating focused rerun without that injection.
