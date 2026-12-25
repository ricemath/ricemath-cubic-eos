#!/usr/bin/env python3
"""Check that the text a user reads has no words from the work on the library.

Fails, with file and line, on:
  - `plan row` and `plan rows`;
  - a task name: `CUBICEOS-` and at least three more words in capitals joined by `-`;
  - `Row ` or `task ` before a word in capitals that starts with `CUBICEOS-`.

Scanned: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments of src/. Fenced code blocks in Markdown are skipped.

Not scanned: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/
(COBOL names such as RM-...-OK are real names there).

Usage: python3 -I tools/check_user_text.py [--self-test] [ROOT]
Standard library only.
"""

import pathlib
import re
import sys

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bCUBICEOS(?:-[A-Z0-9]+){3,}\b"), "task name"),
    (re.compile(r"\b(?:Row|task) CUBICEOS-[A-Z0-9-]*"), "task name after Row or task"),
]

CITATION = re.compile(r"^\s*-?\s*(?:source|via|read|locator|note):")

# Work notes in docs/ that no page links to. Each entry: path relative to the root, and the reason.
WORK_NOTES = {
    "docs/worker-notes/demand-9e56441c3be34734873cf6e5406b51db.md": "worker run notes; no page links to it",
}


def check_line(text, where, lineno, problems):
    for pattern, label in PATTERNS:
        if pattern.search(text):
            problems.append(f"{where}:{lineno}: {label}: {text.strip()[:120]}")


def scan_markdown(path, root, problems):
    where = path.relative_to(root).as_posix()
    fenced = False
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            check_line(line, where, lineno, problems)


def scan_spec(path, root, problems):
    where = path.relative_to(root).as_posix()
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if CITATION.match(line):
            check_line(line, where, lineno, problems)


def scan_rust(path, root, problems):
    where = path.relative_to(root).as_posix()
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith("///") or stripped.startswith("//!"):
            check_line(stripped, where, lineno, problems)


def collect(root):
    problems = []
    md_files = []
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            md_files.append(root / name)
    md_files += sorted(root.glob("*/README.md"))
    md_files += sorted((root / "docs").glob("*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        md_files += sorted(p for p in (root / folder).rglob("*.md") if p.is_file())
    for path in md_files:
        if WORK_NOTES.get(path.relative_to(root).as_posix()) is None:
            scan_markdown(path, root, problems)
    for path in sorted((root / "spec").glob("*.yaml")):
        scan_spec(path, root, problems)
    for path in sorted((root / "src").rglob("*.rs")):
        scan_rust(path, root, problems)
    return problems


def self_test():
    failures = []

    def expect(text, fails):
        found = []
        check_line(text, "x", 1, found)
        if bool(found) != fails:
            failures.append(f"expected fails={fails} for: {text}")

    expect("the text of the plan row", True)
    expect("see the plan rows", True)
    expect("  - source: \"named by the Plan Row\"", True)
    expect("works for CUBICEOS-PAGES-SAY-WHAT-A-USER-CAN-DO", True)
    expect("see CUBICEOS-SVERIF-FIX-R3-2 for the rows", True)
    expect("Row CUBICEOS-PAGES-X", True)
    expect("the task CUBICEOS-PAGES-X", True)
    expect("RM-COMPUTE-OK is a COBOL name", False)
    expect("the CUBICEOS-API-ONE code", False)
    expect("the text of the plan", False)
    if failures:
        for failure in failures:
            print(f"check_user_text self-test: {failure}", file=sys.stderr)
        return 1
    print("check_user_text self-test: ok")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    args = [a for a in argv if not a.startswith("--")]
    root = pathlib.Path(args[0] if args else ".").resolve()
    problems = collect(root)
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
