"""Generate pure saturation references; no crate calls or component data tables."""

from __future__ import annotations

import argparse
import math
import platform
import runpy
from importlib import import_module
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]


# Optional oracle packages are resolved at runtime by the designated oracle interpreter.
mp = import_module("mpmath")
scipy = import_module("scipy")
optimize = import_module("scipy.optimize")
# Reuse the existing backend loader, including its isolated-interpreter path handling.
BACKENDS = runpy.run_path(str(Path(__file__).with_name("gen_stability.py")))
F: ModuleType = BACKENDS["F"]
M: ModuleType = BACKENDS["M"]
X: ModuleType = BACKENDS["X"]


class Mirror:
    """Numpy float mirror of safeguarded Newton in log pressure and temperature."""

    def __init__(self, family: int, comp: tuple, dtype: type) -> None:
        """Bind rounded caller inputs and scalar arithmetic."""
        self.f, self.c, self.d = family, tuple(map(dtype, comp)), dtype

    def pressure(self, temp: float) -> tuple:
        """Return pressure and phase roots, stopping at four eps or a rounded zero step."""
        d, f, (tc, pc, om) = self.d, self.f, self.c
        t = d(temp)
        a, _, b = M.pure(d, f, tc, pc, om, t)
        rt = M.c(d, M.R) * t
        ob = M.c(d, M.OMEGA_B[M.kind(f)])
        d1, d2 = M.c(d, M.DELTA1[M.kind(f)]), M.c(d, M.DELTA2[M.kind(f)])
        xc = (d(1) - (d1 + d2 - d(1)) * ob) / (d(3) * ob)
        hi = np.log(pc)
        lo = hi - np.log(d(np.finfo(d).max)) / d(2)
        lp = np.log(pc * np.exp(d(5.373) * (d(1) + om) * (d(1) - tc / t)))
        if not lo < lp < hi:
            lp = (lo + hi) / d(2)
        for _ in range(100):
            p = np.exp(lp)
            aa, bb = a * p / (rt * rt), b * p / rt
            zs = M.z_roots(d, f, aa, bb)
            zl, zv = zs[0], zs[-1]
            if len(zs) > 1 and zv > zl:
                g = M.gibbs(d, f, aa, bb, zl) - M.gibbs(d, f, aa, bb, zv)
                step = g / (zl - zv)
                nxt = lp - step
                if abs(step) <= d(4) * np.finfo(d).eps or nxt == lp:
                    return p, zl, zv
                lo, hi = (lp, hi) if g > 0 else (lo, lp)
                nxt = nxt if lo < nxt < hi else (lo + hi) / d(2)
                if nxt == lp:
                    return p, zl, zv
            else:
                lo, hi = (lp, hi) if zl / bb > xc else (lo, lp)
                nxt = (lo + hi) / d(2)
            lp = nxt
        msg = f"pressure mirror did not converge: {f}, {self.c}, {temp}"
        raise ArithmeticError(msg)

    def temperature(self, pressure: float) -> float:
        """Invert saturation pressure with the residual enthalpy derivative."""
        d, f, (tc, pc, om) = self.d, self.f, self.c
        target = np.log(d(pressure))
        lo, hi = d(0), tc
        t = tc / (d(1) - (target - np.log(pc)) / (d(5.373) * (d(1) + om)))
        for _ in range(100):
            ps, zl, zv = self.pressure(t)
            a, da, b = M.pure(d, f, tc, pc, om, t)
            rt = M.c(d, M.R) * t
            bb = b * ps / rt
            dh = rt * (zv - zl) + (t * da - a) / b * (
                M.log_term(d, f, zv, bb) - M.log_term(d, f, zl, bb)
            )
            r = np.log(ps) - target
            step = r * rt * t * (zv - zl) / dh
            nxt = t - step
            if abs(step) <= d(4) * np.finfo(d).eps * t or nxt == t:
                return t
            lo, hi = (lo, t) if r > 0 else (t, hi)
            t = nxt if lo < nxt < hi else (lo + hi) / d(2)
        msg = "temperature mirror did not converge"
        raise ArithmeticError(msg)


def reference(
    state: tuple,
    temp: float,
    start: float,
    *,
    coarse: bool = False,
    inverse: bool = False,
) -> tuple:
    """Solve equal fugacity with mpmath (O) or independent scipy/numpy helpers (X)."""
    family, comp = state
    number, exp, log = (
        (float, math.exp, math.log) if coarse else (mp.mpf, mp.exp, mp.log)
    )

    def phases(arg: float) -> tuple:
        t, p = (arg, number(start)) if inverse else (number(temp), exp(arg))
        if coarse:
            a, _, b = X.pure(family, *comp, t)
            aa, bb = a * p / (X.R * t) ** 2, b * p / (X.R * t)
            zs = X.roots(family, aa, bb)
            assert len(zs) == 3
            phi = [
                z - 1 - math.log(z - bb) - aa / bb * X.ell(family, z, bb) for z in zs
            ]
            return phi[0] - phi[-1], zs
        a, _, b = F.pure_o(family, *map(mp.mpf, comp), t)
        rt = F.gas() * t
        aa, bb = a * p / rt**2, b * p / rt
        zs = F.roots_o(family, aa, bb)
        assert len(zs) == 3
        return F.gibbs_dep(family, aa, bb, zs[0]) - F.gibbs_dep(
            family, aa, bb, zs[-1]
        ), zs

    def residual(arg: float) -> float:
        """Expose the scalar residual to either independent root solver."""
        return phases(arg)[0]

    seed = number(temp) if inverse else log(start)
    if coarse:
        width = temp * 1e-7 if inverse else 0.01 * (1 - temp / comp[0]) ** 1.5
        root = optimize.brentq(residual, seed - width, seed + width, xtol=1e-13)
    else:
        root = mp.findroot(residual, (seed, seed + mp.mpf("1e-12")))
    _, zs = phases(root)
    return (root if inverse else exp(root)), zs[0], zs[-1]


def reference_rows(dtype: type) -> list:
    """Build 120 states per function, including both phase roots and inverse temperatures."""
    rows = []
    for family in range(4):
        for raw in (F.COMP[key] for key in ("c1", "nc10", "nc16")):
            comp = tuple(float(dtype(v)) for v in raw)
            mirror = Mirror(family, comp, dtype)
            for tr in (0.35, 0.45, 0.55, 0.65, 0.7, 0.8, 0.9, 0.95, 0.98, 0.995):
                t = float(dtype(comp[0] * tr))
                seed = Mirror(family, comp, np.float64).pressure(t)[0]
                o = reference((family, comp), t, seed)
                x = reference((family, comp), t, seed, coarse=True)
                measured = mirror.pressure(t)
                gap = float(o[2] - o[1])
                for index, (want, coarse, got) in enumerate(
                    zip(o, x, measured, strict=True)
                ):
                    name = "saturation_pressure" if index == 0 else "saturation_z"
                    rows.append(
                        (
                            name,
                            family,
                            comp,
                            t,
                            max(0, index - 1),
                            float(want),
                            coarse,
                            float(got),
                            gap,
                        )
                    )
                p = float(dtype(o[0]))
                # Invert independently, retaining the exact rounded pressure as the input.
                ot = reference((family, comp), t, p, inverse=True)[0]
                xt = reference((family, comp), t, p, coarse=True, inverse=True)[0]
                rows.append(
                    (
                        "saturation_temperature",
                        family,
                        comp,
                        p,
                        0,
                        float(ot),
                        xt,
                        mirror.temperature(p),
                        gap,
                    )
                )
    return rows


def generate(date: str) -> None:
    """Write references and error rows with measured, conditioning-scaled bounds."""
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = reference_rows(dtype)
        lines = [
            f"# generator: tools/oracle/gen_pure_saturation.py 1.0; date {date}",
            (
                f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {scipy.__version__}"
            ),
            (
                "# bound: function-wide k power of two >= 4x worst numpy mirror error, >= 16; "
                "scale=|o|/|ZL-ZV|"
            ),
            "function\tfamily\ttc\tpc\tomega\targ\tindex\terror\to\tscale\tk\tx",
        ]
        bounds = {}
        for name, _, _, _, _, o, _, got, gap in rows:
            error = abs(got - o) / (np.finfo(dtype).eps * abs(o) / gap)
            bounds[name] = max(
                bounds.get(name, 16), 2 ** math.ceil(math.log2(max(16, 4 * error)))
            )
        for name, f, c, arg, idx, o, x, _, gap in rows:
            assert abs(x - o) <= 1e-9 * abs(o), (name, f, c, arg, o, x)
            scale, k = abs(o) / gap, bounds[name]
            args = "\t".join(map(str, (f, *c, arg, idx)))
            lines.append(f"{name}\t{args}\t-\t{o:.17g}\t{scale:.17g}\t{k}\t{x:.17g}")
        for name in ("saturation_pressure", "saturation_temperature", "saturation_z"):
            argname = "p" if name == "saturation_temperature" else "t"
            prefix = f"{name}\t2\t190.6\t4600000\t0.011"
            lines.extend(
                f"{prefix}\t{arg}\t0\tInvalidInput:{argname}\t-\t-\t-\t-"
                for arg in (0, -1, math.nan, math.inf)
            )
            for field, bad in (
                (0, 0),
                (0, math.nan),
                (1, -1),
                (1, math.inf),
                (2, -1.01),
                (2, 3.01),
                (2, math.nan),
            ):
                comp = [190.6, 4600000, 0.011]
                comp[field] = bad
                fields = "\t".join(map(str, comp))
                error = ("tc", "pc", "omega")[field]
                lines.append(
                    f"{name}\t2\t{fields}\t100\t0\tInvalidInput:{error}\t-\t-\t-\t-"
                )
            critical = 4600000 if argname == "p" else 190.6
            lines.extend(
                f"{prefix}\t{arg}\t0\tNoValue\t-\t-\t-\t-"
                for arg in (critical, critical * 2)
            )
        (ROOT / f"tests/data/pure_saturation{suffix}.tsv").write_text(
            "\n".join(lines) + "\n"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(50):
        generate(parser.parse_args().date)
