"""Checks of .github/workflows/npm.yml for the release gate.

Standard library only. Usage:
  python3 -I tools/check_npm_workflow.py [FILE]   check FILE (default .github/workflows/npm.yml)
  python3 -I tools/check_npm_workflow.py --self-test

Exit 0 when the file passes. Exit 1 otherwise, with each failure printed as FILE:LINE: RULE.
"""

import re
import sys
from pathlib import Path

DEFAULT = Path(".github/workflows/npm.yml")
PINNED_USES = re.compile(
    r"^\s*(?:-\s*)?uses:\s*[A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@[0-9a-f]{40}\s+# \S.*$"
)
ANY_USES = re.compile(r"^\s*(?:-\s*)?uses\s*:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"npm publish\b")
DRY_RUN = re.compile(r"--dry-run\b")
TAG_RULE = re.compile(r"npm-v\$\{v\}")
VERSION_READ = re.compile(r'require\("\./wasm/js/package\.json"\)\.version')
TAG_IF = "github.ref_type == 'tag'"
TAG_PREFIX_IF = "startsWith(github.ref_name, 'npm-v')"


def job_blocks(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {job name: (first index, last index)} for the jobs under jobs:."""
    found: dict[str, tuple[int, int]] = {}
    current: str | None = None
    start = 0
    for index, line in enumerate(lines):
        match = JOB.match(line)
        if match:
            if current is not None:
                found[current] = (start, index - 1)
            current, start = match.group(1), index
        elif line and not line.startswith((" ", "#")) and current is not None:
            found[current] = (start, index - 1)
            current = None
    if current is not None:
        found[current] = (start, len(lines) - 1)
    return found


def tag_rule_errors(text: str, name: str) -> list[str]:
    """Return the errors of the tag pattern and the workflow triggers."""
    errors = []
    if not re.search(r'^\s*tags:\s*\["npm-v\*"\]\s*$', text, re.MULTILINE):
        errors.append(f'{name}: tag pattern must be npm-v* (tags: ["npm-v*"])')
    if re.search(r'tags:\s*\[[^\]]*"v\*"', text):
        errors.append(f"{name}: the workflow must not trigger on the tag v*")
    if not re.search(r"^  workflow_dispatch:\s*$", text, re.MULTILINE):
        errors.append(f"{name}: the workflow must have workflow_dispatch")
    return errors


def pin_errors(lines: list[str], name: str) -> list[str]:
    """Return an error for each uses: line that is not pinned by a full commit sha."""
    return [
        f"{name}:{index}: action must be pinned by a 40-character commit sha "
        "with a version comment"
        for index, line in enumerate(lines, 1)
        if ANY_USES.match(line) and not PINNED_USES.match(line)
    ]


def publish_errors(lines: list[str], name: str) -> list[str]:
    """Return an error for each real npm publish that can run on workflow_dispatch."""
    errors = []
    for job, (first, last) in job_blocks(lines).items():
        block = lines[first : last + 1]
        head = "\n".join(block[:12])
        for offset, line in enumerate(block):
            if not PUBLISH.search(line) or DRY_RUN.search(line):
                continue
            line_no = first + offset + 1
            if "environment: npm" not in "\n".join(block):
                errors.append(f"{name}:{line_no}: the publish job {job} has no environment: npm")
            if TAG_IF not in head or TAG_PREFIX_IF not in head:
                errors.append(
                    f"{name}:{line_no}: the publish in job {job} can run on workflow_dispatch: "
                    "its if must require a tag starting with npm-v"
                )
    return errors


def check(text: str, name: str) -> list[str]:
    """Return a list of 'NAME:LINE: RULE' failures for the workflow text."""
    lines = text.split("\n")
    errors = tag_rule_errors(text, name) + pin_errors(lines, name)
    errors += publish_errors(lines, name)
    if not any(PUBLISH.search(line) and not DRY_RUN.search(line) for line in lines):
        errors.append(f"{name}: no real npm publish step was found")
    if not VERSION_READ.search(text) or not TAG_RULE.search(text):
        errors.append(f"{name}: the tag/version check (npm-v + package.json version) is missing")
    return errors


GOOD = """name: npm
on:
  push:
    tags: ["npm-v*"]
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag equals the package version
        if: github.ref_type == 'tag'
        run: |
          v="$(node -p 'require("./wasm/js/package.json").version')"
          test "${GITHUB_REF_NAME}" = "npm-v${v}"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def self_test() -> int:
    """Each failure must be caught, and the good text must pass."""
    cases = {
        "good file": (GOOD, None),
        "publish on dispatch": (
            GOOD.replace("npm publish --dry-run --access public", "npm publish --access public"),
            "can run on workflow_dispatch",
        ),
        "no environment npm": (GOOD.replace("    environment: npm\n", ""), "no environment: npm"),
        "tag pattern v*": (GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'), "tag pattern"),
        "no tag check": (
            GOOD.replace('test "${GITHUB_REF_NAME}" = "npm-v${v}"', "true").replace(
                'require("./wasm/js/package.json").version', "1"
            ),
            "tag/version check",
        ),
        "unpinned action": (
            GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                "actions/checkout@v4",
            ),
            "pinned by a 40-character",
        ),
    }
    failed = []
    for label, (text, expected) in cases.items():
        errors = check(text, "self-test")
        if expected is None and errors:
            failed.append(f"{label}: unexpected {errors}")
        elif expected is not None and not any(expected in error for error in errors):
            failed.append(f"{label}: expected a failure with {expected!r}, got {errors}")
    if failed:
        print("\n".join(failed), file=sys.stderr)
        return 1
    print("check_npm_workflow: self-test passed")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named on the command line, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    path = Path(argv[0]) if argv else DEFAULT
    errors = check(path.read_text(encoding="utf-8"), str(path))
    for error in errors:
        print(f"check_npm_workflow: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
