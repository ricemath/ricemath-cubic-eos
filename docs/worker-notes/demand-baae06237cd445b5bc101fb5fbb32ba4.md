Implement the six-file Perl distribution and append its checks to the project gate.
Add the required Perl quality rule without changing existing project policy.
Start with the failing distribution test, then verify syntax, lint, packaging and the full gate.
Keep changes within the task paths; the launcher handles commits.
Confirmed the new test fails without MANIFEST; wrote the six dist files and quality rule, now adding gate checks.
