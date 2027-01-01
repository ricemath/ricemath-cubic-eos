"""Check that new numbers in the Rust files of tools/exact_scope.txt stay exact.

Rule: an exact number (an integer, a fraction of two integers, a number that a standard
defines, a mathematical constant) is never written as rounded decimal text. A fraction is
`1.0 / 3.0`. A decimal literal passes when its value is an integer or has a power of two as
its denominator, or when a mark covers it:
  // cited: <source>             a measured, fitted or chosen number, as the source prints it
  // cited-begin: <source> ... // cited-end        the same for a block of lines
  // exact-ok: <reason>          a tolerance or a limit of an algorithm, never a formula number
  // exact-ok-begin: <reason> ... // exact-ok-end  a table of constants (formula or generator)
A mark must start the comment and must have text after the colon.
Code after a line that is `#[cfg(test)]`, comments, strings and character literals are not read.
Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import bisect
import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
RAW_START = re.compile(r"b?r(#*)\"")
NUMBER = re.compile(
    r"0[xob][0-9A-Za-z_]*"
    r"|(?P<int>\d[\d_]*)(?P<point>\.(?![.A-Za-z_])(?P<frac>[\d_]*))?"
    r"(?P<exp>[eE][+-]?[\d_]+)?(?P<suffix>[A-Za-z]\w*)?",
)
MARK_TEXT = re.compile(r"(cited-begin|exact-ok-begin|cited|exact-ok):(.*)$")
MARK_END = re.compile(r"(cited-end|exact-ok-end)\b")


def _blank(out: list[str], start: int, end: int) -> None:
    """Replace the characters of a range with spaces, keep the newlines."""
    for k in range(start, end):
        if out[k] != "\n":
            out[k] = " "


def _skip_block_comment(text: str, i: int) -> int:
    """Return the end of a block comment (nested) that starts at i."""
    depth = 0
    while i < len(text):
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return len(text)


def _skip_string(text: str, i: int) -> int:
    """Return the end of a string with escapes; i is at the opening quote."""
    i += 1
    while i < len(text) and text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return min(i + 1, len(text))


def _char_end(text: str, i: int) -> int:
    """Return the end of a character literal at i, or -1 for a lifetime."""
    if text[i + 1 : i + 2] == "\\":
        close = text.find("'", i + 3)
        return -1 if close < 0 else close + 1
    if text[i + 2 : i + 3] == "'" and text[i + 1 : i + 2] != "'":
        return i + 3
    return -1


def _prefixed_end(text: str, i: int) -> int:
    """Return the end of a raw or byte literal that starts at i, or -1."""
    if i > 0 and (text[i - 1].isalnum() or text[i - 1] == "_"):
        return -1
    raw = RAW_START.match(text, i)
    if raw:
        close = text.find('"' + raw.group(1), raw.end())
        return len(text) if close < 0 else close + 1 + len(raw.group(1))
    if text.startswith('b"', i):
        return _skip_string(text, i + 1)
    if text.startswith("b'", i):
        return _char_end(text, i + 1)
    return -1


def _literal_end(text: str, i: int) -> int:
    """Return the end of a string, raw string or character literal at i, or -1."""
    if text[i] == '"':
        return _skip_string(text, i)
    if text[i] == "'":
        return _char_end(text, i)
    if text[i] in "rb":
        return _prefixed_end(text, i)
    return -1


def scan(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments, strings and characters; return the code and the `//` comments by line."""
    out = list(text)
    comments: dict[int, str] = {}
    starts = [0] + [m.end() for m in re.finditer("\n", text)]
    i = 0
    while i < len(text):
        end = -1
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            comments[bisect.bisect_right(starts, i)] = text[i + 2 : end]
        elif text.startswith("/*", i):
            end = _skip_block_comment(text, i)
        else:
            end = _literal_end(text, i)
        if end < 0:
            i += 1
        else:
            _blank(out, i, end)
            i = end
    return "".join(out), comments


def _is_exact(match: re.Match[str]) -> bool:
    """Return true when the decimal literal has an integer value or a power of two below."""
    digits = match.group("int").replace("_", "")
    frac = (match.group("frac") or "").replace("_", "")
    value = Fraction(int(digits + frac), 10 ** len(frac))
    if match.group("exp"):
        value *= Fraction(10) ** int(match.group("exp")[1:].replace("_", ""))
    den = value.denominator
    return den & (den - 1) == 0


def _is_float(match: re.Match[str]) -> bool:
    """Return true when the number token is a decimal literal."""
    suffix = match.group("suffix") or ""
    return bool(match.group("point") or match.group("exp") or suffix.startswith("f"))


def decimal_literals(line: str) -> list[re.Match[str]]:
    """Return the decimal literals of one line of code that are not exact."""
    found = []
    for match in NUMBER.finditer(line):
        start = match.start()
        before = line[max(0, start - 2) : start]
        glued = start > 0 and (line[start - 1].isalnum() or line[start - 1] == "_")
        if match.group("int") is None or glued:
            continue
        if before.endswith(".") and not before.endswith(".."):
            continue
        if _is_float(match) and not _is_exact(match):
            found.append(match)
    return found


def _mark(comment: str, where: str, errors: list[str]) -> tuple[str, str] | None:
    """Parse the mark that starts a comment; report a mark with no text."""
    body = comment.strip()
    with_text = MARK_TEXT.match(body)
    if with_text:
        if not with_text.group(2).strip():
            errors.append(f"{where}: mark {with_text.group(1)} has no text")
            return None
        return with_text.group(1), "text"
    ending = MARK_END.match(body)
    return (ending.group(1), "end") if ending else None


def check_text(name: str, text: str) -> list[str]:
    """Return the errors of one Rust file text, up to the line `#[cfg(test)]`."""
    lines = text.split("\n")
    for k, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            text = "\n".join(lines[:k])
            break
    code, comments = scan(text)
    errors: list[str] = []
    active = {"cited": False, "exact-ok": False}
    for number, line in enumerate(code.split("\n"), start=1):
        where = f"{name}:{number}"
        mark = _mark(comments.get(number, ""), where, errors)
        kind = mark[0] if mark else ""
        base = kind.split("-begin")[0].split("-end")[0]
        if kind.endswith("-begin"):
            active[base] = True
        covered = any(active.values()) or kind in ("cited", "exact-ok")
        if not covered:
            errors.extend(
                f"{where}: literal {m.group(0)} is not exact; use a fraction or mark"
                for m in decimal_literals(line)
            )
        if kind.endswith("-end"):
            active[base] = False
    return errors


def _cases() -> list[tuple[str, str, str]]:
    """Return the self-test cases: name, text, and the expected error text ('' for a pass)."""
    nl = "\n"
    bad = "is not exact; use a fraction or mark"
    return [
        ("fraction", "let a = 1.0 / 3.0;", ""),
        ("binary fractions", "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1", ""),
        ("cited", "0.1; // cited: Smith 1990", ""),
        ("cited block", nl.join(["// cited-begin: Smith 1990", "0.1", "0.2", "// cited-end"]), ""),
        ("exact-ok", "1e-18; // exact-ok: stop limit", ""),
        ("exact-ok block", nl.join(["// exact-ok-begin: 4/405", "0.3", "// exact-ok-end"]), ""),
        ("integers", "7 0xFF 0b1 0o7 1_000", ""),
        ("not decimals", "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8", ""),
        ("string", 'let s = "0.1";', ""),
        ("line comment", "// 0.1", ""),
        ("nested comment", "/* a /* 0.1 */ 0.1 */ let x = 1;", ""),
        ("raw string", 'let s = r#"0.3"#;', ""),
        ("suffix forms", "3f64 + 2_f32 + 1_000.5", ""),
        ("after cfg test", nl.join(["let x = 1;", "#[cfg(test)]", "0.3"]), ""),
        ("lifetime", "fn f<'a>(x: &'a f64) {}", ""),
        ("char literal", "let c = '\"'; let d = '\\''; 1.0", ""),
        (
            "long fraction",
            "let x = 1;\n0.3333333333333333",
            f"t.rs:2: literal 0.3333333333333333 {bad}",
        ),
        ("suffix f64", "0.1_f64", "literal 0.1_f64"),
        ("suffix f32", "0.1f32", "literal 0.1f32"),
        ("negative power", "1e-7", "literal 1e-7"),
        ("negative power 2", "2.5e-3", "literal 2.5e-3"),
        ("digits split", "3.1_41", "literal 3.1_41"),
        ("thousand", "1_000.1", "literal 1_000.1"),
        ("exponent zero", "1.1e0", "literal 1.1e0"),
        ("cited no text", "0.1; // cited:", "mark cited has no text"),
        ("exact-ok no text", "0.1; // exact-ok:", "mark exact-ok has no text"),
        ("begin no text", "// cited-begin:", "mark cited-begin has no text"),
        ("after end", nl.join(["// cited-begin: x", "// cited-end", "0.1"]), "t.rs:3: literal 0.1"),
        ("mark not first", "0.1; // note: cited: x", "literal 0.1"),
    ]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    failed = 0
    for name, text, expected in _cases():
        errors = check_text("t.rs", text)
        good = (not errors) if not expected else any(expected in e for e in errors)
        if not good:
            print(f"check_exact_numbers self-test: case '{name}' failed: {errors}")
            failed += 1
    if failed == 0:
        print("check_exact_numbers self-test: ok")
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    """Check the files of the scope, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    errors: list[str] = []
    for raw in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        path = Path(raw.strip())
        if not raw.strip():
            continue
        if not path.is_file():
            print(f"check_exact_numbers: {raw.strip()} is not a file")
            return 1
        errors.extend(check_text(raw.strip(), path.read_text(encoding="utf-8")))
    for error in errors:
        print(error)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
