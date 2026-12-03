"""Generate stability references from mpmath, numpy mirrors, and scipy minimization."""

from __future__ import annotations

import argparse
import importlib.util
import math
import platform
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import minimize

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> object:
    """Load an existing oracle without modifying its sources."""
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + ".py"))
    if spec is None or spec.loader is None:
        raise ImportError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F, M, X = (load(name) for name in ("formulas", "mirror", "routex"))


class State:
    """One reference backend, with independent cubic and fugacity evaluation."""

    def __init__(self, args: tuple, typ: type) -> None:
        """Bind family, case, temperature, pressure, and arithmetic type."""
        self.family, cid, temp, pressure = args
        self.cs = CASES[cid]
        self.typ = typ
        self.temp, self.pressure = typ(temp), typ(pressure)
        self.z = self.norm([typ(v) for v in self.cs["x"]])
        self.log = mp.log if typ is mp.mpf else np.log
        self.exp = mp.exp if typ is mp.mpf else np.exp
        self.d = [self.log(v) + lp for v, lp in zip(self.z, self.phi(self.z), strict=True)]

    def norm(self, xs: list) -> list:
        """Normalize with ordered summation in the reference type."""
        total = sum(xs, self.typ(0))
        return [v / total for v in xs]

    def phi(self, xs: list) -> list:
        """Evaluate stable-root fugacity with the selected independent backend."""
        f, c, t, p = self.family, self.cs, self.temp, self.pressure
        if self.typ is mp.mpf:
            a, b, *_ = F.mix_o(f, c, t, xs)
            aa, bb = a * p / (F.gas() * t) ** 2, b * p / (F.gas() * t)
            root = F.phase_root_o(f, aa, bb, 2)
            return F.ln_phi_o(f, c, (t, p), root, xs)
        a, b, *_ = M.mixture_params(self.typ, f, c, xs, t)
        aa, bb = M.reduced(self.typ, a, b, t, p)
        root = M.z_phase(self.typ, f, aa, bb, 2)
        return M.ln_phi(self.typ, f, (c, xs), (t, p), root)

    def tpd(self, xs: list) -> object:
        """Compute normalized tangent-plane distance."""
        return sum(
            (v * (self.log(v) + lp - d) for v, lp, d in zip(xs, self.phi(xs), self.d, strict=True)),
            self.typ(0),
        )

    def trial(self, *, vapor: bool) -> tuple:
        """Iterate an unnormalized Wilson start to the specified stop rule."""
        q = self.typ
        ks = [
            q(pc) / self.pressure * self.exp(q(5.373) * (q(1) + q(om)) * (q(1) - q(tc) / self.temp))
            for tc, pc, om in zip(self.cs["tc"], self.cs["pc"], self.cs["omega"], strict=True)
        ]
        ws = [v * k if vapor else v / k for v, k in zip(self.z, ks, strict=True)]
        tol = mp.mpf("1e-45") if q is mp.mpf else q(1e-10 if q is np.float64 else 1e-5)
        for _ in range(500):
            logs = [d - lp for d, lp in zip(self.d, self.phi(self.norm(ws)), strict=True)]
            delta = max(abs(v - self.log(w)) for v, w in zip(logs, ws, strict=True))
            ws = [self.exp(v) for v in logs]
            if delta <= tol:
                xs = self.norm(ws)
                if sum((self.log(w / z) ** 2 for w, z in zip(ws, self.z, strict=True)), q(0)) < q(
                    1e-6
                ):
                    return q(0), self.z
                result = q(1) + sum(
                    (
                        w * (self.log(w) + lp - d - q(1))
                        for w, lp, d in zip(ws, self.phi(xs), self.d, strict=True)
                    ),
                    q(0),
                )
                return result, xs
        msg = "stability trial exceeded 500 steps"
        raise ArithmeticError(msg)


def cases() -> dict:
    """Read the generated case inputs, never a copied component table."""
    result = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        cid, field, values = line.split("\t")
        result.setdefault(int(cid), {})[field] = (
            [] if values == "-" else list(map(float, values.split(",")))
        )
    return result


CASES = cases()


def route_x(args: tuple, start: list, *, stability: bool) -> float:
    """Minimize normalized TPD with scipy and independent numpy roots/fugacities."""
    f, cid, t, p = args
    cs = CASES[cid]
    z = np.array(cs["x"]) / sum(cs["x"])

    def phi(w: np.ndarray) -> np.ndarray:
        a, b, *_ = X.mix(f, cs, w, t)
        root = X.phase_root(f, a * p / (X.R * t) ** 2, b * p / (X.R * t), 2)
        return np.array(X.ln_phi(f, (cs, w), (t, p), root))

    d = np.log(z) + phi(z)

    def objective(w: np.ndarray) -> float:
        return float(w @ (np.log(w) + phi(w) - d))

    if not stability:
        return objective(np.array(start))
    res = minimize(
        objective,
        start,
        method="SLSQP",
        bounds=[(1e-12, 1)] * len(z),
        constraints={"type": "eq", "fun": lambda w: sum(w) - 1},
        options={"ftol": 1e-12, "maxiter": 200},
    )
    if not res.success:
        raise ArithmeticError(res.message)
    return -math.expm1(-res.fun)


def write(typ: type, date: str) -> None:
    """Generate both functions, per-row bounds, outputs, and invalid input rows."""
    lines = [
        (
            f"# generator: tools/oracle/gen_stability.py 1.0; date {date}; "
            f"Python {platform.python_version()}"
        ),
        (
            f"# mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {scipy.__version__}; O: 60 digits"
        ),
        (
            "# bound: k power of two >= max(16, 4 mirror error / (eps scale)); "
            "scale=abs(o)+sum abs(w*d)"
        ),
        "function\tfamily\tcase\tt\tp\terror\to\tscale\tk\tx\tw",
    ]
    for stability, ids in [(False, [1, 2, 3, 4, 8]), (True, [1, 2, 8])]:
        name = "stability_test" if stability else "tangent_plane_distance"
        for f in [1, 2]:
            for cid in ids:
                for temp, pressure in [(250, 1e6), (300, 1e6), (400, 1e5), (400, 5e6)]:
                    args = f, cid, temp, pressure
                    oracle, mirror = State(args, mp.mpf), State(args, typ)
                    if stability:
                        o, w = min(
                            (oracle.trial(vapor=v) for v in [True, False]), key=lambda r: r[0]
                        )
                        y, _ = min(
                            (mirror.trial(vapor=v) for v in [True, False]), key=lambda r: r[0]
                        )
                    else:
                        w = list(reversed(oracle.z))
                        o, y = oracle.tpd(w), mirror.tpd(list(reversed(mirror.z)))
                    scale = float(
                        abs(o) + sum(abs(v * d) for v, d in zip(w, oracle.d, strict=True))
                    )
                    error = (
                        abs(float(y) - float(o)) / (float(np.finfo(typ).eps) * scale)
                        if scale
                        else 0
                    )
                    k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
                    x = route_x(args, list(map(float, w)), stability=stability)
                    assert abs(x - float(o)) < 1e-7 * max(1, scale), (args, x, o)
                    lines.append(
                        "\t".join(
                            map(
                                str,
                                [
                                    name,
                                    *args,
                                    "-",
                                    float(o),
                                    scale,
                                    k,
                                    x,
                                    ",".join(str(float(v)) for v in w),
                                ],
                            )
                        )
                    )
        errors = ["z", "t", "p", "work", "out"] if stability else ["z", "w", "t", "p", "work"]
        lines.extend(
            "\t".join(
                map(str, [name, 2, 2, 300, 1e6, "InvalidInput:" + err, "-", "-", "-", "-", "-"])
            )
            for err in errors
        )
    path = ROOT / "tests/data" / ("stability.tsv" if typ is np.float64 else "stability_f32.tsv")
    path.parent.mkdir(exist_ok=True)
    path.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    mp.mp.dps = 60
    for dtype in [np.float64, np.float32]:
        write(dtype, parser.parse_args().date)
