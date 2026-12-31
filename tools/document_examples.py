"""Run Python blocks on the worked examples page and compare their output."""

import code as code_interpreter
import contextlib
import io
import re
import sys
from pathlib import Path


def examples(page: str) -> list[tuple[str, str, str]]:
    """Return each worked heading, Python block and printed result."""
    found = []
    for section in re.split(r"(?m)^## ", page)[1:]:
        heading, _, body = section.partition("\n")
        python = re.search(r"```python\n(.*?)\n```", body, re.DOTALL)
        printed = re.search(r"```text\n(.*?)\n```", body, re.DOTALL)
        rust = re.search(r"```rust\n(.*?)\n```", body, re.DOTALL)
        if python and printed and rust:
            found.append((heading, python.group(1), printed.group(1)))
    return found


def main() -> int:
    """Run every complete example and compare stdout with its result block."""
    page = Path("docs/pages/examples.md").read_text(encoding="utf-8")
    sys.path.insert(0, str(Path("python").resolve()))
    items = examples(page)
    if len(items) < 3:
        print("document_examples: need at least three complete examples", file=sys.stderr)
        return 1
    for heading, code, expected in items:
        stdout = io.StringIO()
        stderr = io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            incomplete = code_interpreter.InteractiveInterpreter().runsource(code, symbol="exec")
        actual = stdout.getvalue().rstrip("\n")
        if incomplete or stderr.getvalue() or actual != expected:
            print(f"document_examples: {heading}: output mismatch", file=sys.stderr)
            print(stderr.getvalue(), file=sys.stderr, end="")
            print(f"expected: {expected!r}; got: {actual!r}", file=sys.stderr)
            return 1
    print(f"document_examples: {len(items)} Python examples passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
