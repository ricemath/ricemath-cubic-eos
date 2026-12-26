#!/usr/bin/env python3
"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails. Standard library only.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    errs = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap):
        return ["SNAPSHOT: missing"]
    want = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            p = line.rstrip("\n").split(" ", 2)
            if len(p) == 3 and p[0] == "file":
                want[p[2]] = p[1]
    have = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                errs.append(os.path.relpath(full, folder) + ": linked")
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel != "SNAPSHOT" and not os.path.islink(full):
                have.add(rel)
    for rel, digest in sorted(want.items()):
        full = os.path.join(folder, rel)
        if rel not in have:
            errs.append(rel + ": missing")
        elif hashlib.sha256(open(full, "rb").read()).hexdigest() != digest:
            errs.append(rel + ": changed")
    for rel in sorted(have - set(want)):
        errs.append(rel + ": extra")
    return errs


def self_test():
    base = os.path.join("target", "snapshot-self-test")
    shutil.rmtree(base, ignore_errors=True)
    ok = True
    cases = ["changed", "missing", "extra", "linked"]
    for case in cases:
        d = os.path.join(base, case)
        shutil.copytree(DEFAULT, d)
        if check(d):
            print("self-test: clean copy fails")
            ok = False
        tgt = os.path.join(d, "src", "measured.rs")
        if case == "changed":
            with open(tgt, "ab") as fh:
                fh.write(b" ")
        elif case == "missing":
            os.remove(tgt)
        elif case == "extra":
            open(os.path.join(d, "extra.txt"), "w").close()
        else:
            os.remove(tgt)
            os.symlink(os.path.join(d, "src", "lib.rs"), tgt)
        errs = check(d)
        if not any("measured.rs" in e or "extra.txt" in e for e in errs):
            print("self-test: %s not found" % case)
            ok = False
    shutil.rmtree(base, ignore_errors=True)
    return ok


def main():
    if sys.argv[1:] == ["--self-test"]:
        if not self_test():
            return 1
        print("check_core_snapshot self-test ok")
        return 0
    folder = sys.argv[1] if len(sys.argv) > 1 else DEFAULT
    errs = check(folder)
    for e in errs:
        print("check_core_snapshot: " + e)
    if errs:
        return 1
    print("check_core_snapshot ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
