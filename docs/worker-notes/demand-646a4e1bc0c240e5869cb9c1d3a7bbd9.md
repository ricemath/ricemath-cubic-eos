Update the four named language pages so installation and use come first.
Move build validation details into Technical notes and preserve commands and examples.
Adjust existing text expectations and run the page checks and focused language tests.
The full gate is deferred to the factory as required by the session budget.
Read the repository rules and the four pages; existing notes cover three pages, while XLL lacks notes and a footer. Added focused Rust assertions before editing the pages.
The three new Rust assertions failed on the original text as intended. Updated all four pages and the Excel test title; page checker and its self-test now pass. Running Rust documentation tests and building wasm for the Node documentation tests.
The documentation example tests passed. The word assertion initially matched “gateway”; corrected it to require a word boundary. The first preservation comparison received truncated captured output; checking redirected base files next.
Rust page tests, repository-page tests, Clippy and all four Node documentation tests pass. Redirecting git show to files avoids output truncation; all code blocks, table rows, function headings, navigation and existing footers match the base. Moved XLL ABI declarations under Technical notes and linked installation to its build commands.
Excel ESLint, Prettier and strict TypeScript checks pass. Native C library built; compiling the Octave gateway for its two documentation tests and the Windows C library for the XLL harness. Full gate remains delegated to the factory by the session instruction.
Octave documentation tests pass (2/2); Rust MATLAB documentation and user-page tests also pass. Final preservation comparison passes for all four pages. Running the XLL cross-build and harness from the existing gate steps; no full gate was started.
The first attempt to stream selected gate lines into Bash failed because captured long lines were truncated. Re-running the unchanged steps via redirected temporary output, which preserves their full text.
All edits are complete and the final page checker and diff whitespace check pass. The XLL warning-enabled cross-build is still running before its documentation harness; the full gate is left for the factory.
Finished: XLL cross-build and Wine harness pass (76 function rows and example match; 0 failures). All focused Rust, Node, Octave, page, formatting and lint checks pass. No full gate run in this session; the factory must confirm criterion 6 with GATE GREEN.
