"""Generate independent oracle rows for mixture_d2a_dt2."""

from __future__ import annotations

import argparse
import importlib
import importlib.util
import platform
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

import numpy as np

mpmath = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")

ROOT = Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
DATA = ROOT / "tests" / "data"


def load(name: str) -> ModuleType:
    """Load one oracle module without importing installed project code."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise RuntimeError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")


def math_isclose(left: float, right: float) -> bool:
    """Check the deliberately coarse finite-difference route."""
    return abs(left - right) <= 1e-7 * max(abs(right), 1e-300)


def family(code: int) -> str:
    """Map oracle family code to crate enum name."""
    return ("VanDerWaals", "Srk", "Pr", "Pr78")[code]


def d2_o(fam: int, case: dict, temp: float) -> mpmath.mpf:  # pyright: ignore[reportInvalidTypeForm]
    """Evaluate requested second derivative at 60 digits."""
    with mpmath.mp.workdps(60):
        xs = F.fractions(case["x"])
        tt = F.m(temp)
        r = F.gas()
        oa, _ = F.omegas_o(fam)
        sq, d1, d2 = [], [], []
        for tc, pc, om in F.comps(case):
            ac = oa * (r * tc) ** 2 / pc
            root = mpmath.sqrt(ac)
            mm = F.m_o(fam, om)
            st = mpmath.sqrt(tt / tc)
            sq.append(root * (1 + mm * (1 - st)))
            d1.append(-root * mm / (2 * tc * st))
            d2.append(root * mm / (4 * tt * tc * st))
        n = len(xs)
        return mpmath.fsum(
            xs[i] * xs[j] * (1 - F.kij_of(case, i, j))
            * (d2[i] * sq[j] + 2 * d1[i] * d1[j] + sq[i] * d2[j])
            for i in range(n) for j in range(n)
        )


def mirror(t: type, fam: int, case: dict, temp: float) -> float:
    """Evaluate requested operation in numpy scalar type."""
    n = len(case["tc"])
    r = M.c(t, M.R)
    oa = M.c(t, M.OMEGA_A[min(fam, 2)])
    sq, d1, d2 = [], [], []
    tt = t(temp)
    for tc0, pc0, om0 in zip(case["tc"], case["pc"], case["omega"], strict=True):
        tc, pc, om = t(tc0), t(pc0), t(om0)
        root = np.sqrt(oa * (r * tc) * (r * tc) / pc)
        mm = M.m_factor(t, fam, om)
        st = np.sqrt(tt / tc)
        sq.append(root * (t(1) + mm * (t(1) - st)))
        d1.append(-(root * mm) / (t(2) * tc * st))
        d2.append((root * mm) / (t(4) * tt * tc * st))
    total = t(0)
    for value in case["x"]:
        total = total + t(value)
    xs = [t(value) / total for value in case["x"]]
    kij = [t(value) for value in case["kij"]] or [t(0)] * (n * n)
    out = t(0)
    for i in range(n):
        row = t(0)
        for j in range(n):
            part = d2[i] * sq[j] + t(2) * d1[i] * d1[j] + sq[i] * d2[j]
            row = row + xs[j] * (t(1) - kij[i * n + j]) * part
        out = out + xs[i] * row
    return float(out)


def route_x(fam: int, case: dict, temp: float) -> float:
    """Return central difference of an independent float64 da/dT route."""
    h = 0.01
    left = F.mix_s(fam, case, temp - h)[2]
    right = F.mix_s(fam, case, temp + h)[2]
    return float((right - left) / (2 * h))


def main() -> None:
    """Generate f64 and f32 route O fixture tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines_by_type = {}
    for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        errs = []
        worst = 0.0
        for fam in range(4):
            for cid in range(1, 9):
                case = F.CASES[cid]
                for temp in (100.0, 200.0, 300.0, 500.0, 800.0):
                    o = float(d2_o(fam, case, temp))
                    y = mirror(typ, fam, case, temp)
                    x = route_x(fam, case, temp)
                    eps = float(np.finfo(typ).eps)
                    with mpmath.mp.workdps(60):
                        xs = F.fractions(case["x"])
                        tt = F.m(temp)
                        rr = F.gas()
                        oa, _ = F.omegas_o(fam)
                        sq, one, two = [], [], []
                        for tc, pc, om in F.comps(case):
                            root = mpmath.sqrt(oa * (rr * tc) ** 2 / pc)
                            mm = F.m_o(fam, om)
                            st = mpmath.sqrt(tt / tc)
                            sq.append(root * (1 + mm * (1 - st)))
                            one.append(-root * mm / (2 * tc * st))
                            two.append(root * mm / (4 * tt * tc * st))
                        n = len(xs)
                        terms = (
                            abs(xs[i] * xs[j] * (1 - F.kij_of(case, i, j))
                                * (two[i] * sq[j] + 2 * one[i] * one[j] + sq[i] * two[j]))
                            for i in range(n) for j in range(n)
                        )
                        scale = abs(o) + float(mpmath.fsum(terms))
                    worst = max(worst, abs(y - o) / (eps * scale) if scale else 0.0)
                    if not math_isclose(x, o):
                        message = f"route X disagrees: {fam}, {cid}, {temp}: {x} {o}"
                        raise RuntimeError(message)
                    rows.append((fam, cid, temp, o, scale))
        k = 16
        while k < 4 * worst:
            k *= 2
        for cid, name in ((30, "kij"), (31, "x"), (32, "x"), (33, "pc"), (34, "kij")):
            errs.append((2, cid, 300.0, name))
        header = [
            (f"# generator: tools/oracle/gen_mixing_d2a.py 1.0; date {date}; "
            f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"),
            (f"# type: {typ.__name__}; route O: mpmath 60 digits; "
             "route X: numpy float64 central difference of da/dT"),
            (f"# bound: |y-o| <= {k} eps scale; scale = |o| + sum(abs(terms)); "
             f"eps = {np.finfo(typ).eps}"),
            ("# columns: function family case t oracle scale k; cases 1 to 8, "
             "temperatures 100, 200, 300, 500, 800 K"),
            f"# k: {k}",
            "function\tfamily\tcase\tt\to\tscale\tk",
        ]
        body = [
            f"mixture_d2a_dt2\t{fam}\t{cid}\t{temp!r}\t{o!r}\t{scale!r}\t{k}"
            for fam, cid, temp, o, scale in rows
        ]
        # Error rows carry a named case and expected Error variant.
        body += [
            f"mixture_d2a_dt2\t{fam}\t{cid}\t{temp!r}\tInvalidInput:{name}\t-\t-"
            for fam, cid, temp, name in errs
        ]
        lines_by_type[f"mixing_d2a{suffix}.tsv"] = "\n".join(header + body) + "\n"
    DATA.mkdir(parents=True, exist_ok=True)
    for name, content in lines_by_type.items():
        (DATA / name).write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
