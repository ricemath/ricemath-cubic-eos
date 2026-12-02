"""Generate pure saturation references; no crate calls or component data tables."""

import argparse
import importlib.util
import math
import platform
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> object:
    """Load an existing reference backend without changing it."""
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + ".py"))
    if spec is None or spec.loader is None:
        raise ImportError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F, M = (load(name) for name in ("formulas", "mirror"))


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


def oracle(family: int, comp: tuple, temp: float, start: float, *, inverse: bool = False) -> tuple:
    """Route O: 50-digit equal-fugacity findroot at fixed temperature or pressure."""

    def phases(arg: mp.mpf) -> tuple:
        t, p = (arg, mp.mpf(start)) if inverse else (mp.mpf(temp), mp.exp(arg))
        a, _, b = F.pure_o(family, *map(mp.mpf, comp), t)
        rt = F.gas() * t
        aa, bb = a * p / rt**2, b * p / rt
        zs = F.roots_o(family, aa, bb)
        assert len(zs) == 3
        return F.gibbs_dep(family, aa, bb, zs[0]) - F.gibbs_dep(family, aa, bb, zs[-1]), zs

    seed = mp.mpf(temp) if inverse else mp.log(start)
    root = mp.findroot(lambda arg: phases(arg)[0], (seed, seed + mp.mpf("1e-12")))
    _, zs = phases(root)
    return (root if inverse else mp.exp(root)), zs[0], zs[-1]


def route_x(family: int, comp: tuple, temp: float, start: float, *, inverse: bool = False) -> tuple:
    """Route X: numpy polynomial roots, plain logarithms, scipy brentq."""
    d1, d2 = float(M.DELTA1[M.kind(family)]), float(M.DELTA2[M.kind(family)])
    u, w = d1 + d2, d1 * d2

    def phases(arg: float) -> tuple:
        t, p = (arg, start) if inverse else (temp, math.exp(arg))
        a, _, b = M.pure(np.float64, family, *map(np.float64, comp), np.float64(t))
        rt = float(M.R) * t
        aa, bb = a * p / rt**2, b * p / rt
        zs = np.sort(
            np.roots(
                [
                    1,
                    (u - 1) * bb - 1,
                    aa + w * bb**2 - u * bb * (bb + 1),
                    -(aa * bb + w * bb**2 * (bb + 1)),
                ]
            )
        )
        assert np.isreal(zs).all()
        ell = bb / zs if family == 0 else np.log((zs + d1 * bb) / (zs + d2 * bb)) / (d1 - d2)
        phi = zs - 1 - np.log(zs - bb) - aa / bb * ell
        return phi[0] - phi[-1], zs

    center = temp if inverse else math.log(start)
    width = temp * 1e-7 if inverse else 0.01 * (1 - temp / comp[0]) ** 1.5
    root = brentq(lambda arg: phases(arg)[0], center - width, center + width, xtol=1e-13)
    _, zs = phases(root)
    return (root if inverse else math.exp(root)), float(zs[0]), float(zs[-1])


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
                o = oracle(family, comp, t, seed)
                x = route_x(family, comp, t, seed)
                measured = mirror.pressure(t)
                gap = float(o[2] - o[1])
                for index, (want, coarse, got) in enumerate(zip(o, x, measured, strict=True)):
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
                ot = oracle(family, comp, t, p, inverse=True)[0]
                xt = route_x(family, comp, t, p, inverse=True)[0]
                rows.append(
                    (
                        "saturation_temperature",
                        family,
                        comp,
                        p,
                        0,
                        float(ot),
                        xt,
                        float(mirror.temperature(p)),
                        gap,
                    )
                )
    return rows


def generate(date: str) -> None:
    """Write references and error rows with measured, conditioning-scaled bounds."""
    mp.mp.dps = 50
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
            bounds[name] = max(bounds.get(name, 16), 2 ** math.ceil(math.log2(max(16, 4 * error))))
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
                lines.append(f"{name}\t2\t{fields}\t100\t0\tInvalidInput:{error}\t-\t-\t-\t-")
            critical = 4600000 if argname == "p" else 190.6
            lines.extend(
                f"{prefix}\t{arg}\t0\tNoValue\t-\t-\t-\t-" for arg in (critical, critical * 2)
            )
        (ROOT / f"tests/data/pure_saturation{suffix}.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
