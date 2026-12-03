"""Route X of ricemath-cubic-eos: plain float64 forms in numpy and scipy.

No independent package with cubic equations of state is installed in the oracle environment
(the Python package `thermo` is not there), so route X evaluates the plain textbook forms with
numpy (`numpy.roots`, matrix products) and scipy (`brentq`, `optimize.root`). It shares no code
with the crate, with the mirror or with the mpmath oracle. It is a coarse check: the generator
keeps a value only where it agrees with route O within 1e-9 (relative).
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING

import numpy as np
from scipy import optimize

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

Case = dict[str, list[float]]
R = 8.31446261815324
SQ2 = math.sqrt(2.0)
DELTAS = {0: (0.0, 0.0), 1: (1.0, 0.0), 2: (1 + SQ2, 1 - SQ2), 3: (1 + SQ2, 1 - SQ2)}


def omegas(family: int) -> tuple[float, float]:
    """Return (Omega_a, Omega_b) from the triple root of the critical cubic (brentq)."""
    d1, d2 = DELTAS[family]
    u, w = d1 + d2, d1 * d2

    def parts(beta: float) -> tuple[float, float]:
        zc = (1 - (u - 1) * beta) / 3
        return 3 * zc * zc - w * beta * beta + u * beta * (beta + 1), zc

    def f(beta: float) -> float:
        oa, zc = parts(beta)
        return oa * beta + w * beta * beta * (beta + 1) - zc**3

    beta = optimize.brentq(f, 0.01, 0.2, xtol=1e-18, rtol=8.9e-16, maxiter=500)
    return parts(beta)[0], beta


def m_factor(family: int, w: float) -> float:
    """Return the m polynomial."""
    if family == 0:
        return 0.0
    if family == 1:
        return 0.480 + 1.574 * w - 0.176 * w * w
    if family == 3 and w > 0.491:
        return 0.379642 + 1.48503 * w - 0.164423 * w**2 + 0.016666 * w**3
    return 0.37464 + 1.54226 * w - 0.26992 * w * w


def pure(family: int, tc: float, pc: float, w: float, t: float) -> tuple[float, float, float]:
    """Return (a, da/dT, b)."""
    oa, ob = omegas(family)
    ac = oa * R * R * tc * tc / pc
    mm = m_factor(family, w)
    sa = 1 + mm * (1 - math.sqrt(t / tc))
    return ac * sa * sa, -ac * mm * sa / math.sqrt(t * tc), ob * R * tc / pc


def mix(family: int, cs: Case, x: Sequence[float], t: float) -> tuple:
    """Return (a, b, da/dT, A x) by matrix products."""
    n = len(cs["tc"])
    xs = np.array(x, dtype=float) / sum(x)
    ps = [pure(family, cs["tc"][i], cs["pc"][i], cs["omega"][i], t) for i in range(n)]
    sq = np.sqrt([p[0] for p in ps])
    dsq = np.array([p[1] for p in ps]) / (2 * sq)
    k = np.array(cs["kij"]).reshape(n, n) if cs["kij"] else np.zeros((n, n))
    amat = np.outer(sq, sq) * (1 - k)
    dmat = (np.outer(sq, dsq) + np.outer(dsq, sq)) * (1 - k)
    b = float(xs @ np.array([p[2] for p in ps]))
    return float(xs @ amat @ xs), b, float(xs @ dmat @ xs), amat @ xs, [p[2] for p in ps]


def roots(family: int, a: float, b: float) -> list[float]:
    """Return the real roots Z > B of the cubic by numpy.roots."""
    d1, d2 = DELTAS[family]
    u, w = d1 + d2, d1 * d2
    coef = [1.0, (u - 1) * b - 1, a + w * b * b - u * b * (b + 1), -(a * b + w * b * b * (b + 1))]
    rs = np.roots(coef)
    real = sorted(float(r.real) for r in rs if abs(r.imag) <= 1e-9 * (1 + abs(r)))
    return [r for r in real if r > b]


def ell(family: int, z: float, b: float) -> float:
    """Return the log term."""
    d1, d2 = DELTAS[family]
    return b / z if family == 0 else math.log((z + d1 * b) / (z + d2 * b)) / (d1 - d2)


def phase_root(family: int, a: float, b: float, phase: int) -> float:
    """Return the root of a phase."""
    zs = roots(family, a, b)
    if phase in {0, 1}:
        return zs[0] if phase == 0 else zs[-1]
    gs = [z - 1 - math.log(z - b) - a / b * ell(family, z, b) for z in zs]
    return zs[int(np.argmin(gs))]


def ln_phi(
    family: int, mixture: tuple[Case, Sequence[float]], tp: tuple[float, float], z: float
) -> list[float]:
    """Return the classic closed form with (Z - 1); mixture = (case, x) and tp = (T, p)."""
    cs, x = mixture
    t, p = tp
    a, b, _, ax, bi = mix(family, cs, x, t)
    aa, bb = a * p / (R * t) ** 2, b * p / (R * t)
    lt = ell(family, z, bb)
    return [
        bi[i] / b * (z - 1) - math.log(z - bb) - aa / bb * (2 * ax[i] / a - bi[i] / b) * lt
        for i in range(len(x))
    ]


def rachford_rice(z: Sequence[float], k: Sequence[float]) -> float:
    """Return the Rachford-Rice root by brentq."""
    zs = np.array(z) / sum(z)
    ks = np.array(k)

    def g(v: float) -> float:
        return float(np.sum(zs * (ks - 1) / (1 + v * (ks - 1))))

    lo, hi = 1 / (1 - ks.max()), 1 / (1 - ks.min())
    w = hi - lo
    return optimize.brentq(g, lo + 1e-14 * w, hi - 1e-14 * w, xtol=1e-18, rtol=8.9e-16)


def flash(family: int, cs: Case, t: float, p: float) -> dict | None:
    """Return the two-phase flash by scipy.optimize.root on ln K, or None."""
    n = len(cs["tc"])
    z = cs["x"]
    lnk0 = [
        math.log(cs["pc"][i] / p) + 5.373 * (1 + cs["omega"][i]) * (1 - cs["tc"][i] / t)
        for i in range(n)
    ]

    def parts(lnk: np.ndarray) -> tuple:
        k = np.exp(lnk)
        v = rachford_rice(z, k)
        x = np.array(z) / sum(z) / (1 + v * (k - 1))
        y = k * x
        al, bl, _, _, _ = mix(family, cs, x, t)
        av, bv, _, _, _ = mix(family, cs, y, t)
        rt = R * t
        zl = phase_root(family, al * p / rt**2, bl * p / rt, 0)
        zv = phase_root(family, av * p / rt**2, bv * p / rt, 1)
        fl = ln_phi(family, (cs, x), (t, p), zl)
        fv = ln_phi(family, (cs, y), (t, p), zv)
        return lnk - (np.array(fl) - np.array(fv)), v, x, y, zl, zv

    try:
        sol = optimize.root(lambda u: parts(u)[0], lnk0, tol=1e-15)
        _, v, x, y, zl, zv = parts(sol.x)
    except (ValueError, ArithmeticError, IndexError):
        return None
    return {"v": v, "x": list(x), "y": list(y), "zl": zl, "zv": zv, "phase": 2.0}


def _val_omega(name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return omega_a or omega_b."""
    return omegas(int(a[0]))[0 if name == "omega_a" else 1]


def _val_m_factor(_name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return the m factor."""
    return m_factor(int(a[0]), a[1])


def _val_alpha(_name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return alpha."""
    return (1 + m_factor(int(a[0]), a[1]) * (1 - math.sqrt(a[2]))) ** 2


def _val_pure(name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return pure_a, pure_da_dt or pure_b."""
    res = pure(int(a[0]), a[1], a[2], a[3], a[4] if len(a) > 4 else 1.0)
    return res[["pure_a", "pure_da_dt", "pure_b"].index(name)]


def _val_wilson(name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return wilson_k, wilson_ln_k or wilson_pressure."""
    e = 5.373 * (1 + a[2]) * (1 - a[0] / a[3])
    p = a[1] if name == "wilson_pressure" else a[4]
    lnk = math.log(a[1] / p) + e
    return {"wilson_k": math.exp(lnk), "wilson_ln_k": lnk}.get(name, a[1] * math.exp(e))


def _val_z_roots(_name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return z_roots (a count or a root)."""
    zs = roots(int(a[0]), a[1], a[2])
    code = int(a[3])
    return float(len(zs)) if code == 0 else zs[code - 1] if code <= len(zs) else None


def _val_z_phase(_name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return z_phase."""
    return phase_root(int(a[0]), a[1], a[2], int(a[3]))


def _val_ln_phi_shift(_name: str, a: Sequence[float], _cases: dict[int, Case]) -> float | None:
    """Return ln_phi_shift."""
    return -a[0] * a[2] / (R * a[1])


def _val_translated_volume(_name: str, a: Sequence[float], cases: dict[int, Case]) -> float | None:
    """Return translated_volume."""
    cs = cases[int(a[0])]
    return a[1] - float(np.dot(cs["x"], cs["c"])) / sum(cs["x"])


def _val_rr(name: str, a: Sequence[float], cases: dict[int, Case]) -> float | None:
    """Return rachford_rice or phase_compositions."""
    cs = cases[int(a[0])]
    if name == "rachford_rice":
        return rachford_rice(cs["x"], cs["k"])
    n = len(cs["x"])
    i = int(a[2]) % n
    xi = cs["x"][i] / sum(cs["x"]) / (1 + a[1] * (cs["k"][i] - 1))
    return xi if int(a[2]) < n else cs["k"][i] * xi


def _val_mixture(name: str, a: Sequence[float], cases: dict[int, Case]) -> float | None:
    """Return a mixture function: mixture_params, ln_phi, residual_*, pressure or pt_flash."""
    fam, cs = int(a[0]), cases[int(a[1])]
    if name == "mixture_params":
        aa, b, da, ax, _ = mix(fam, cs, cs["x"], a[2])
        return [aa, b, da, *ax][int(a[3])]
    if name == "ln_phi":
        return ln_phi(fam, (cs, cs["x"]), (a[2], a[3]), a[4])[int(a[5])]
    if name.startswith("residual_"):
        aa, b, da, _, _ = mix(fam, cs, cs["x"], a[2])
        t, p, z = a[2], a[3], a[4]
        bb = b * p / (R * t)
        lt = ell(fam, z, bb)
        h = R * t * (z - 1) + (t * da - aa) * lt / b
        s = R * math.log(z - bb) + da * lt / b
        return {"residual_enthalpy": h, "residual_entropy": s}.get(name, h - t * s)
    if name == "pressure":
        aa, b, _, _, _ = mix(fam, cs, cs["x"], a[2])
        d1, d2 = DELTAS[fam]
        v = a[3]
        return R * a[2] / (v - b) - aa / ((v + d1 * b) * (v + d2 * b))
    res = flash(fam, cs, a[2], a[3])
    code = int(a[4])
    if res is None or code == 1:
        return None
    return [res["v"], 2.0, res["zl"], res["zv"], *res["x"], *res["y"]][code]


_VALUES: dict[str, Callable[[str, Sequence[float], dict[int, Case]], float | None]] = {
    "omega_a": _val_omega,
    "omega_b": _val_omega,
    "m_factor": _val_m_factor,
    "alpha": _val_alpha,
    "pure_a": _val_pure,
    "pure_da_dt": _val_pure,
    "pure_b": _val_pure,
    "wilson_k": _val_wilson,
    "wilson_ln_k": _val_wilson,
    "wilson_pressure": _val_wilson,
    "z_roots": _val_z_roots,
    "z_phase": _val_z_phase,
    "ln_phi_shift": _val_ln_phi_shift,
    "translated_volume": _val_translated_volume,
    "rachford_rice": _val_rr,
    "phase_compositions": _val_rr,
    "mixture_params": _val_mixture,
    "ln_phi": _val_mixture,
    "residual_enthalpy": _val_mixture,
    "residual_entropy": _val_mixture,
    "residual_gibbs": _val_mixture,
    "pressure": _val_mixture,
    "pt_flash": _val_mixture,
}


def value(name: str, a: Sequence[float], cases: dict[int, Case]) -> float | None:
    """Return the route X value of a row, or None where route X has no value."""
    handler = _VALUES.get(name)
    return None if handler is None else handler(name, a, cases)


def x_value(name: str, a: Sequence[float], cases: dict[int, Case]) -> float | None:
    """Return route X, or None on any numeric failure."""
    with np.errstate(all="ignore"):
        try:
            v = value(name, a, cases)
        except (ArithmeticError, ValueError, IndexError, RuntimeError):
            return None
    return None if v is None or not math.isfinite(v) else float(v)
