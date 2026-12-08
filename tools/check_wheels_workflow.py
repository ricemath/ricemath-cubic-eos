"""Plain-text checks of .github/workflows/wheels.yml for the release gate.

Standard library only. Exit 0 when the workflow has the publish job and its pins; exit 1 with a message otherwise.
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/wheels.yml")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)\s*(#.*)?$")
PINNED = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*@[0-9a-f]{40}$")


def job_block(lines, name):
    """Return the lines of the top-level job `name` (indent 2 under jobs:)."""
    start = None
    for index, line in enumerate(lines):
        if line == f"  {name}:":
            start = index + 1
            break
    if start is None:
        return None
    block = []
    for line in lines[start:]:
        if re.match(r"^(  \S|\S)", line):
            break
        block.append(line)
    return block


def check(text):
    errors = []
    lines = text.splitlines()
    triggers = [line.strip() for line in lines if re.search(r"tags:", line)]
    if not any('"py-v*"' in line or "'py-v*'" in line for line in triggers):
        errors.append("the workflow must trigger on tags py-v*")
    if any(re.search(r'"v\*"|\'v\*\'', line) for line in triggers):
        errors.append("the workflow must not trigger on the tag v*")
    if "workflow_dispatch:" not in text:
        errors.append("the workflow must keep workflow_dispatch")

    publish = job_block(lines, "publish")
    if publish is None:
        errors.append("the workflow has no publish job")
    else:
        body = "\n".join(publish)
        if not re.search(r"^    needs:\s*wheels\s*$", body, re.MULTILINE):
            errors.append("publish must need the build job wheels")
        if "refs/tags/py-v" not in body:
            errors.append("publish must run only on a refs/tags/py-v ref")
        if not re.search(r"^      name: pypi\s*$", body, re.MULTILINE):
            errors.append("publish must use environment pypi")
        if "url: https://pypi.org/p/pyrmathcubiceos" not in body:
            errors.append("publish environment url must be https://pypi.org/p/pyrmathcubiceos")
        if "pypa/gh-action-pypi-publish@" not in body:
            errors.append("publish must publish with pypa/gh-action-pypi-publish")
        if "pyproject.toml" not in body or "py-v" not in body:
            errors.append("publish must check the version against the tag")

    id_token_jobs = []
    current = None
    for line in lines:
        match = re.match(r"^  (\S[^:]*):\s*$", line)
        if match:
            current = match.group(1)
        if "id-token: write" in line:
            id_token_jobs.append(current)
    if id_token_jobs != ["publish"]:
        errors.append(f"id-token: write must be only in publish, found in {id_token_jobs}")

    for number, line in enumerate(lines, 1):
        match = USES.match(line)
        if match and not PINNED.match(match.group(1)):
            errors.append(f"line {number}: action must be pinned to a 40-hex commit: {match.group(1)}")
    return errors


def main():
    try:
        text = WORKFLOW.read_text(encoding="utf-8")
    except OSError as error:
        print(f"gate: ERROR: wheels workflow: {error}", file=sys.stderr)
        return 1
    errors = check(text)
    for error in errors:
        print(f"gate: ERROR: wheels workflow: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
