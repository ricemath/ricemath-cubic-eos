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

PATTERNS: list[tuple[re.Pattern[str], str]] = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bCUBICEOS(?:-[A-Z0-9]+){3,}\b"), "task name"),
    (re.compile(r"\b(?:Row|task) CUBICEOS-[A-Z0-9-]*"), "task name after Row or task"),
]

CITATION = re.compile(r"^\s*-?\s*(?:source|via|read|locator|note):")

# Work notes in docs/ that no page links to. Each entry: path relative to the root, and the reason.
WORK_NOTES: dict[str, str] = {
    "docs/worker-notes/demand-9e56441c3be34734873cf6e5406b51db.md": (
        "worker run notes; no page links to it"
    ),
}


def check_line(text: str, where: str, lineno: int, problems: list[str]) -> None:
    """Append one problem for each forbidden pattern found on the line."""
    for pattern, label in PATTERNS:
        if pattern.search(text):
            problems.append(f"{where}:{lineno}: {label}: {text.strip()[:120]}")


def scan_markdown(path: pathlib.Path, root: pathlib.Path, problems: list[str]) -> None:
    """Check a Markdown file, skipping fenced code blocks."""
    where = path.relative_to(root).as_posix()
    fenced = False
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            check_line(line, where, lineno, problems)


def scan_spec(path: pathlib.Path, root: pathlib.Path, problems: list[str]) -> None:
    """Check only the citation fields of a spec file."""
    where = path.relative_to(root).as_posix()
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if CITATION.match(line):
            check_line(line, where, lineno, problems)


def scan_rust(path: pathlib.Path, root: pathlib.Path, problems: list[str]) -> None:
    """Check the doc comments of a Rust file."""
    where = path.relative_to(root).as_posix()
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith(("///", "//!")):
            check_line(stripped, where, lineno, problems)


def markdown_files(root: pathlib.Path) -> list[pathlib.Path]:
    """List the Markdown files that users read, minus the listed work notes."""
    names = [root / name for name in ("README.md", "CHANGELOG.md") if (root / name).is_file()]
    names += sorted(root.glob("*/README.md"))
    names += sorted((root / "docs").glob("*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        names += sorted(p for p in (root / folder).rglob("*.md") if p.is_file())
    return [p for p in names if WORK_NOTES.get(p.relative_to(root).as_posix()) is None]


def collect(root: pathlib.Path) -> list[str]:
    """Run every scan and return the problems found."""
    problems: list[str] = []
    for path in markdown_files(root):
        scan_markdown(path, root, problems)
    for path in sorted((root / "spec").glob("*.yaml")):
        scan_spec(path, root, problems)
    for path in sorted((root / "src").rglob("*.rs")):
        scan_rust(path, root, problems)
    return problems


def self_test() -> int:
    """Check the patterns on known good and known bad lines."""
    failures: list[str] = []

    def expect(text: str, *, fails: bool) -> None:
        found: list[str] = []
        check_line(text, "x", 1, found)
        if bool(found) != fails:
            failures.append(f"expected fails={fails} for: {text}")

    expect("the text of the plan row", fails=True)
    expect("see the plan rows", fails=True)
    expect('  - source: "named by the Plan Row"', fails=True)
    expect("works for CUBICEOS-PAGES-SAY-WHAT-A-USER-CAN-DO", fails=True)
    expect("see CUBICEOS-SVERIF-FIX-R3-2 for the rows", fails=True)
    expect("Row CUBICEOS-PAGES-X", fails=True)
    expect("the task CUBICEOS-PAGES-X", fails=True)
    expect("RM-COMPUTE-OK is a COBOL name", fails=False)
    expect("the CUBICEOS-API-ONE code", fails=False)
    expect("the text of the plan", fails=False)
    if failures:
        for failure in failures:
            print(f"check_user_text self-test: {failure}", file=sys.stderr)
        return 1
    print("check_user_text self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or scan the repository root given as argument."""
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
