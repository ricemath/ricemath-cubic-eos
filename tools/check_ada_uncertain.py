"""Coverage check: every C uncertainty form must have a same-name Ada form.

Usage: check_ada_uncertain.py [HEADER_DIR_OR_FILE] [ADA_DIR]
Reads the C header(s) at run time, lists the names that have a _u or _propagate
form (the _f32 form counts with its f64 form), and compares them with the
`function <Name>` declarations in the Ada packages whose path has "uncertain".
Prints the missing names in name order; exits 1 when a name is missing.
`--list [HEADER] [ADA]` prints `H name` and `A name` lines instead.
"""

import re
import sys
from pathlib import Path

PREFIX = "rm_cubiceos_"


def header_names(path: Path) -> set[str]:
    """Return the function names that have a _u or _propagate form in the header."""
    files = sorted(path.glob("*.h")) if path.is_dir() else [path]
    names: set[str] = set()
    pat = re.compile(
        r"\b" + PREFIX + r"([a-z0-9_]+?)(?:_f32)?(?:_u|_propagate)(?:_f32)?\s*\(",
    )
    for f in files:
        names.update(m.group(1) for m in pat.finditer(f.read_text(encoding="utf-8")))
    return names


def ada_names(root: Path) -> set[str]:
    """Return the lower-case function names declared in the Ada uncertainty specs."""
    names: set[str] = set()
    pat = re.compile(r"^\s*function\s+([A-Za-z0-9_]+)", re.IGNORECASE | re.MULTILINE)
    for f in sorted(root.rglob("*.ads")):
        if "uncertain" not in f.as_posix().lower():
            continue
        names.update(m.group(1).lower() for m in pat.finditer(f.read_text(encoding="utf-8")))
    return names


def main(argv: list[str]) -> int:
    """Print the missing names in name order; return 1 when any is missing.

    With `--list` first, print `H name` for each header name and `A name` for each Ada name; exit 0.
    """
    if len(argv) > 1 and argv[1] == "--list":
        header = Path(argv[2] if len(argv) > 2 else "capi/include")
        ada = Path(argv[3] if len(argv) > 3 else "ada")
        for n in sorted(header_names(header)):
            sys.stdout.write("H " + n + "\n")
        for n in sorted(ada_names(ada)):
            sys.stdout.write("A " + n + "\n")
        return 0
    header = Path(argv[1] if len(argv) > 1 else "capi/include")
    ada = Path(argv[2] if len(argv) > 2 else "ada")
    missing = sorted(header_names(header) - ada_names(ada))
    for n in missing:
        sys.stdout.write(n + "\n")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
