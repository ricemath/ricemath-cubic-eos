"""Check that each wheel in FOLDER carries the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Standard library only. For each .whl file in FOLDER, each of LICENSE-MIT, LICENSE-APACHE and NOTICE
must be in *.dist-info/licenses/ and equal to the root file (line ends are compared as LF, because
Windows can change them). Exit 0 when every wheel passes; exit 1 otherwise, with one line per error.
"""

import sys
import zipfile
from pathlib import Path

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def normalised(data: bytes) -> bytes:
    """Return the bytes with CRLF and CR line ends changed to LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def wheel_errors(wheel: Path, root: Path = ROOT) -> list[str]:
    """Return the licence errors of one wheel; an empty list when it is complete."""
    errors = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name in LICENCE_FILES:
            expected = normalised((root / name).read_bytes())
            copies = [item for item in names if item.endswith(f".dist-info/licenses/{name}")]
            if not copies:
                errors.append(f"{wheel.name}: no .dist-info/licenses/{name}")
            errors.extend(
                f"{wheel.name}: {copy} differs from the root {name}"
                for copy in copies
                if normalised(archive.read(copy)) != expected
            )
    return errors


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(Path(argv[1]).glob("*.whl"))
    errors = [] if wheels else [f"no .whl file in {argv[1]}"]
    for wheel in wheels:
        errors.extend(wheel_errors(wheel))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
