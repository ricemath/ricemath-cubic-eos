"""Plain-text checks of .github/workflows/wheels.yml for the release gate.

Standard library only. Exit 0 when the workflow has the publish job and its pins; exit 1 otherwise.
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/wheels.yml")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)\s*(#.*)?$")
PINNED = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*@[0-9a-f]{40}$")
PUBLISH_CHECKS = (
    (r"^    needs:\s*wheels\s*$", "publish must need the build job wheels"),
    (r"^      name: pypi\s*$", "publish must use environment pypi"),
    (
        r"url: https://pypi\.org/p/pyrmathcubiceos",
        "publish environment url must name pyrmathcubiceos",
    ),
    (r"pypa/gh-action-pypi-publish@", "publish must publish with pypa/gh-action-pypi-publish"),
    (r"pyproject\.toml", "publish must check the version in python/pyproject.toml"),
)


def job_block(lines: list[str], name: str) -> list[str] | None:
    """Return the lines of the job `name` under jobs:, or None when the job is absent."""
    for index, line in enumerate(lines):
        if line == f"  {name}:":
            block = []
            for following in lines[index + 1 :]:
                if re.match(r"^(  \S|\S)", following):
                    break
                block.append(following)
            return block
    return None


def publish_errors(lines: list[str]) -> list[str]:
    """Return the errors of the publish job, or the missing-job error."""
    block = job_block(lines, "publish")
    if block is None:
        return ["the workflow has no publish job"]
    body = "\n".join(block)
    errors = [
        message
        for pattern, message in PUBLISH_CHECKS
        if not re.search(pattern, body, re.MULTILINE)
    ]
    if "refs/tags/py-v" not in body:
        errors.append("publish must run only on a refs/tags/py-v ref")
    return errors


def trigger_errors(text: str) -> list[str]:
    """Return the errors of the tag triggers and workflow_dispatch."""
    errors = []
    if not re.search(r'tags:\s*\["py-v\*"\]', text):
        errors.append("the workflow must trigger on tags py-v*")
    if re.search(r'tags:\s*\[[^\]]*"v\*"', text):
        errors.append("the workflow must not trigger on the tag v*")
    if "workflow_dispatch:" not in text:
        errors.append("the workflow must keep workflow_dispatch")
    return errors


def id_token_errors(lines: list[str]) -> list[str]:
    """Return an error unless id-token: write appears only in the publish job."""
    jobs_with_token = []
    current = ""
    for line in lines:
        match = re.match(r"^  (\S[^:]*):\s*$", line)
        if match:
            current = match.group(1)
        if "id-token: write" in line:
            jobs_with_token.append(current)
    if jobs_with_token != ["publish"]:
        return [f"id-token: write must be only in publish, found in {jobs_with_token}"]
    return []


def pin_errors(lines: list[str]) -> list[str]:
    """Return an error for each uses: line that is not pinned to a 40-hex commit."""
    errors = []
    for number, line in enumerate(lines, 1):
        match = USES.match(line)
        if match and not PINNED.match(match.group(1)):
            action = match.group(1)
            errors.append(f"line {number}: action must be pinned to a 40-hex commit: {action}")
    return errors


RETIRED_RUNNER = re.compile(r"macos-1[34](?![0-9-])")


def retired_runner_errors(folder: Path) -> list[str]:
    """Return an error for each workflow file under folder that names a retired macOS runner."""
    errors = []
    for path in sorted(folder.glob("*.yml")) + sorted(folder.glob("*.yaml")):
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if RETIRED_RUNNER.search(line):
                errors.append(
                    f"{path}:{number}: retired runner macos-13 or macos-14 "
                    "(use macos-15-intel or macos-15)"
                )
    return errors


def check(text: str) -> list[str]:
    """Return every error of the workflow text; an empty list means it passes."""
    lines = text.splitlines()
    return (
        trigger_errors(text)
        + publish_errors(lines)
        + id_token_errors(lines)
        + pin_errors(lines)
    )


def main() -> int:
    """Check the workflow file and print each error to stderr."""
    try:
        text = WORKFLOW.read_text(encoding="utf-8")
    except OSError as error:
        print(f"gate: ERROR: wheels workflow: {error}", file=sys.stderr)
        return 1
    errors = check(text) + retired_runner_errors(WORKFLOW.parent)
    for error in errors:
        print(f"gate: ERROR: wheels workflow: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
