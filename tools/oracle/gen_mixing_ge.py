"""Generate independent oracle rows for the mixing_ge module (route O, mpmath only).

The fugacity coefficients come from numerical derivatives of the extensive residual Helmholtz
energy with respect to the mole numbers; they share no formula with the crate's partial terms.
"""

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

mpmath = importlib.import_module("mpmath")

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
mpf = mpmath.mpf

# Test inputs (tc K, pc Pa, omega): methane and n-butane; carbon dioxide and propane.
PAIRS = (
    ((190.564, 4.5992e6, 0.01142), (425.125, 3.796e6, 0.201)),
    ((304.13, 7.3773e6, 0.22394), (369.83, 4.248e6, 0.1523)),
)
# k_ij(T) = A + B T + C / T for (12, 21).
KA, KB, KC = (0.03, 0.01), (1.0e-4, -5.0e-5), (2.0, -1.0)
MARGULES = 0.3  # gE / (R T) = MARGULES x1 x2


def build(fam: int, pair: tuple, temp: float) -> tuple:
    """Return the pure parameters, k_ij matrix and constants at temp (60 digits)."""
    r = F.gas()
    t = mpf(temp)
    oa, ob = F.omegas_o(fam)
    d1, d2 = F.deltas(fam)
    ai, bi = [], []
    for tc_input, pc_input, om_input in pair:
        tc, pc, om = mpf(tc_input), mpf(pc_input), mpf(om_input)
        s = 1 + F.m_o(fam, om) * (1 - mpmath.sqrt(t / tc))
        ai.append(oa * (r * tc) ** 2 / pc * s**2)
        bi.append(ob * r * tc / pc)
    k = [[0, KA[0] + KB[0] * t + KC[0] / t], [KA[1] + KB[1] * t + KC[1] / t, 0]]
    k = [[mpf(v) for v in row] for row in k]
    big_l = mpmath.log((1 + d1) / (1 + d2)) / (d1 - d2)
    return r, t, ai, bi, k, d1, d2, big_l


def extensive(rule: str, ctx: tuple, n: list) -> tuple:
    """Return (n b, n^2 a) for mole numbers n under the rule."""
    r, t, ai, bi, k, _, _, big_l = ctx
    tot = n[0] + n[1]
    nge = r * t * MARGULES * n[0] * n[1] / tot
    nb_lin = n[0] * bi[0] + n[1] * bi[1]
    if rule == "vdw":
        n2a = sum(
            n[i] * n[j] * (1 - k[i][j]) * mpmath.sqrt(ai[i] * ai[j])
            for i in range(2)
            for j in range(2)
        )
        return nb_lin, n2a
    nd_lin = n[0] * ai[0] / (bi[0] * r * t) + n[1] * ai[1] / (bi[1] * r * t)
    if rule == "hv":
        n_alpha = n[0] * ai[0] / bi[0] + n[1] * ai[1] / bi[1] - nge / big_l
        return nb_lin, nb_lin * n_alpha
    ei = [bi[i] - ai[i] / (r * t) for i in range(2)]
    nq = (
        sum(n[i] * n[j] * (ei[i] + ei[j]) / 2 * (1 - k[i][j]) for i in range(2) for j in range(2))
        / tot
    )
    nd = nd_lin - nge / (big_l * r * t)
    nb = tot * nq / (tot - nd)
    return nb, nd * nb * r * t


def residual(rule: str, ctx: tuple, n: list, vol: mpf) -> mpf:
    """Return n A_res / (R T) at total volume vol."""
    r, t, _, _, _, d1, d2, _ = ctx
    nb, n2a = extensive(rule, ctx, n)
    tot = n[0] + n[1]
    return -tot * mpmath.log(1 - nb / vol) - n2a / (nb * r * t * (d1 - d2)) * mpmath.log(
        (vol + d1 * nb) / (vol + d2 * nb)
    )


def row(rule: str, fam: int, pair: tuple, state: tuple) -> tuple:
    """Return the oracle output of one state."""
    temp, pres, x1 = state
    ctx = build(fam, pair, temp)
    r, t, _, _, _, d1, d2, big_l = ctx
    x = [mpf(x1), 1 - mpf(x1)]
    nb, n2a = extensive(rule, ctx, x)
    a, b = n2a, nb
    if b <= 0 or a <= 0:
        message = f"invalid state {rule} {fam} {temp} {x1}"
        raise RuntimeError(message)
    p = mpf(pres)
    aa, bb = a * p / (r * t) ** 2, b * p / (r * t)
    s1, s2 = d1 + d2, d1 * d2
    coef = [
        1,
        s1 * bb - bb - 1,
        s2 * bb**2 - s1 * bb**2 - s1 * bb + aa,
        -s2 * bb**3 - s2 * bb**2 - aa * bb,
    ]
    roots = [
        z.real
        for z in mpmath.polyroots(coef, maxsteps=500, extraprec=200)
        if abs(z.imag) < mpf(10) ** -30 and z.real > bb
    ]
    z = max(roots)
    vol = z * r * t / p  # one mole
    out = []
    for i in range(2):

        def f(ni: mpf, i: int = i) -> mpf:
            n = [mpf(x[0]), mpf(x[1])]
            n[i] = ni
            return residual(rule, ctx, n, vol)

        out.append(mpmath.diff(f, x[i]) - mpmath.log(z))
        # Route X: central difference at 15 digits with a coarse step.
        with mpmath.workdps(15):
            h = mpf("1e-4")
            slope = (f(x[i] + h) - f(x[i] - h)) / (2 * h) - mpmath.log(z)
            if abs(slope - out[i]) > mpf("1e-6") * (1 + abs(out[i])):
                message = f"route X disagrees: {rule} {fam} {temp} {pres} {x1}"
                raise RuntimeError(message)
    return a, b, z, out, big_l


def main() -> None:
    """Write tests/data/mixing_ge.tsv."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mpmath.mp.dps = 50
    head = [
        (
            f"# generator: tools/oracle/gen_mixing_ge.py 1.0; date {date}; "
            f"python {platform.python_version()}; mpmath {mpmath.__version__}"
        ),
        (
            "# route O: mpmath 50 digits; ln phi_i = d(n A_res / RT)/d n_i at fixed T, "
            "V minus ln Z (numerical derivative)"
        ),
        (
            "# k_ij(T) = A + B T + C / T; gE / (R T) = 0.3 x1 x2; ln gamma1 = 0.3 x2^2, "
            "ln gamma2 = 0.3 x1^2; largest root Z"
        ),
        "# bound: |y - o| <= 1e-9 |o| + 1e-12 (f64); 1e-3 |o| + 1e-5 (f32)",
        (
            "# rows of a rule function: o1 = a, o2 = b, o3 = z; rows of ln_phi_ge: o1, "
            "o2 = ln phi 1 and 2, o3 = z"
        ),
        "function\tfamily\tpair\tt\tp\tx1\trule\to1\to2\to3",
    ]
    body = []
    for rule in ("vdw", "hv", "ws"):
        for fam in (1, 2, 3):
            for pi, pair in enumerate(PAIRS):
                for temp in (300.0, 400.0):
                    for pres in (1.0e6, 5.0e6):
                        for x1 in (0.3, 0.7):
                            a, b, z, lp, _ = row(rule, fam, pair, (temp, pres, x1))
                            cols = f"{fam}\t{pi}\t{temp}\t{pres}\t{x1}\t{rule}"
                            names = {
                                "vdw": "vdw_asym_params",
                                "hv": "huron_vidal_params",
                                "ws": "wong_sandler_params",
                            }
                            first = "\t".join(mpmath.nstr(v, 30) for v in (a, b, z))
                            second = "\t".join(mpmath.nstr(v, 30) for v in (lp[0], lp[1], z))
                            body.append(f"{names[rule]}\t{cols}\t{first}")
                            body.append(f"ln_phi_ge\t{cols}\t{second}")
    DATA.mkdir(parents=True, exist_ok=True)
    (DATA / "mixing_ge.tsv").write_text("\n".join(head + body) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
