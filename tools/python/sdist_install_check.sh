#!/usr/bin/env bash
# Install the Python source package into a clean virtual environment and replay the fixtures.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# The source package holds no built C library: the pyo3 module file holds the C functions.
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo="$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)"
folder="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
archives=("$folder"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || { echo "expected one .tar.gz in $folder" >&2; exit 1; }

work="$(mktemp -d)"
trap 'chmod -R u+w "$work" 2>/dev/null; find "$work" -mindepth 1 -delete 2>/dev/null; rmdir "$work" 2>/dev/null || true' EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
unset RICEMATH_CUBIC_EOS_LIB PYTHONPATH

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  mkdir "$work/unpacked"
  "$py" -I -m tarfile -e "${archives[0]}" "$work/unpacked"
  (cd "$work/unpacked"/* && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/*.whl
fi

mkdir "$work/run"
cd "$work/run"
site="$("$py" -c 'import sysconfig; print(sysconfig.get_path("purelib"))')"
"$py" - "$site" <<'PY'
import sys
from pathlib import Path

import pyrmathcubiceos
from pyrmathcubiceos import _native

site = Path(sys.argv[1]).resolve()
package = Path(pyrmathcubiceos.__file__).resolve().parent
if site not in package.parents:
    sys.exit(f"pyrmathcubiceos imported from {package}, not from the install")
if (package / "_lib").exists():
    sys.exit(f"the install has {package / '_lib'}")
_native.load()
loaded = _native.LOADED_FROM[-1]
if not loaded.name.startswith("_native_pyo3"):
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file")
print(f"ctypes layer loaded {loaded}")
PY
PYTHONDONTWRITEBYTECODE=1 RICEMATH_CUBIC_EOS_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
