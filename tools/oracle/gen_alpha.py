"""Generate independent oracle rows (mpmath, 50 digits) for the alpha-function module.

The derivatives of alpha come from mpmath.diff on the plain definitions, so they share nothing
with the closed-form derivatives of the crate. Component data, form parameters and mole
fractions below are test inputs, not fitted data.
"""

from __future__ import annotations

import argparse
import importlib
import importlib.util
import platform
import sys
from pathlib import Path

mpmath = importlib.import_module("mpmath")
mp = mpmath.mp

ROOT = Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
OUT = ROOT / "tests" / "data" / "alpha.tsv"
DPS = 50

spec = importlib.util.spec_from_file_location("formulas", ORACLE / "formulas.py")
if spec is None or spec.loader is None:
    msg = "formulas"
    raise RuntimeError(msg)
F = importlib.util.module_from_spec(spec)
sys.modules["formulas"] = F
spec.loader.exec_module(F)

FAMILY = {"Srk": 1, "Pr": 2}
COMPS = [(190.6, 4.6e6, 0.011), (425.1, 3.8e6, 0.2), (305.3, 4.87e6, 0.099)]
FORMS = [
    ("rk", ("0", "0", "0")),
    ("twu", ("0.3", "0.9", "2.0")),
    ("mc", ("0.5", "-0.1", "0.2")),
]
PHASES = ("Vapor", "Liquid")


def alpha_fn(form: str, par: tuple[str, str, str], tc: object) -> object:
    """Return T -> alpha(T) from the plain definition."""
    p1, p2, p3 = (mpmath.mpf(v) for v in par)
    if form == "rk":
        return lambda t: (t / tc) ** (-mpmath.mpf(1) / 2)
    if form == "twu":
        return lambda t: (t / tc) ** (p3 * (p2 - 1)) * mpmath.exp(p1 * (1 - (t / tc) ** (p3 * p2)))

    def mc(t: object) -> object:
        w = 1 - mpmath.sqrt(t / tc)
        f = 1 + p1 * w + (p2 * w**2 + p3 * w**3 if t < tc else 0)
        return f * f

    return mc


def a_of(fam: int, form: str, par: tuple[str, str, str], comp: object, t: object) -> object:
    """Return a(T) = Omega_a (R Tc)^2 / Pc alpha."""
    tc, pc, _ = (mpmath.mpf(v) for v in comp)
    oa, _ = F.omegas_o(fam)
    return oa * (F.gas() * tc) ** 2 / pc * alpha_fn(form, par, tc)(t)


def b_of(fam: int, comp: object) -> object:
    """Return b = Omega_b R Tc / Pc."""
    tc, pc, _ = (mpmath.mpf(v) for v in comp)
    _, ob = F.omegas_o(fam)
    return ob * F.gas() * tc / pc


def mix_ab(
    spec: tuple[int, str, tuple[str, str, str]], comps: object, x: object, kij: object, t: object
) -> object:
    """Return a, b, sum_j x_j a_ij of the one-fluid mixture."""
    xs = [mpmath.mpf(v) for v in x]
    tot = mpmath.fsum(xs)
    xs = [v / tot for v in xs]
    fam = spec[0]
    ai = [a_of(*spec, c, t) for c in comps]
    n = len(xs)
    k = mpmath.mpf(kij)
    sxa = [
        mpmath.fsum(
            xs[j] * (1 - (k if i != j else 0)) * mpmath.sqrt(ai[i] * ai[j]) for j in range(n)
        )
        for i in range(n)
    ]
    a = mpmath.fsum(xs[i] * sxa[i] for i in range(n))
    b = mpmath.fsum(xs[i] * b_of(fam, comps[i]) for i in range(n))
    return a, b, sxa


def z_roots(fam: int, a: object, b: object, t: object, p: object) -> object:
    """Return the real roots Z > B of the cubic, ascending, with A and B."""
    d1, d2 = F.deltas(fam)
    rt = F.gas() * t
    ra, rb = a * p / rt**2, b * p / rt
    u, w = d1 + d2, d1 * d2
    coeffs = [
        1,
        (u - 1) * rb - 1,
        ra + w * rb * rb - u * rb * (rb + 1),
        -(ra * rb + w * rb * rb * (rb + 1)),
    ]
    roots = mpmath.polyroots(coeffs, maxsteps=500, extraprec=200)
    real = sorted(r.real for r in roots if abs(r.imag) < mpmath.mpf(10) ** -30 and r.real > rb)
    return real, ra, rb


def pick(roots: object, phase: str) -> object:
    """Return the largest (Vapor) or smallest (Liquid) root, or None."""
    if phase == "Liquid" and len(roots) < 2:
        return None
    return roots[-1] if phase == "Vapor" else roots[0]


def fmt(v: object) -> str:
    """Format an mpf with 20 significant digits."""
    return mpmath.nstr(v, 20)


def comps_text(comps: object) -> str:
    """Return the component column."""
    return ";".join(f"{tc!r}:{pc!r}:{w!r}" for tc, pc, w in comps)


def ln_phi(fam: int, z: object, red: object, bi: object, two_sxa_over_a: object) -> object:
    """Return ln phi from the closed form of the cubic (written out with logarithms)."""
    ra, rb = red
    d1, d2 = F.deltas(fam)
    lg = mpmath.log((z + d1 * rb) / (z + d2 * rb))
    return bi * (z - 1) - mpmath.log(z - rb) - ra / (rb * (d1 - d2)) * (two_sxa_over_a - bi) * lg


def pure_rows(famname: str, fam: int, form: str, par: tuple[str, str, str]) -> list[list[str]]:
    """Rows of one pure component set for one form."""
    out = []
    d1, d2 = F.deltas(fam)
    for comp in COMPS[:2]:
        tc = mpmath.mpf(comp[0])
        b = b_of(fam, comp)
        for tr in (0.6, 0.85, 1.3, 2.0):
            tf = float(mpmath.mpf(tr) * tc)
            t = mpmath.mpf(tf)
            base = [famname, form, *par, comps_text([comp]), "1", "0", repr(tf)]
            fns = {
                "alpha_derivs": alpha_fn(form, par, tc),
                "pure_a_derivs": lambda tt, c=comp: a_of(fam, form, par, c, tt),
            }
            for name, fn in fns.items():
                for k in (0, 1, 2):
                    val = fn(t) if k == 0 else mpmath.diff(fn, t, k)
                    out.append([name, *base, "0", "-", str(k), fmt(val)])
            at = fns["pure_a_derivs"](t)
            for v in (3.0, 10.0):
                vv = mpmath.mpf(v) * b
                pr = F.gas() * t / (vv - b) - at / ((vv + d1 * b) * (vv + d2 * b))
                out.append(["pressure_alpha", *base, repr(float(vv)), "-", "0", fmt(pr)])
            for p in (1e5, 2e6):
                roots, ra, rb = z_roots(fam, at, b, t, mpmath.mpf(p))
                for ph in PHASES:
                    z = pick(roots, ph)
                    if z is not None:
                        out.append(["z_alpha", *base, repr(p), ph, "0", fmt(z)])
                        out.append(
                            [
                                "ln_phi_alpha",
                                *base,
                                repr(p),
                                ph,
                                "0",
                                fmt(ln_phi(fam, z, (ra, rb), 1, 2)),
                            ]
                        )
    return out


def mix_rows(famname: str, fam: int, form: str, par: tuple[str, str, str]) -> list[list[str]]:
    """Rows of the three-component mixture for one form."""
    out = []
    d1, d2 = F.deltas(fam)
    x = ("0.3", "0.5", "0.2")
    for kij in ("0", "0.05"):
        for tf in (250.0, 320.0, 450.0):
            t = mpmath.mpf(tf)
            base = [famname, form, *par, comps_text(COMPS), ";".join(x), kij, repr(tf)]
            a, b, sxa = mix_ab((fam, form, par), COMPS, x, kij, t)
            v = mpmath.mpf(2.5e-4)
            pr = F.gas() * t / (v - b) - a / ((v + d1 * b) * (v + d2 * b))
            out.append(["mixture_pressure_alpha", *base, repr(float(v)), "-", "0", fmt(pr)])
            for p in (1e5, 2e6):
                roots, ra, rb = z_roots(fam, a, b, t, mpmath.mpf(p))
                for ph in PHASES:
                    z = pick(roots, ph)
                    if z is None:
                        continue
                    out.append(["mixture_z_alpha", *base, repr(p), ph, "0", fmt(z)])
                    for i in range(3):
                        bi = b_of(fam, COMPS[i]) / b
                        lp = ln_phi(fam, z, (ra, rb), bi, 2 * sxa[i] / a)
                        out.append(["mixture_ln_phi_alpha", *base, repr(p), ph, str(i), fmt(lp)])
    return out


def main() -> None:
    """Write tests/data/alpha.tsv."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.dps = DPS
    out = []
    for famname, fam in FAMILY.items():
        for form, par in FORMS:
            if form == "rk" and famname != "Srk":
                continue
            out += pure_rows(famname, fam, form, par)
            out += mix_rows(famname, fam, form, par)
    header = "function\tfamily\tform\tp1\tp2\tp3\tcomps\tx\tkij\tt\targ\tphase\tidx\texpected"
    lines = [
        (
            f"# generator: tools/oracle/gen_alpha.py 1.0; date {date}; "
            f"python {platform.python_version()}; mpmath {mpmath.__version__}; "
            f"route O: mpmath {DPS} digits, derivatives by mpmath.diff"
        ),
        header,
        *("\t".join(r) for r in out),
    ]
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
