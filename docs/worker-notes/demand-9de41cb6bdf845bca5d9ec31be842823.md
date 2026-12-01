Implement the public-function rustdoc section checker and permanent gate checks.
Read the repository scope, provenance, and lint rules before changing code.
Prove rejection and acceptance behavior with Rust integration tests, then run the full gate.
Keep fixture data and unrelated implementation files unchanged.
Rust integration tests failed as expected before the checker existed; implementation now detects six undocumented additions. Existing cargo doc gate already denies warnings.
All four focused Rust tests pass in under one second; added six missing Usage/See also sections and wired the checker into the gate. Formatting the script before full validation.
An added edge case caught Result detection stopping at parentheses in a generic Fn bound. Fixed generic scanning; focused tests pass, rerunning the gate against the final implementation.
Full gate passed lint, default-feature integration tests, all 44 doctests, and validation-report comparison; waiting for no_std tests and warning-denied documentation generation.
Complete: tools/gate.sh ended GATE GREEN, including default/no_std tests, 44 doctests in each mode, warning-denied cargo doc, and the microcontroller build. No lint exceptions added.
