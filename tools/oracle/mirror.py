"""A float mirror of the methods of ricemath-cubic-eos (numpy scalars, float64 or float32).

Each function follows the method of the crate (seed modules) or of the stub module doc step by
step, in the float type `t` of the row (numpy.float64 or numpy.float32; numpy 2 keeps Python
numbers weak, so every operation stays in `t`). The generator compares it with the oracle:
the largest error sets the tolerance factor `k` of each function and type. The mirror is not
code under test. `math.fma` (correctly rounded in float64) stands for `mul_add`.

`NAIVE` holds plain forms that the fixture rows must reject (in float64).
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

Num = np.floating
Case = dict[str, list[float]]

R = "8.31446261815324"
OMEGA_A = {0: "0.421875", 1: "0.4274802335403414", 2: "0.4572355289213822"}
OMEGA_B = {0: "0.125", 1: "0.08664034996495772", 2: "0.07779607390388846"}
DELTA1 = {0: "0", 1: "1", 2: "2.414213562373095"}
DELTA2 = {0: "0", 1: "0", 2: "-0.41421356237309505"}
DDIFF = {0: "0", 1: "1", 2: "2.82842712474619"}
WILSON = "5.373"
MAX_ITER = 500
RR_MAX = 200


class NoConvergenceError(RuntimeError):
    """An iteration of the mirror did not stop."""


def c(t: type, v: str | float) -> Num:
    """Return T::from_f64 of a decimal literal."""
    return t(float(v))


def kind(family: int) -> int:
    """Return the constant set of a family (PR78 uses the PR constants)."""
    return min(family, 2)


def fma(t: type, a: Num, b: Num, d: Num) -> Num:
    """Return a * b + d with one rounding (to float64, then to t)."""
    return t(math.fma(float(a), float(b), float(d)))


# ---------------------------------------------------------------- seed: eos and mixing


def m_factor(t: type, family: int, omega: Num) -> Num:
    """Return the m factor (Horner)."""
    if family == 0:
        return t(0.0)
    if family == 1:
        return (c(t, "-0.176") * omega + c(t, "1.574")) * omega + c(t, "0.480")
    if family == 3 and omega > c(t, "0.491"):
        return (
            (c(t, "0.016666") * omega + c(t, "-0.164423")) * omega + c(t, "1.48503")
        ) * omega + c(t, "0.379642")
    return (c(t, "-0.26992") * omega + c(t, "1.54226")) * omega + c(t, "0.37464")


def alpha(t: type, family: int, omega: Num, tr: Num) -> Num:
    """Return (1 + m (1 - sqrt(tr)))^2."""
    s = t(1.0) + m_factor(t, family, omega) * (t(1.0) - np.sqrt(tr))
    return s * s


def pure(t: type, family: int, comp: tuple[Num, Num, Num], temp: Num) -> tuple[Num, Num, Num]:
    """Return (a, da/dT, b) of a pure component comp = (tc, pc, omega)."""
    tc, pc, omega = comp
    r = c(t, R)
    rtc = r * tc
    ac = c(t, OMEGA_A[kind(family)]) * rtc * rtc / pc
    mm = m_factor(t, family, omega)
    sq = np.sqrt(temp / tc)
    s = t(1.0) + mm * (t(1.0) - sq)
    a = ac * (s * s)
    da = -(ac * mm * s) / (tc * sq)
    b = c(t, OMEGA_B[kind(family)]) * r * tc / pc
    return a, da, b


def mixture_params(t: type, family: int, cs: Case, x: Sequence[Num], temp: Num) -> tuple:
    """Return (a, b, da/dT, [sum_j x_j a_ij]) by the method of src/mixing.rs."""
    n = len(cs["tc"])
    r = c(t, R)
    oa, ob = c(t, OMEGA_A[kind(family)]), c(t, OMEGA_B[kind(family)])
    sq, dsq, bi = [], [], []
    for i in range(n):
        tc, pc, om = t(cs["tc"][i]), t(cs["pc"][i]), t(cs["omega"][i])
        rtc = r * tc
        root = np.sqrt(oa * rtc * rtc / pc)
        mm = m_factor(t, family, om)
        st = np.sqrt(temp / tc)
        sq.append(root * (t(1.0) + mm * (t(1.0) - st)))
        dsq.append(-(root * mm) / (t(2.0) * tc * st))
        bi.append(ob * r * tc / pc)
    total = t(0.0)
    for v in x:
        total = total + v
    xs = [v / total for v in x]
    k = [t(v) for v in cs["kij"]] or [t(0.0)] * (n * n)
    a, b, da = t(0.0), t(0.0), t(0.0)
    sxa = []
    for i in range(n):
        s = t(0.0)
        for j in range(n):
            s = s + xs[j] * (t(1.0) - k[i * n + j]) * sq[j]
        sxa.append(sq[i] * s)
        a = a + xs[i] * sxa[i]
        b = b + xs[i] * bi[i]
        da = da + xs[i] * dsq[i] * s
    return a, b, t(2.0) * da, sxa, bi


def reduced(t: type, a: Num, b: Num, temp: Num, p: Num) -> tuple[Num, Num]:
    """Return (A, B) = (a p / (R T)^2, b p / (R T))."""
    rt = c(t, R) * temp
    return a * p / (rt * rt), b * p / rt


def log_term(t: type, family: int, z: Num, b: Num) -> Num:
    """Return L: ln_1p((d1 - d2) B / (Z + d2 B)) / (d1 - d2), and B / Z for van der Waals."""
    k = kind(family)
    if k == 0:
        return b / z
    d = c(t, DDIFF[k])
    return np.log1p(d * b / (z + c(t, DELTA2[k]) * b)) / d


def ln_z_minus_b(t: type, z: Num, b: Num) -> Num:
    """Return ln(Z - B), by ln_1p((Z - 1) - B) when |(Z - 1) - B| < 1/2."""
    w = (z - t(1.0)) - b
    if abs(w) < t(0.5):
        return np.log1p(w)
    return np.log(z - b)


# ---------------------------------------------------------------- row: roots


def cubic(t: type, family: int, a: Num, b: Num) -> tuple[Num, Num, Num]:
    """Return (c2, c1, c0)."""
    k = kind(family)
    d1, d2 = c(t, DELTA1[k]), c(t, DELTA2[k])
    u, w = d1 + d2, d1 * d2
    c2 = (u - t(1.0)) * b - t(1.0)
    c1 = (a + w * b * b) - u * b * (b + t(1.0))
    c0 = -(a * b + w * b * b * (b + t(1.0)))
    return c2, c1, c0


def polish(t: type, z: Num, cs: tuple[Num, Num, Num]) -> Num:
    """Return z after at most 4 Newton steps on the cubic (stop at |step| <= eps |z|)."""
    c2, c1, c0 = cs
    eps = t(np.finfo(t).eps)
    for _ in range(4):
        f = ((z + c2) * z + c1) * z + c0
        fp = (t(3.0) * z + t(2.0) * c2) * z + c1
        if fp == 0:
            break
        step = f / fp
        z = z - step
        if abs(step) <= eps * abs(z):
            break
    return z


def z_roots(t: type, family: int, a: Num, b: Num) -> list[Num]:
    """Return the roots Z > B, ascending."""
    cs = cubic(t, family, a, b)
    c2, c1, c0 = cs
    c23 = c2 / t(3.0)
    p = c1 - c2 * c23
    q = (t(2.0) * c23 * c23 * c23 - c23 * c1) + c0
    h = q / t(2.0)
    p3 = p / t(3.0)
    disc = h * h + p3 * p3 * p3
    if disc > 0:
        sd = np.sqrt(disc)
        w = np.cbrt(-h - sd if h >= 0 else -h + sd)
        tt = t(0.0) if w == 0 else w - p3 / w
    else:
        r = np.sqrt(-p3)
        if r == 0:
            tt = t(0.0)
        else:
            arg = min(max(-h / (r * r * r), t(-1.0)), t(1.0))
            tt = t(2.0) * r * np.cos(np.arccos(arg) / t(3.0))
    z1 = polish(t, tt - c23, cs)
    roots = [z1]
    if z1 == 0:
        e1, e0 = c2, c1
    else:
        e0 = -c0 / z1
        e1 = (e0 - c1) / z1
    d2 = e1 * e1 - t(4.0) * e0
    if d2 >= 0:
        qq = -(e1 + math.copysign(1.0, float(e1)) * np.sqrt(d2)) / t(2.0)
        pair = [qq, e0 / qq] if qq != 0 else [t(0.0), t(0.0)]
        roots += [polish(t, v, cs) for v in pair]
    return sorted(v for v in roots if v > b)


def gibbs(t: type, family: int, a: Num, b: Num, z: Num) -> Num:
    """Return g_res/RT of a root: (Z - 1) - ln(Z - B) - (A/B) L."""
    return ((z - t(1.0)) - ln_z_minus_b(t, z, b)) - a / b * log_term(t, family, z, b)


def z_phase(t: type, family: int, a: Num, b: Num, phase: int) -> Num:
    """Return the root of a phase: 0 liquid (smallest), 1 vapor (largest), 2 least g_res."""
    zs = z_roots(t, family, a, b)
    if phase == 0:
        return zs[0]
    if phase == 1:
        return zs[-1]
    best = zs[0]
    for z in zs[1:]:
        if gibbs(t, family, a, b, z) < gibbs(t, family, a, b, best):
            best = z
    return best


# ---------------------------------------------------------------- rows: fugacity, residual, volume


def ln_phi(
    t: type, family: int, mix: tuple[Case, Sequence[Num]], tp: tuple[Num, Num], z: Num
) -> list[Num]:
    """Return ln phi_i at Z (the derivative form); mix = (case, x) and tp = (T, p)."""
    cs, x = mix
    temp, p = tp
    a, b, _, sxa, bi = mixture_params(t, family, cs, x, temp)
    aa, bb = reduced(t, a, b, temp, p)
    k = kind(family)
    d1, d2 = c(t, DELTA1[k]), c(t, DELTA2[k])
    ell = log_term(t, family, z, bb)
    lzb = ln_z_minus_b(t, z, bb)
    q = bb / (z - bb) - aa * z / ((z + d1 * bb) * (z + d2 * bb))
    ab = aa / bb
    out = []
    for i in range(len(x)):
        r = bi[i] / b
        out.append((r * q - lzb) - ab * (t(2.0) * sxa[i] / a - r) * ell)
    return out


def residual(
    t: type, family: int, mix: tuple[Case, Sequence[Num]], tp: tuple[Num, Num], z: Num
) -> tuple:
    """Return (h_res, s_res, g_res) at Z; mix = (case, x) and tp = (T, p)."""
    cs, x = mix
    temp, p = tp
    a, b, da, _, _ = mixture_params(t, family, cs, x, temp)
    _, bb = reduced(t, a, b, temp, p)
    ell = log_term(t, family, z, bb)
    lzb = ln_z_minus_b(t, z, bb)
    r = c(t, R)
    rt = r * temp
    h = rt * (z - t(1.0)) + (temp * da - a) * ell / b
    s = r * lzb + da * ell / b
    g = (rt * (z - t(1.0)) - a * ell / b) - rt * lzb
    return h, s, g


def pressure(t: type, family: int, mix: tuple[Case, Sequence[Num]], temp: Num, v: Num) -> Num:
    """Return P = R T / (v - b) - a / ((v + d1 b)(v + d2 b)); mix = (case, x)."""
    cs, x = mix
    a, b, _, _, _ = mixture_params(t, family, cs, x, temp)
    k = kind(family)
    d1, d2 = c(t, DELTA1[k]), c(t, DELTA2[k])
    return c(t, R) * temp / (v - b) - a / ((v + d1 * b) * (v + d2 * b))


# ---------------------------------------------------------------- rows: Rachford-Rice, Wilson


def normalized(t: type, z: Sequence[Num]) -> list[Num]:
    """Return z_i / sum(z) (sum in index order)."""
    s = t(0.0)
    for v in z:
        s = s + v
    return [v / s for v in z]


def rachford_rice(t: type, z: Sequence[Num], k: Sequence[Num]) -> Num:
    """Return the vapor fraction by Newton with a bisection guard."""
    zs = normalized(t, z)
    used = [i for i in range(len(zs)) if zs[i] > 0]
    kmax = max(k[i] for i in used)
    kmin = min(k[i] for i in used)
    lo, hi = t(1.0) / (t(1.0) - kmax), t(1.0) / (t(1.0) - kmin)
    eps = t(np.finfo(t).eps)
    v = t(0.5)
    for _ in range(RR_MAX):
        g, gp = t(0.0), t(0.0)
        for i in used:
            km1 = k[i] - t(1.0)
            den = fma(t, km1, v, t(1.0))
            term = zs[i] * km1 / den
            g = g + term
            gp = gp - term * km1 / den
        if g == 0:
            return v
        if g > 0:
            lo = v
        else:
            hi = v
        vn = v - g / gp
        if not lo < vn < hi:
            vn = (lo + hi) / t(2.0)
        if abs(vn - v) <= t(4.0) * eps * abs(vn):
            return vn
        if hi - lo <= t(4.0) * eps * max(abs(lo), abs(hi)):
            return vn
        v = vn
    raise NoConvergenceError


def compositions(t: type, z: Sequence[Num], k: Sequence[Num], v: Num) -> tuple[list, list]:
    """Return (x, y) at the vapor fraction v."""
    zs = normalized(t, z)
    x = [zs[i] / fma(t, k[i] - t(1.0), v, t(1.0)) if zs[i] > 0 else t(0.0) for i in range(len(zs))]
    return x, [k[i] * x[i] for i in range(len(zs))]


def wilson_e(t: type, tc: Num, omega: Num, temp: Num) -> Num:
    """Return 5.373 (1 + omega) (1 - tc / T)."""
    return c(t, WILSON) * (t(1.0) + omega) * (t(1.0) - tc / temp)


# ---------------------------------------------------------------- row: flash


def update_lnk(t: type, lnk: list[Num], fl: Sequence[Num], fv: Sequence[Num]) -> Num:
    """Replace lnk by fl - fv in place and return the largest change."""
    delta = t(0.0)
    for i in range(len(lnk)):
        new = fl[i] - fv[i]
        delta = max(delta, abs(new - lnk[i]))
        lnk[i] = new
    return delta


def flash(t: type, family: int, cs: Case, temp: Num, p: Num) -> dict:
    """Return the PT flash by successive substitution from Wilson K values."""
    n = len(cs["tc"])
    z = [t(v) for v in cs["x"]]
    eps = t(np.finfo(t).eps)
    tol = t(4096.0) * eps
    tcs, pcs, oms = ([t(v) for v in cs[f]] for f in ("tc", "pc", "omega"))
    lnk = [np.log(pcs[i] / p) + wilson_e(t, tcs[i], oms[i], temp) for i in range(n)]

    def single(phase: int, v: Num) -> dict:
        zs = normalized(t, z)
        a, b, _, _, _ = mixture_params(t, family, cs, z, temp)
        aa, bb = reduced(t, a, b, temp, p)
        root = z_phase(t, family, aa, bb, 2)
        return {"phase": phase, "v": v, "x": zs, "y": zs, "zl": root, "zv": root}

    def state(lnk: list[Num]) -> tuple:
        k = [np.exp(v) for v in lnk]
        v = rachford_rice(t, z, k)
        x, y = compositions(t, z, k, v)
        al, bl, _, _, _ = mixture_params(t, family, cs, x, temp)
        zl = z_phase(t, family, *reduced(t, al, bl, temp, p), 0)
        av, bv, _, _, _ = mixture_params(t, family, cs, y, temp)
        zv = z_phase(t, family, *reduced(t, av, bv, temp, p), 1)
        return v, x, y, zl, zv

    used = [i for i in range(n) if z[i] > 0]
    for it in range(1, MAX_ITER + 1):
        if all(lnk[i] >= 0 for i in used):
            return single(1, t(1.0))
        if all(lnk[i] <= 0 for i in used):
            return single(0, t(0.0))
        _, x, y, zl, zv = state(lnk)
        fl = ln_phi(t, family, (cs, x), (temp, p), zl)
        fv = ln_phi(t, family, (cs, y), (temp, p), zv)
        if update_lnk(t, lnk, fl, fv) <= tol:
            v, x, y, zl, zv = state(lnk)
            if v <= 0:
                return single(0, t(0.0))
            if v >= 1:
                return single(1, t(1.0))
            return {"phase": 2, "v": v, "x": x, "y": y, "zl": zl, "zv": zv, "it": it, "lnk": lnk}
        if max(abs(v) for v in lnk) < c(t, "1e-4"):
            return single(3, t(math.nan))
    raise NoConvergenceError


# ---------------------------------------------------------------- dispatch


def case_x(t: type, cs: Case) -> list[Num]:
    """Return the feed of a case in the type t."""
    return [t(v) for v in cs["x"]]


def flash_out(res: dict, code: int, n: int) -> Num:
    """Return one output of a flash result (codes as in formulas.flash_value)."""
    if code == 0:
        return res["v"]
    if code == 1:
        return res["phase"]
    if code in {2, 3}:
        return res["zl" if code == 2 else "zv"]
    i = code - 4
    return res["x"][i] if i < n else res["y"][i - n]


def _run_omega(name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return omega_a or omega_b."""
    table = OMEGA_A if name == "omega_a" else OMEGA_B
    return c(t, table[kind(int(a[0]))])


def _run_m_factor(_name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return the m factor."""
    return m_factor(t, int(a[0]), a[1])


def _run_alpha(_name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return alpha."""
    return alpha(t, int(a[0]), a[1], a[2])


def _run_pure(name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return pure_a, pure_da_dt or pure_b."""
    temp = a[4] if len(a) > 4 else t(1.0)
    res = pure(t, int(a[0]), (a[1], a[2], a[3]), temp)
    return res[["pure_a", "pure_da_dt", "pure_b"].index(name)]


def _run_wilson(name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return wilson_k, wilson_ln_k or wilson_pressure."""
    e = wilson_e(t, a[0], a[2], a[3])
    if name == "wilson_pressure":
        return a[1] * np.exp(e)
    if name == "wilson_k":
        return a[1] / a[4] * np.exp(e)
    return np.log(a[1] / a[4]) + e


def _run_z_roots(_name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return z_roots (a count or a root)."""
    zs = z_roots(t, int(a[0]), a[1], a[2])
    code = int(a[3])
    return t(len(zs)) if code == 0 else zs[code - 1]


def _run_z_phase(_name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return z_phase."""
    return z_phase(t, int(a[0]), a[1], a[2], int(a[3]))


def _run_ln_phi_shift(_name: str, t: type, a: Sequence[Num], _cases: dict[int, Case]) -> Num:
    """Return ln_phi_shift."""
    return -(a[0] * a[2]) / (c(t, R) * a[1])


def _run_translated_volume(_name: str, t: type, a: Sequence[Num], cases: dict[int, Case]) -> Num:
    """Return translated_volume."""
    cs = cases[int(a[0])]
    xs = normalized(t, case_x(t, cs))
    s = t(0.0)
    for i in range(len(xs)):
        s = s + xs[i] * t(cs["c"][i])
    return a[1] - s


def _run_rr(name: str, t: type, a: Sequence[Num], cases: dict[int, Case]) -> Num:
    """Return rachford_rice or phase_compositions."""
    cs = cases[int(a[0])]
    z, k = case_x(t, cs), [t(v) for v in cs["k"]]
    if name == "rachford_rice":
        return rachford_rice(t, z, k)
    x, y = compositions(t, z, k, a[1])
    code = int(a[2])
    return x[code] if code < len(z) else y[code - len(z)]


def _run_mixture(name: str, t: type, a: Sequence[Num], cases: dict[int, Case]) -> Num:
    """Return a mixture function: mixture_params, ln_phi, residual_*, pressure or pt_flash."""
    fam, cs = int(a[0]), cases[int(a[1])]
    x = case_x(t, cs)
    if name == "mixture_params":
        aa, b, da, sxa, _ = mixture_params(t, fam, cs, x, a[2])
        return [aa, b, da, *sxa][int(a[3])]
    if name == "ln_phi":
        return ln_phi(t, fam, (cs, x), (a[2], a[3]), a[4])[int(a[5])]
    if name.startswith("residual_"):
        res = residual(t, fam, (cs, x), (a[2], a[3]), a[4])
        return res[["residual_enthalpy", "residual_entropy", "residual_gibbs"].index(name)]
    if name == "pressure":
        return pressure(t, fam, (cs, x), a[2], a[3])
    return flash_out(flash(t, fam, cs, a[2], a[3]), int(a[4]), len(x))


_RUNNERS: dict[str, Callable[[str, type, Sequence[Num], dict[int, Case]], Num]] = {
    "omega_a": _run_omega,
    "omega_b": _run_omega,
    "m_factor": _run_m_factor,
    "alpha": _run_alpha,
    "pure_a": _run_pure,
    "pure_da_dt": _run_pure,
    "pure_b": _run_pure,
    "wilson_k": _run_wilson,
    "wilson_ln_k": _run_wilson,
    "wilson_pressure": _run_wilson,
    "z_roots": _run_z_roots,
    "z_phase": _run_z_phase,
    "ln_phi_shift": _run_ln_phi_shift,
    "translated_volume": _run_translated_volume,
    "rachford_rice": _run_rr,
    "phase_compositions": _run_rr,
    "mixture_params": _run_mixture,
    "ln_phi": _run_mixture,
    "residual_enthalpy": _run_mixture,
    "residual_entropy": _run_mixture,
    "residual_gibbs": _run_mixture,
    "pressure": _run_mixture,
    "pt_flash": _run_mixture,
}


def run(name: str, t: type, a: Sequence[Num], cases: dict[int, Case]) -> Num:
    """Return the mirror value of a function at the arguments a (already in the type t)."""
    runner = _RUNNERS.get(name)
    if runner is None:
        msg = f"no mirror for {name}"
        raise KeyError(msg)
    return runner(name, t, a, cases)


def mirror(name: str, t: type, a: Sequence[float], cases: dict[int, Case]) -> float:
    """Return the mirror value as a Python float."""
    with np.errstate(all="ignore"):
        return float(run(name, t, [t(v) for v in a], cases))


# ---------------------------------------------------------------- plain forms (float64)


def naive_ln_phi(a: Sequence[float], cases: dict[int, Case]) -> float:
    """Return ln phi_i with ln(Z - B) and the plain log ratio."""
    fam, cs = int(a[0]), cases[int(a[1])]
    t = np.float64
    x = case_x(t, cs)
    aa, b, _, sxa, bi = mixture_params(t, fam, cs, x, t(a[2]))
    ra, rb = reduced(t, aa, b, t(a[2]), t(a[3]))
    k = kind(fam)
    z = t(a[4])
    d1, d2 = float(DELTA1[k]), float(DELTA2[k])
    ell = rb / z if k == 0 else math.log((z + d1 * rb) / (z + d2 * rb)) / (d1 - d2)
    q = z - 1
    i = int(a[5])
    r = bi[i] / b
    return float(r * q - math.log(z - rb) - ra / rb * (2 * sxa[i] / aa - r) * ell)


def naive_residual(a: Sequence[float], cases: dict[int, Case]) -> float:
    """Return s_res with ln(Z - B) and the plain log ratio."""
    fam, cs = int(a[0]), cases[int(a[1])]
    t = np.float64
    aa, b, da, _, _ = mixture_params(t, fam, cs, case_x(t, cs), t(a[2]))
    _, bb = reduced(t, aa, b, t(a[2]), t(a[3]))
    z = t(a[4])
    k = kind(fam)
    d1, d2 = float(DELTA1[k]), float(DELTA2[k])
    ell = bb / z if k == 0 else math.log((z + d1 * bb) / (z + d2 * bb)) / (d1 - d2)
    return float(float(R) * math.log(z - bb) + da * ell / b)


NAIVE: dict[str, Callable[[Sequence[float], dict[int, Case]], float]] = {
    "ln_phi": naive_ln_phi,
    "residual_entropy": naive_residual,
}
