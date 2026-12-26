"""Check the checked copy of the shared number crate (standard library only).

Usage: python3 -I tools/check_core_snapshot.py [folder]
       python3 -I tools/check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder (default
vendor/generated/num-core). A missing, extra, changed or linked file fails and is named.
`--self-test` works on copies below target/.
"""

import hashlib
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def listed(snap: pathlib.Path) -> dict[str, str]:
    """Read the `file <sha256> <path>` lines of SNAPSHOT."""
    want = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            want[parts[2]] = parts[1]
    return want


def present(folder: pathlib.Path) -> tuple[set[str], list[str]]:
    """List the regular files below folder, and the linked entries."""
    have = set()
    links = []
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            links.append(rel + ": linked")
        elif path.is_file() and rel != "SNAPSHOT":
            have.add(rel)
    return have, links


def check(folder: pathlib.Path) -> list[str]:
    """Return the errors of one folder."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return ["SNAPSHOT: missing"]
    want = listed(snap)
    have, errs = present(folder)
    for rel, digest in sorted(want.items()):
        if rel not in have:
            errs.append(rel + ": missing")
        elif hashlib.sha256((folder / rel).read_bytes()).hexdigest() != digest:
            errs.append(rel + ": changed")
    errs.extend(rel + ": extra" for rel in sorted(have - set(want)))
    return errs


def damage(folder: pathlib.Path, case: str) -> None:
    """Break a copy in one way."""
    target = folder / "src" / "measured.rs"
    if case == "changed":
        target.write_bytes(target.read_bytes() + b" ")
    elif case == "missing":
        target.unlink()
    elif case == "extra":
        (folder / "extra.txt").write_bytes(b"")
    else:
        target.unlink()
        target.symlink_to(folder / "src" / "lib.rs")


def self_test() -> bool:
    """Each damage must fail and name its file; a clean copy must pass."""
    base = ROOT / "target" / "snapshot-self-test"
    shutil.rmtree(base, ignore_errors=True)
    good = True
    for case in ("changed", "missing", "extra", "linked"):
        folder = base / case
        shutil.copytree(DEFAULT, folder)
        if check(folder):
            print(f"self-test: clean copy fails in {case}")
            good = False
        damage(folder, case)
        errs = check(folder)
        if not any("measured.rs" in e or "extra.txt" in e for e in errs):
            print(f"self-test: {case} not found")
            good = False
    shutil.rmtree(base, ignore_errors=True)
    return good


def main() -> int:
    """Run the check."""
    if sys.argv[1:] == ["--self-test"]:
        if not self_test():
            return 1
        print("check_core_snapshot self-test ok")
        return 0
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    errs = check(folder)
    for err in errs:
        print("check_core_snapshot: " + err)
    if errs:
        return 1
    print("check_core_snapshot ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
