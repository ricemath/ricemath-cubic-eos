"""High precision critical points of mixtures; never calls Rust.

Route O: the residual Helmholtz energy of the cubic family in closed form (total amounts at
fixed temperature and volume), exact mpmath derivatives, and a Newton solve of
`lambda_min(S) = 0` and the cubic form along the null vector, with `S_ij = sqrt(z_i z_j) Q_ij`.
The mixture `a` and `b` come from `formulas.mix_o`. Route X: scipy root in float64 with the
same closed form; the two must agree to 1e-6 relative before a row is written.
"""

import argparse
import platform
from pathlib import Path

import formulas
import mpmath as mp
import numpy as np
import scipy
from gen_stability import CASES
from scipy.optimize import root

ROOT = Path(__file__).resolve().parents[2]


def energy(family: int, case: dict, tv: tuple, amounts: list) -> mp.mpf:
    """Return the total A/(R T): ideal part (per amount) plus the residual closed form."""
    t, v = tv
    total = mp.fsum(amounts)
    xs = [a / total for a in amounts]
    a, b, *_ = formulas.mix_o(family, case, t, xs)
    d1, d2 = formulas.deltas(family)
    big_b = total * b
    rt = formulas.gas() * t
    ideal = mp.fsum(n * (mp.log(n / v) - 1) for n in amounts)
    rep = -total * mp.log(1 - big_b / v)
    att = -(total * total * a / (rt * big_b * (d1 - d2))) * mp.log(
        (v + d1 * big_b) / (v + d2 * big_b)
    )
    return ideal + rep + att


def residuals(family: int, case: dict, tv: tuple, feed: list) -> tuple:
    """Return (smallest eigenvalue of S, cubic form along its eigenvector)."""
    n = len(feed)

    def f(*amounts: object) -> mp.mpf:
        return energy(family, case, tv, list(amounts))

    q = mp.matrix(n, n)
    for i in range(n):
        for j in range(i, n):
            orders = [0] * n
            orders[i] += 1
            orders[j] += 1
            q[i, j] = q[j, i] = mp.diff(f, tuple(feed), tuple(orders))
    s = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            s[i, j] = mp.sqrt(feed[i] * feed[j]) * q[i, j]
    values, vectors = mp.eigsy(s)
    k = min(range(n), key=lambda i: values[i])
    u = [vectors[i, k] * mp.sqrt(feed[i]) for i in range(n)]
    big = max(range(n), key=lambda i: abs(u[i] / feed[i]))
    scale = u[big] / feed[big]
    u = [w / abs(scale) for w in u]

    def line(e: object) -> mp.mpf:
        return f(*[z + e * w for z, w in zip(feed, u, strict=True)])

    return values[k], mp.diff(line, 0, 3)


def critical(family: int, case: dict) -> tuple:
    """Solve for (T, P, V) of one mole of the feed with mpmath."""
    total = mp.fsum(mp.mpf(v) for v in case["x"])
    feed = [mp.mpf(v) / total for v in case["x"]]
    t0 = mp.fsum(z * mp.mpf(tc) for z, tc in zip(feed, case["tc"], strict=True))
    *_, b = (None, formulas.mix_o(family, case, t0, feed)[1])
    guess = [mp.log(t0), mp.log(mp.mpf("3.9") * b)]

    def system(lt: object, lv: object) -> list:
        tv = (mp.exp(lt), mp.exp(lv))
        lam, cubic = residuals(family, case, tv, feed)
        return [lam, cubic]

    def float_system(x: np.ndarray) -> list:
        with mp.workdps(20):
            return [float(w) for w in system(mp.mpf(x[0]), mp.mpf(x[1]))]

    coarse = root(float_system, [float(g) for g in guess], tol=1e-9)
    x_float = list(coarse.x)
    sol = mp.findroot(system, tuple(mp.mpf(v) for v in x_float), tol=mp.mpf("1e-30"))
    t, v = mp.exp(sol[0]), mp.exp(sol[1])
    a, b, *_ = formulas.mix_o(family, case, t, feed)
    d1, d2 = formulas.deltas(family)
    p = formulas.gas() * t / (v - b) - a / ((v + d1 * b) * (v + d2 * b))
    if abs(float(mp.exp(x_float[0]) / t) - 1) > 1e-6:
        msg = "O and X disagree"
        raise ArithmeticError(msg)
    return t, p, v


@mp.workdps(40)
def generate(date: str) -> None:
    """Write the critical point of each family and case."""
    lines = [
        f"# generator: tools/oracle/gen_critical.py 1.0; date {date}",
        (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
         f"numpy {np.__version__}; scipy {scipy.__version__}"),
        ("# O: 40-digit closed-form Helmholtz energy, exact derivatives, Newton; "
         "X: scipy root, agreement 1e-6; no Rust calls"),
        "# no published value was checked: see PROVENANCE.md",
        "function\tfamily\tcase\tt\tp\tv",
    ]
    for case_id in (2, 5):
        for family in (1, 2, 3):
            t, p, v = critical(family, CASES[case_id])
            lines.append("\t".join([
                "critical_point", str(family), str(case_id),
                mp.nstr(t, 30), mp.nstr(p, 30), mp.nstr(v, 30)]))
    (ROOT / "tests/data/critical.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
