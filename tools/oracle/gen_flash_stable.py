"""Generate stable-flash references with independent mpmath and scipy equations."""

import argparse
import math
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from formulas import flash_o
from gen_stability import CASES
from routex import flash

ROOT = Path(__file__).resolve().parents[2]


def values(result: dict) -> list:
    """Flatten dimensionless outputs in the documented column order."""
    return [result["v"], result["zl"], result["zv"], *result["x"], *result["y"]]


@mp.workdps(60)
def generate(date: str) -> None:
    """Solve equilibrium at high precision; refuse disagreement with scipy."""
    lines = [
        f"# generator: tools/oracle/gen_flash_stable.py 1.0; date {date}",
        (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}"),
        "# O: 60-digit Newton; X: scipy root with independent cubic/fugacity forms",
        "# bound: k eps abs(O); k=32768; f32 uses once-rounded case inputs",
        "function\tfamily\tcase\tt\tp\tprecision\tk\toracle\tx",
    ]
    states = [(f, 2, 300, 1000000) for f in (1, 2, 3)]
    states += [(f, 3, 350, 3000000) for f in (1, 2, 3)]
    states += [(f, 4, 220, 3000000) for f in (0, 1, 2, 3)]
    states += [(f, 5, 400, 5000000) for f in (1, 2, 3)]
    states += [(f, 8, 250, 2000000) for f in (0, 1, 2, 3)]
    for precision in (64, 32):
        for family, cid, temp, pressure in states:
            case = CASES[cid]
            if precision == 32:
                case = {k: [float(np.float32(v)) for v in vs] for k, vs in case.items()}
            coarse = flash(family, case, temp, pressure)
            if coarse is None:
                msg = "scipy flash failed"
                raise ArithmeticError(msg)
            start = [math.log(y / x) for x, y in zip(coarse["x"], coarse["y"], strict=True)]
            oracle = flash_o(family, case, temp, pressure, start)
            if not 0 < oracle["v"] < 1:
                msg = "reference must be two phase"
                raise ArithmeticError(msg)
            o, x = values(oracle), values(coarse)
            if any(abs(float(a) - b) > 1e-9 * max(1, abs(float(a)))
                   for a, b in zip(o, x, strict=True)):
                msg = "independent routes disagree"
                raise ArithmeticError(msg)
            fields = ["pt_flash_stable", str(family), str(cid), str(temp), str(pressure),
                      str(precision), "32768", ",".join(f"{float(v):.17g}" for v in o),
                      ",".join(f"{float(v):.17g}" for v in x)]
            lines.append("\t".join(fields))
    (ROOT / "tests/data/flash_stable.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
