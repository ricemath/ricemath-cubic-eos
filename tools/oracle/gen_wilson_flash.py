"""Generate Wilson flash references from the recalled case inputs."""
import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq

ROOT = pathlib.Path(__file__).resolve().parents[2]


def cases() -> dict[int, dict[str, list[float]]]:
    """Read recalled component inputs."""
    result = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        key, field, values = line.split("\t")
        result.setdefault(int(key), {})[field] = (
            [float(v) for v in values.split(",")] if values != "-" else []
        )
    return {key: case for key, case in result.items() if case.get("tc") and case.get("x")}


def evaluate(
    case: dict[str, list[float]],
    temp: float | mp.mpf,
    pressure: float | mp.mpf,
    *,
    mp_mode: bool = False,
) -> tuple[float, list[float], list[float], list[float]]:
    """Compute one flash with the selected scalar precision."""
    scalar = mp.mpf if mp_mode else float
    tc, pc, omega, z = ([scalar(v) for v in case[k]] for k in ("tc", "pc", "omega", "x"))
    total = sum(z)
    zs = [v / total for v in z]
    ks = [(p / pressure) * mp.exp(mp.mpf("5.373") * (1 + w) * (1 - c / temp)) if mp_mode
          else (p / pressure) * math.exp(5.373 * (1 + w) * (1 - c / temp))
          for c, p, w in zip(tc, pc, omega, strict=True)]
    def fn(v: float | mp.mpf) -> float | mp.mpf:
        return sum(a * (k - 1) / (1 + v * (k - 1)) for a, k in zip(zs, ks, strict=True))
    if min(ks) < 1 < max(ks):
        if mp_mode:
            lo, hi = mp.mpf(1) / (1 - max(ks)), mp.mpf(1) / (1 - min(ks))
            for _ in range(220):
                mid = (lo + hi) / 2
                if fn(mid) > 0:
                    lo = mid
                else:
                    hi = mid
            root = (lo + hi) / 2
        else:
            root = brentq(fn, 1/(1-max(ks)), 1/(1-min(ks)))
    else:
        root = 1.0 if min(ks) > 1 else 0.0
    xs = [a / (1 + root * (k - 1)) for a, k in zip(zs, ks, strict=True)]
    ys = [k * x for k, x in zip(ks, xs, strict=True)]
    return float(root), ks, xs, ys


def generate(date: str) -> None:
    """Write f64 and f32 Wilson flash fixtures."""
    mp.mp.dps = 50
    entries = [(key, case) for key, case in cases().items() if len(case["tc"]) >= 2][:4]
    for suffix in ("", "_f32"):
        lines = [f"# generator: tools/oracle/gen_wilson_flash.py 1.0; date {date}",
                 (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                 "# bound: |y-o| <= k eps |o|; k >= 16", "function\tcase\tt\tp\tv\tk\tx\ty"]
        for key, case in entries:
            for temp, pressure in ((150, 1e5), (250, 5e5), (400, 1e6), (600, 5e6)):
                v, ks, xs, ys = evaluate(case, mp.mpf(temp), mp.mpf(pressure), mp_mode=True)
                row = (
                    f"{key}\t{temp}\t{pressure}\t{v:.17g}\t"
                    + ",".join(f"{q:.17g}" for q in ks)
                    + "\t" + ",".join(f"{q:.17g}" for q in xs)
                    + "\t" + ",".join(f"{q:.17g}" for q in ys)
                )
                lines.extend((
                    "wilson_vapor_fraction\t" + row,
                    "wilson_flash\t" + row,
                ))
        (ROOT / f"tests/data/wilson_flash{suffix}.tsv").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
