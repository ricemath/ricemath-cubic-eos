#!/usr/bin/env python3
"""Coverage check: every C uncertainty form must have a same-name Ada form.

Usage: check_ada_uncertain.py [HEADER_DIR_OR_FILE] [ADA_DIR]
Reads the C header(s) at run time, lists the names that have a _u or _propagate
form (the _f32 form counts with its f64 form), and compares them with the
`function <Name>` declarations in the Ada packages whose path has "uncertain".
Prints the missing names in name order; exits 1 when a name is missing.
"""
import re
import sys
from pathlib import Path

PREFIX = "rm_cubiceos_"


def header_names(path):
    files = sorted(path.glob("*.h")) if path.is_dir() else [path]
    names = set()
    pat = re.compile(r"\b" + PREFIX + r"([a-z0-9_]+?)(?:_f32)?(?:_u|_propagate)(?:_f32)?\s*\(")
    for f in files:
        for m in pat.finditer(f.read_text(encoding="utf-8")):
            names.add(m.group(1))
    return names


def ada_names(root):
    names = set()
    pat = re.compile(r"^\s*function\s+([A-Za-z0-9_]+)", re.I | re.M)
    for f in sorted(root.rglob("*.ads")):
        if "uncertain" not in f.as_posix().lower():
            continue
        for m in pat.finditer(f.read_text(encoding="utf-8")):
            names.add(m.group(1).lower())
    return names


def main(argv):
    header = Path(argv[1] if len(argv) > 1 else "capi/include")
    ada = Path(argv[2] if len(argv) > 2 else "ada")
    missing = sorted(header_names(header) - ada_names(ada))
    for n in missing:
        print(n)
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
