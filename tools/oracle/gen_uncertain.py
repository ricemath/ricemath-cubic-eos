"""Generate reference rows for the C propagation of pure_a (mpmath, 50 digits).

Gradients come from mpmath.diff of the plain definition (route O), and the standard deviation
from the full covariance C = D R D, so nothing is shared with the crate. Inputs are test inputs.
"""

from __future__ import annotations

import importlib
import importlib.util
import platform
import sys
from pathlib import Path

mpmath = importlib.import_module("mpmath")
mp = mpmath.mp
mp.dps = 50
DIGITS = int(mp.dps)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "uncertain_eos_reference.tsv"

spec = importlib.util.spec_from_file_location(
    "formulas", ROOT / "tools" / "oracle" / "formulas.py"
)
if spec is None or spec.loader is None:
    msg = "formulas"
    raise RuntimeError(msg)
F = importlib.util.module_from_spec(spec)
sys.modules["formulas"] = F
spec.loader.exec_module(F)

U = ["1.0", "20000.0", "0.005", "0.5"]


def row(family: int, k: int, linked: int) -> str:
    """Give one reference row of the family, state index k and link flag."""
    x = [
        mp.mpf(400 + 10 * k),
        mp.mpf(4_000_000 + 100_000 * k),
        mp.mpf("0.2") + mp.mpf("0.05") * k,
        mp.mpf(300 + 5 * k),
    ]
    u = [mp.mpf(v) for v in U]

    def fn(*a: object) -> object:
        return F.pure_o(family, *a)[0]

    grad = [mpmath.diff(fn, x, tuple(int(i == j) for j in range(4))) for i in range(4)]
    var = mpmath.fsum(
        grad[i]
        * grad[j]
        * u[i]
        * u[j]
        * (1 if i == j else (mp.mpf("0.1") if linked else 0))
        for i in range(4)
        for j in range(4)
    )
    cols = [
        str(family),
        str(linked),
        *(mpmath.nstr(v, 18) for v in x),
        *U,
        mpmath.nstr(fn(*x), 18),
        *(mpmath.nstr(g, 18) for g in grad),
        mpmath.nstr(mpmath.sqrt(var), 18),
    ]
    return "\t".join(cols)


def main() -> None:
    """Write the reference table."""
    head = (
        f"# generator: tools/oracle/gen_uncertain.py 1.0; python {platform.python_version()}; "
        f"mpmath {mpmath.__version__}; route O: mpmath {DIGITS} digits, gradient by mpmath.diff\n"
    )
    cols = [
        "family",
        "linked",
        "tc",
        "pc",
        "omega",
        "t",
        "utc",
        "upc",
        "uomega",
        "ut",
        "value",
        "gtc",
        "gpc",
        "gomega",
        "gt",
        "std",
    ]
    lines = [head, "\t".join(cols) + "\n"]
    for fam in (0, 1, 2):
        for k in range(6):
            for linked in (0, 1):
                lines.extend([row(fam, k, linked) + "\n"])
    OUT.write_text("".join(lines))


if __name__ == "__main__":
    main()
