# Bibliography register

Every public function shows its sources and its method. The statement must be true, so a gap stays
visible until it is closed.

## Files

* `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data were
  checked and the date, or "no". It proves the publication data, not that the work was read.
* `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`;
  `refs` = list of `{ work, locator, read, via, role }`; `note`.
  `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`.
  `role` is formula, algorithm, constants, range or see-also.
* `kind` is published (a correlation or standard), textbook, derived (this repository derives it), definition
  (a definition or simple helper), algorithm, constants, or same-as (a bulk, `_u`, `_into` or typed form;
  `of` = the plain function; no refs).
* `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the
  derivation or the source.
* `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation from stated
starting equations in its section; or another kind with one ref that has a locator and `read` direct or via; or
same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read: none`
and `locator: "missing"`.

## Tool

`python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the
`# References` part of each rustdoc, one Sources line for each function in `docs/pages/functions.md` and the
counts line of `README.md`. `--check` (a step of `tools/gate.sh`) fails with the name and what to write when a
public function has no entry and is not in the gap list, a complete function is in the gap list, a gap name is
not in `first-gaps.txt`, a name does not exist in `src/`, a ref names no work, `via` or a heading is missing, a
direct or via ref has no locator, a spec citation of a registered work has no `work:` key or reads more than the
register, or a written file differs from what `--write` gives. Tests: `tests/bibliography/main.rs`.

Closing a gap also changes the generated counts in `README.md`. Keep that counts update with the
register and method changes: restoring the previous counts makes `--check` fail.
