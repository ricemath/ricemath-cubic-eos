"""Require rustdoc sections on explicit public functions, including inherent methods.

Run with python3 -I tools/lint/check_fn_docs.py. Trait declarations and restricted
visibility items are outside the `pub fn` rule. Only headings outside code fences
in the attached /// documentation count; attributes may precede the function.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'//[^\n]*|/\*|r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")


def comment_end(source: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", source[start:]):
        depth += 1 if match[0] == "/*" else -1
        if depth == 0:
            return start + match.end()
    return len(source)


def mask_source(source: str) -> tuple[str, dict[int, str]]:
    """Blank literals and comments while retaining offsets and actual doc lines."""
    clean = list(source)
    docs = {}
    position = 0
    while match := TOKEN.search(source, position):
        end = comment_end(source, match.end()) if match[0] == "/*" else match.end()
        if match[0].startswith("///") and not match[0].startswith("////"):
            docs[source.count("\n", 0, match.start())] = match[0][3:].strip()
        clean[match.start() : end] = [
            "\n" if c == "\n" else " " for c in source[match.start() : end]
        ]
        position = end
    return "".join(clean), docs


def mask_attributes(source: str) -> str:
    """Blank attributes, including multiline attributes with nested brackets."""
    clean = list(source)
    for match in re.finditer(r"#\s*\[", source):
        depth = 1
        end = match.end()
        while end < len(source) and depth:
            depth += (source[end] == "[") - (source[end] == "]")
            end += 1
        clean[match.start() : end] = [
            "\n" if c == "\n" else " " for c in source[match.start() : end]
        ]
    return "".join(clean)


def sections_above(lines: list[str], docs: dict[int, str], line: int) -> set[str]:
    """Read the attached documentation and ignore Markdown fenced code blocks."""
    block = []
    for index in range(line - 1, -1, -1):
        if lines[index].strip():
            break
        if index in docs:
            block.append(docs[index])
    sections = set()
    fence = ""
    for text in reversed(block):
        marker = re.match(r"(`{3,}|~{3,})", text)
        if marker:
            delimiter = marker[0]
            if not fence:
                fence = delimiter
            elif delimiter[0] == fence[0] and len(delimiter) >= len(fence):
                fence = ""
        elif not fence:
            sections.add(text)
    return sections


def returns_result(signature: str) -> bool:
    """Check the outer return type after the balanced function argument list."""
    depth = 0
    generic = 0
    for index, char in enumerate(signature):
        if depth == 0:
            generic += (char == "<") - (char == ">" and signature[index - 1] != "-")
        if generic:
            continue
        depth += (char == "(") - (char == ")")
        if char == ")" and depth == 0:
            return bool(re.match(r"\s*->\s*(?:\w+\s*::\s*)*Result\s*<", signature[index + 1 :]))
    return False


def check_source(source: str, name: str) -> list[str]:
    """Return file:line diagnostics for missing public-function rustdoc sections."""
    clean, docs = mask_source(source)
    clean = mask_attributes(clean)
    lines = clean.splitlines()
    errors = []
    for match in FUNCTION.finditer(clean):
        line = clean.count("\n", 0, match.start())
        required = ["# Usage", "# Examples", "# See also"]
        if returns_result(clean[match.end() :]):
            required.append("# Errors")
        sections = sections_above(lines, docs, line)
        missing = [heading for heading in required if heading not in sections]
        if missing:
            errors.append(f"{name}:{line + 1}: {match[1]}: missing {', '.join(missing)}")
    return errors


def main() -> int:
    """Check every Rust file recursively under the crate source directory."""
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation and citations of the plain function.
        if (ROOT / "src/generated") in path.parents:
            continue
        errors.extend(
            check_source(path.read_text(encoding="utf-8"), path.relative_to(ROOT).as_posix())
        )
    for error in errors:
        print(error)
    if not errors:
        print("check_fn_docs: all public functions have the required rustdoc sections")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
