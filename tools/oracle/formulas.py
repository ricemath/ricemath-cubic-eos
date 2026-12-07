"""The oracle of ricemath-cubic-eos: test cases, input rules, route O and route S (mpmath).

Route O evaluates the method form of each function at 60 digits. Route S is a second,
independent computation at 80 digits: the critical-point conditions by `findroot` for the
constants, numerical derivatives of the residual Helmholtz energy (`mpmath.diff`) for the
fugacity coefficients, the residual properties, the pressure and `da/dT`, another form of
the equation for the roots and for Rachford-Rice, and a Newton solution of the full
equilibrium equations for the flash. The generator stops when O and S differ.

The case table holds test inputs only. The component values are near those of real fluids as
the seed author recalls them; they are not property data and no table was copied.
"""

from __future__ import annotations

import math
import struct
from collections.abc import Callable, Sequence
from functools import cache

import mpmath
from mpmath import mp, mpf

Args = Sequence[float]
DPS_O = 60
DPS_S = 80
R_TEXT = "8.31446261815324"
WILSON = "5.373"
FAMILY_NAMES = {0: "van der Waals", 1: "SRK", 2: "PR", 3: "PR78"}
PHASES = {0: "liquid", 1: "vapor", 2: "stable"}

# ---------------------------------------------------------------- test cases
# Components: (tc K, pc Pa, omega), test inputs near the named fluids (recalled, not data).
COMP = {
    "c1": (190.564, 4.5992e6, 0.01142),
    "c2": (305.32, 4.8722e6, 0.0995),
    "c3": (369.89, 4.2512e6, 0.1521),
    "nc4": (425.125, 3.796e6, 0.201),
    "nc10": (617.7, 2.103e6, 0.4884),
    "nc16": (723.0, 1.4e6, 0.717),
    "co2": (304.1282, 7.3773e6, 0.22394),
    "n2": (126.192, 3.3958e6, 0.0372),
    "h2o": (647.096, 22.064e6, 0.3443),
}


def mixture(
    names: list[str], x: list[float], kij: dict[tuple[int, int], float] | None = None
) -> dict[str, list[float]]:
    """Return a case of components with the feed x and a symmetric kij (empty when None)."""
    n = len(names)
    k: list[float] = []
    if kij is not None:
        k = [0.0] * (n * n)
        for (i, j), v in kij.items():
            k[i * n + j] = v
            k[j * n + i] = v
    return {
        "tc": [COMP[c][0] for c in names],
        "pc": [COMP[c][1] for c in names],
        "omega": [COMP[c][2] for c in names],
        "kij": k,
        "x": x,
    }


RAW_CASES: dict[int, dict[str, list[float]]] = {
    1: mixture(["c1"], [1.0]),
    2: mixture(["c1", "nc4"], [0.4, 0.6]),
    3: mixture(["c1", "c2", "c3", "nc4", "nc10"], [0.5, 0.1, 0.1, 0.1, 0.2]),
    4: mixture(
        ["co2", "n2", "c1", "c3"],
        [0.3, 0.1, 0.4, 0.2],
        {(0, 1): -0.02, (0, 2): 0.1, (0, 3): 0.13, (1, 2): 0.03, (1, 3): 0.08},
    ),
    5: mixture(["c1", "nc16"], [0.7, 0.3]),
    6: mixture(["h2o"], [1.0]),
    7: mixture(["co2"], [1.0]),
    8: mixture(["c1", "c3"], [0.5, 0.5], {(0, 1): 0.02}),
    # Rachford-Rice cases: feed x and K values.
    20: {"x": [0.3, 0.3, 0.4], "k": [3.0, 1.2, 0.1]},
    21: {"x": [0.5, 0.5], "k": [1.000001, 0.999999]},
    22: {"x": [0.1, 0.2, 0.3, 0.4], "k": [1e5, 10.0, 0.5, 1e-8]},
    23: {"x": [0.01, 0.99], "k": [2.0, 0.99]},
    24: {"x": [0.99, 0.01], "k": [1.01, 0.5]},
    25: {"x": [0.1, 0.9], "k": [2.0, 0.5]},
    26: {
        "x": [0.05, 0.15, 0.1, 0.2, 0.1, 0.15, 0.05, 0.2],
        "k": [50.0, 8.0, 2.5, 1.3, 0.8, 0.3, 0.05, 1e-3],
    },
    27: {"x": [0.5, 0.5], "k": [2.0, 3.0]},
    28: {"x": [0.5, 0.5], "k": [2.0, 0.5, 0.1]},
    29: {"x": [-0.5, 1.5], "k": [2.0, 0.5]},
    # Error cases of the mixtures.
    30: {**mixture(["c1", "c3"], [0.5, 0.5]), "kij": [0.0, 0.1, 0.2, 0.0]},
    31: mixture(["c1", "c3"], [-0.1, 1.1]),
    32: mixture(["c1", "c3"], [0.5, 0.25, 0.25]),
    33: {**mixture(["c1", "c3"], [0.5, 0.5]), "pc": [4.5992e6, -1.0]},
    34: {**mixture(["c1", "c3"], [0.5, 0.5]), "kij": [0.0, 0.1, 0.1, 0.5]},
}
RAW_CASES[3]["c"] = [-5e-6, -4e-6, -3e-6, -2e-6, 1e-5]
RAW_CASES[2]["c"] = [-5e-6, 1e-6]
RAW_CASES[35] = {"x": [0.5, 0.5], "c": [1e-6]}


def f32(v: float) -> float:
    """Return the float32 value nearest to v, as a Python float (exact in both types)."""
    return struct.unpack("f", struct.pack("f", v))[0]


CASES = {
    cid: {k: [f32(v) for v in vs] for k, vs in case.items()} for cid, case in RAW_CASES.items()
}


def case(code: float) -> dict[str, list[float]]:
    """Return the case of a code."""
    return CASES[int(code)]


# ---------------------------------------------------------------- input rules


def bad(name: str) -> str:
    """Return the error text of an invalid argument."""
    return f"InvalidInput:{name}"


def finite(v: float) -> bool:
    """Return True for a finite number."""
    return math.isfinite(v)


def positive(name: str, v: float) -> str | None:
    """Return the error when v is not finite and > 0."""
    return None if finite(v) and v > 0 else bad(name)


def first(*checks: str | None) -> str | None:
    """Return the first error of the checks."""
    return next((c for c in checks if c is not None), None)


def omega_rule(v: float) -> str | None:
    """Return the error when omega is not finite and in [-1, 3]."""
    return None if finite(v) and -1 <= v <= 3 else bad("omega")


def comp_rule(tc: float, pc: float, omega: float) -> str | None:
    """Return the error of a component (tc, pc, omega)."""
    return first(positive("tc", tc), positive("pc", pc), omega_rule(omega))


def root_factor_ok(family: int, omega: float, tr: float) -> bool:
    """Return True when 1 + m (1 - sqrt(tr)) > 0 (computed at 60 digits)."""
    with mp.workdps(DPS_O):
        return family == 0 or 1 + m_o(family, m(omega)) * (1 - mpmath.sqrt(m(tr))) > 0


def mixture_rule(c: dict[str, list[float]]) -> str | None:
    """Return the error of Mixture::new for a case."""
    n = len(c["tc"])
    for i in range(n):
        err = comp_rule(c["tc"][i], c["pc"][i], c["omega"][i])
        if err:
            return err
    k = c["kij"]
    if k and len(k) != n * n:
        return bad("kij")
    for i in range(n if k else 0):
        for j in range(n):
            v = k[i * n + j]
            if not finite(v) or v >= 1 or v != k[j * n + i] or (i == j and v != 0):
                return bad("kij")
    return None


def fraction_rule(name: str, x: list[float], n: int) -> str | None:
    """Return the error of a fraction slice (length n, finite, >= 0, sum > 0)."""
    if len(x) != n or any(not finite(v) or v < 0 for v in x) or sum(x) <= 0:
        return bad(name)
    return None


def mix_rule(c: dict[str, list[float]], t: float, family: int) -> str | None:
    """Return the error of mixture_params for a case and a temperature (work is long enough)."""
    n = len(c["tc"])
    err = first(mixture_rule(c), fraction_rule("x", c["x"], n), positive("t", t))
    if err:
        return err
    if not all(root_factor_ok(family, c["omega"][i], t / c["tc"][i]) for i in range(n)):
        return bad("t")
    return None


def rr_rule(c: dict[str, list[float]]) -> str | None:
    """Return the error of rachford_rice for a case."""
    z, k = c["x"], c["k"]
    err = fraction_rule("z", z, len(z)) if z else bad("z")
    if err:
        return err
    if len(k) != len(z) or any(not finite(v) or v <= 0 for v in k):
        return bad("k")
    used = [k[i] for i in range(len(z)) if z[i] > 0]
    if not (max(used) > 1 and min(used) < 1):
        return bad("k")
    return None


def _rule_alpha(a: Args) -> str | None:
    """Return the error of alpha."""
    err = first(omega_rule(a[1]), positive("tr", a[2]))
    if err is None and not root_factor_ok(int(a[0]), a[1], a[2]):
        return bad("tr")
    return err


def _rule_pure_a(a: Args) -> str | None:
    """Return the error of pure_a and pure_da_dt."""
    err = first(comp_rule(a[1], a[2], a[3]), positive("t", a[4]))
    if err is None and not root_factor_ok(int(a[0]), a[3], a[4] / a[1]):
        return bad("t")
    return err


def _rule_wilson_k(a: Args) -> str | None:
    """Return the error of wilson_k and wilson_ln_k."""
    return first(comp_rule(a[0], a[1], a[2]), positive("t", a[3]), positive("p", a[4]))


def _rule_z_roots(a: Args) -> str | None:
    """Return the error of z_roots and z_phase."""
    ok_a = finite(a[1]) and a[1] >= 0
    return first(None if ok_a else bad("a"), positive("b", a[2]))


def _rule_translated_volume(a: Args) -> str | None:
    """Return the error of translated_volume."""
    c = case(a[0])
    n = len(c.get("c", []))
    err = fraction_rule("x", c["x"], len(c["x"]))
    if err:
        return err
    if n != len(c["x"]):
        return bad("c")
    return None if finite(a[1]) else bad("v")


def _rule_pt_flash(a: Args) -> str | None:
    """Return the error of pt_flash."""
    c, fam = case(a[1]), int(a[0])
    n = len(c["tc"])
    err = first(mixture_rule(c), fraction_rule("z", c["x"], n), positive("t", a[2]))
    err = first(err, positive("p", a[3]))
    if err is None and not all(
        root_factor_ok(fam, c["omega"][i], a[2] / c["tc"][i]) for i in range(n)
    ):
        return bad("t")
    return err


def _rule_pressure(a: Args) -> str | None:
    """Return the error of pressure."""
    c, fam = case(a[1]), int(a[0])
    err = first(mix_rule(c, a[2], fam), positive("v", a[3]))
    if err is None and not m(a[3]) > mix_o(fam, c, a[2])[1]:
        return bad("v")
    return err


def _rule_residual(a: Args) -> str | None:
    """Return the error of ln_phi and the residual properties: (family, case, t, p, z, ...)."""
    c, fam = case(a[1]), int(a[0])
    err = first(mix_rule(c, a[2], fam), positive("p", a[3]), positive("z", a[4]))
    if err is None and not m(a[4]) > reduced_o(fam, c, a[2], a[3])[1]:
        return bad("z")
    return err


_RULES: dict[str, Callable[[Args], str | None]] = {
    "omega_a": lambda _a: None,
    "omega_b": lambda _a: None,
    "m_factor": lambda a: omega_rule(a[1]),
    "alpha": _rule_alpha,
    "pure_a": _rule_pure_a,
    "pure_da_dt": _rule_pure_a,
    "pure_b": lambda a: comp_rule(a[1], a[2], a[3]),
    "wilson_k": _rule_wilson_k,
    "wilson_ln_k": _rule_wilson_k,
    "wilson_pressure": lambda a: first(comp_rule(a[0], a[1], a[2]), positive("t", a[3])),
    "z_roots": _rule_z_roots,
    "z_phase": _rule_z_roots,
    "ln_phi_shift": lambda a: first(
        None if finite(a[0]) else bad("c"), positive("t", a[1]), positive("p", a[2])
    ),
    "translated_volume": _rule_translated_volume,
    "rachford_rice": lambda a: rr_rule(case(a[0])),
    "phase_compositions": lambda a: phase_rule(case(a[0]), a[1]),
    "mixture_params": lambda a: mix_rule(case(a[1]), a[2], int(a[0])),
    "pt_flash": _rule_pt_flash,
    "pressure": _rule_pressure,
}


def check(name: str, a: Args) -> str | None:
    """Return the error of a function at the arguments, or None."""
    return _RULES.get(name, _rule_residual)(a)


def phase_rule(c: dict[str, list[float]], v: float) -> str | None:
    """Return the error of phase_compositions for a case and v."""
    z, k = c["x"], c["k"]
    err = fraction_rule("z", z, len(z)) if z else bad("z")
    if err:
        return err
    if len(k) != len(z) or any(not finite(x) or x <= 0 for x in k):
        return bad("k")
    if not finite(v):
        return bad("v")
    with mp.workdps(DPS_O):
        if any(1 + m(v) * (m(k[i]) - 1) <= 0 for i in range(len(z)) if z[i] > 0):
            return bad("v")
    return None


# ---------------------------------------------------------------- constants and pure fluids


def m(v: float) -> mpf:
    """Return the exact value of a binary float."""
    return mpf(v)


def gas() -> mpf:
    """Return the molar gas constant (exact since 2019)."""
    return mpf(R_TEXT)


def deltas(family: int) -> tuple[mpf, mpf]:
    """Return (delta1, delta2) of the family."""
    if family == 0:
        return mpf(0), mpf(0)
    if family == 1:
        return mpf(1), mpf(0)
    return 1 + mpmath.sqrt(2), 1 - mpmath.sqrt(2)


def triple_root(family: int) -> tuple[mpf, mpf]:
    """Return (Omega_a, Omega_b) from the triple root of the cubic at the critical point."""
    d1, d2 = deltas(family)
    u, w = d1 + d2, d1 * d2

    def parts(beta: mpf) -> tuple[mpf, mpf]:
        zc = (1 - (u - 1) * beta) / 3
        return 3 * zc * zc - w * beta * beta + u * beta * (beta + 1), zc

    def f(beta: mpf) -> mpf:
        oa, zc = parts(beta)
        return oa * beta + w * beta * beta * (beta + 1) - zc**3

    beta = mpmath.findroot(f, mpf("0.08"))
    return parts(beta)[0], beta


@cache
def omegas_o(family: int) -> tuple[mpf, mpf]:
    """Return (Omega_a, Omega_b) at 60 digits (route O)."""
    with mp.workdps(DPS_O + 10):
        return triple_root(family)


@cache
def omegas_s(family: int) -> tuple[mpf, mpf]:
    """Return (Omega_a, Omega_b) from dP/dv = d2P/dv2 = 0 and P = 1 (route S, 80 digits)."""
    with mp.workdps(DPS_S + 20):
        d1, d2 = deltas(family)

        def pr(v: mpf, oa: mpf, ob: mpf) -> mpf:
            return 1 / (v - ob) - oa / ((v + d1 * ob) * (v + d2 * ob))

        def eqs(oa: mpf, ob: mpf, v: mpf) -> list[mpf]:
            return [
                pr(v, oa, ob) - 1,
                mpmath.diff(lambda s: pr(s, oa, ob), v, 1),
                mpmath.diff(lambda s: pr(s, oa, ob), v, 2),
            ]

        oa, ob = omegas_o(family)
        zc = (1 - (d1 + d2 - 1) * ob) / 3
        sol = mpmath.findroot(eqs, (oa * (1 + mpf(10) ** -8), ob, zc))
        return sol[0], sol[1]


def m_o(family: int, omega: mpf) -> mpf:
    """Return the m factor of the family (Horner, as the crate)."""
    if family == 0:
        return mpf(0)
    if family == 1:
        return (mpf("-0.176") * omega + mpf("1.574")) * omega + mpf("0.480")
    if family == 3 and omega > mpf("0.491"):
        c = [mpf("0.016666"), mpf("-0.164423"), mpf("1.48503"), mpf("0.379642")]
        return ((c[0] * omega + c[1]) * omega + c[2]) * omega + c[3]
    return (mpf("-0.26992") * omega + mpf("1.54226")) * omega + mpf("0.37464")


def m_s(family: int, omega: mpf) -> mpf:
    """Return the m factor as the plain polynomial."""
    if family == 0:
        return mpf(0)
    if family == 1:
        return mpf("0.480") + mpf("1.574") * omega - mpf("0.176") * omega**2
    if family == 3 and omega > mpf("0.491"):
        return (
            mpf("0.379642")
            + mpf("1.48503") * omega
            - mpf("0.164423") * omega**2
            + mpf("0.016666") * omega**3
        )
    return mpf("0.37464") + mpf("1.54226") * omega - mpf("0.26992") * omega**2


def alpha_o(family: int, omega: mpf, tr: mpf) -> mpf:
    """Return alpha = (1 + m (1 - sqrt(tr)))^2."""
    s = 1 + m_o(family, omega) * (1 - mpmath.sqrt(tr))
    return s * s


def pure_o(family: int, tc: mpf, pc: mpf, omega: mpf, t: mpf) -> tuple[mpf, mpf, mpf]:
    """Return (a, da/dT, b) of a pure component (route O)."""
    oa, ob = omegas_o(family)
    r = gas()
    ac = oa * (r * tc) ** 2 / pc
    mm = m_o(family, omega)
    sq = mpmath.sqrt(t / tc)
    s = 1 + mm * (1 - sq)
    return ac * s * s, -ac * mm * s / (tc * sq), ob * r * tc / pc


def pure_s(
    family: int, comp: tuple[mpf, mpf, mpf], t: mpf, *, deriv: bool = True
) -> tuple[mpf, mpf, mpf]:
    """Return (a, da/dT, b) with the route S constants and a numerical derivative.

    The component comp is (tc, pc, omega).
    """
    tc, pc, omega = comp
    oa, ob = omegas_s(family)
    r = gas()

    def a_of(tt: mpf) -> mpf:
        s = 1 + m_s(family, omega) * (1 - mpmath.sqrt(tt / tc))
        return oa * r * r * tc * tc / pc * s * s

    da = mpmath.diff(a_of, t) if deriv else mpf(0)
    return a_of(t), da, ob * r * tc / pc


# ---------------------------------------------------------------- mixtures


def comps(c: dict[str, list[float]]) -> list[tuple[mpf, mpf, mpf]]:
    """Return the components of a case as exact values."""
    return [(m(c["tc"][i]), m(c["pc"][i]), m(c["omega"][i])) for i in range(len(c["tc"]))]


def kij_of(c: dict[str, list[float]], i: int, j: int) -> mpf:
    """Return k_ij of a case (0 for an empty table)."""
    n = len(c["tc"])
    return m(c["kij"][i * n + j]) if c["kij"] else mpf(0)


def fractions(x: Sequence[float]) -> list[mpf]:
    """Return the normalized fractions."""
    s = mpmath.fsum(m(v) for v in x)
    return [m(v) / s for v in x]


def mix_o(
    family: int, c: dict[str, list[float]], t: float, x: Sequence[mpf] | None = None
) -> tuple[mpf, mpf, mpf, list[mpf]]:
    """Return (a, b, da/dT, sum_j x_j a_ij) of the mixture (route O, method form)."""
    xs = fractions(c["x"]) if x is None else list(x)
    tt = m(t)
    oa, ob = omegas_o(family)
    r = gas()
    sq, dsq, bi = [], [], []
    for tc, pc, om in comps(c):
        ac = oa * (r * tc) ** 2 / pc
        mm = m_o(family, om)
        root = mpmath.sqrt(tt / tc)
        sq.append(mpmath.sqrt(ac) * (1 + mm * (1 - root)))
        dsq.append(-mpmath.sqrt(ac) * mm / (2 * tc * root))
        bi.append(ob * r * tc / pc)
    n = len(xs)
    sums = [mpmath.fsum(xs[j] * (1 - kij_of(c, i, j)) * sq[j] for j in range(n)) for i in range(n)]
    sxa = [sq[i] * sums[i] for i in range(n)]
    a = mpmath.fsum(xs[i] * sxa[i] for i in range(n))
    b = mpmath.fsum(xs[i] * bi[i] for i in range(n))
    da = 2 * mpmath.fsum(xs[i] * dsq[i] * sums[i] for i in range(n))
    return a, b, da, sxa


def mix_s(
    family: int, c: dict[str, list[float]], t: float, x: Sequence[mpf] | None = None
) -> tuple[mpf, mpf, mpf, list[mpf]]:
    """Return (a, b, da/dT, sum_j x_j a_ij) by the double sum of sqrt(a_i a_j) (route S)."""
    xs = fractions(c["x"]) if x is None else list(x)
    n = len(xs)
    cs = comps(c)

    def aij(tt: mpf) -> list[list[mpf]]:
        ai = [pure_s(family, cs[i], tt, deriv=False)[0] for i in range(n)]
        return [
            [mpmath.sqrt(ai[i] * ai[j]) * (1 - kij_of(c, i, j)) for j in range(n)] for i in range(n)
        ]

    def a_of(tt: mpf) -> mpf:
        g = aij(tt)
        return mpmath.fsum(xs[i] * xs[j] * g[i][j] for i in range(n) for j in range(n))

    g = aij(m(t))
    sxa = [mpmath.fsum(xs[j] * g[i][j] for j in range(n)) for i in range(n)]
    b = mpmath.fsum(xs[i] * pure_s(family, cs[i], m(t), deriv=False)[2] for i in range(n))
    return a_of(m(t)), b, mpmath.diff(a_of, m(t)), sxa


def reduced_o(family: int, c: dict[str, list[float]], t: float, p: float) -> tuple[mpf, mpf]:
    """Return (A, B) of the case feed (route O)."""
    a, b, _, _ = mix_o(family, c, t)
    rt = gas() * m(t)
    return a * m(p) / (rt * rt), b * m(p) / rt


def lterm(family: int, z: mpf, b: mpf) -> mpf:
    """Return L = ln((Z + d1 B)/(Z + d2 B)) / (d1 - d2), and B/Z for van der Waals."""
    d1, d2 = deltas(family)
    if family == 0:
        return b / z
    return mpmath.log((z + d1 * b) / (z + d2 * b)) / (d1 - d2)


# ---------------------------------------------------------------- roots


def cubic(family: int, a: mpf, b: mpf) -> tuple[mpf, mpf, mpf]:
    """Return (c2, c1, c0) of Z^3 + c2 Z^2 + c1 Z + c0."""
    d1, d2 = deltas(family)
    u, w = d1 + d2, d1 * d2
    return (u - 1) * b - 1, a + w * b * b - u * b * (b + 1), -(a * b + w * b * b * (b + 1))


def roots_o(family: int, a: mpf, b: mpf) -> list[mpf]:
    """Return the real roots Z > B, ascending (mpmath polyroots)."""
    c2, c1, c0 = cubic(family, a, b)
    rs = mpmath.polyroots([1, c2, c1, c0], maxsteps=200, extraprec=200)
    tiny = mpf(10) ** (-(mp.dps - 15))
    real = sorted(mpmath.re(r) for r in rs if abs(mpmath.im(r)) <= tiny * (1 + abs(r)))
    return [r for r in real if r > b]


def roots_s(family: int, a: mpf, b: mpf, start: list[mpf]) -> list[mpf]:
    """Return the roots of 1 = 1/(Z - B) - A/((Z + d1 B)(Z + d2 B)), polished from start."""
    d1, d2 = deltas(family)

    def f(z: mpf) -> mpf:
        return 1 / (z - b) - a / ((z + d1 * b) * (z + d2 * b)) - 1

    return [mpmath.findroot(f, z0) for z0 in start]


def gibbs_dep(family: int, a: mpf, b: mpf, z: mpf) -> mpf:
    """Return g_res/RT of a root: Z - 1 - ln(Z - B) - (A/B) L."""
    return z - 1 - mpmath.log(z - b) - a / b * lterm(family, z, b)


def gibbs_dep_s(family: int, a: mpf, b: mpf, z: mpf) -> mpf:
    """Return g_res/RT from the residual Helmholtz energy: A_res/(nRT) + Z - 1 - ln Z."""
    d1, d2 = deltas(family)
    if family == 0:
        ares = -mpmath.log(1 - b / z) - a / z
    else:
        ares = -mpmath.log(1 - b / z) - a / (b * (d1 - d2)) * mpmath.log(
            (z + d1 * b) / (z + d2 * b)
        )
    return ares + z - 1 - mpmath.log(z)


def select(zs: list[mpf], phase: int, gfun: Callable[[mpf], mpf]) -> mpf:
    """Return the root of a phase: 0 smallest, 1 largest, 2 least g_res (first on a tie)."""
    if phase == 0:
        return zs[0]
    if phase == 1:
        return zs[-1]
    best = zs[0]
    for z in zs[1:]:
        if gfun(z) < gfun(best):
            best = z
    return best


def phase_root_o(family: int, a: mpf, b: mpf, phase: int) -> mpf:
    """Return the root of a phase (route O)."""
    return select(roots_o(family, a, b), phase, lambda z: gibbs_dep(family, a, b, z))


# ---------------------------------------------------------------- fugacity and residual properties


def ln_phi_o(
    family: int,
    c: dict[str, list[float]],
    tp: tuple[float, float],
    z: mpf,
    x: Sequence[mpf] | None = None,
) -> list[mpf]:
    """Return ln phi_i at the given Z (route O, the derivative form valid for any Z > B)."""
    t, p = tp
    a, b, _, sxa = mix_o(family, c, t, x)
    rt = gas() * m(t)
    aa, bb = a * m(p) / (rt * rt), b * m(p) / rt
    d1, d2 = deltas(family)
    q = bb / (z - bb) - aa * z / ((z + d1 * bb) * (z + d2 * bb))
    lzb = mpmath.log(z - bb)
    ell = lterm(family, z, bb)
    out = []
    for i, (tc, pc, _) in enumerate(comps(c)):
        bi = omegas_o(family)[1] * gas() * tc / pc / b
        out.append(bi * q - lzb - aa / bb * (2 * sxa[i] / a - bi) * ell)
    return out


def ares_rt(family: int, c: dict[str, list[float]], tt: mpf, vol: mpf, ns: Sequence[mpf]) -> mpf:
    """Return A_res / (R T_ref) for amounts ns in the volume vol at the temperature tt.

    Uses the route S mixture (double sum, critical-point constants).
    """
    total = mpmath.fsum(ns)
    xs = [v / total for v in ns]
    a, b, _, _ = mix_at(family, c, tt, xs)
    bn = total * b
    d1, d2 = deltas(family)
    if family == 0:
        att = total * total * a / vol
    else:
        att = total * total * a / (bn * (d1 - d2)) * mpmath.log((vol + d1 * bn) / (vol + d2 * bn))
    return -total * gas() * tt * mpmath.log(1 - bn / vol) - att


def mix_at(family: int, c: dict[str, list[float]], tt: mpf, xs: Sequence[mpf]) -> tuple:
    """Return (a, b) of the route S mixture at an mpf temperature."""
    n = len(xs)
    cs = comps(c)
    ps = [pure_s(family, cs[i], tt, deriv=False) for i in range(n)]
    a = mpmath.fsum(
        xs[i] * xs[j] * mpmath.sqrt(ps[i][0] * ps[j][0]) * (1 - kij_of(c, i, j))
        for i in range(n)
        for j in range(n)
    )
    b = mpmath.fsum(xs[i] * ps[i][2] for i in range(n))
    return a, b, None, None


def ln_phi_s(
    family: int,
    c: dict[str, list[float]],
    tp: tuple[float, float],
    z: mpf,
    x: Sequence[mpf] | None = None,
) -> list[mpf]:
    """Return ln phi_i = d(A_res/RT)/dn_i at constant T, V minus ln Z (route S)."""
    t, p = tp
    xs = fractions(c["x"]) if x is None else list(x)
    tt = m(t)
    vol = z * gas() * tt / m(p)
    out = []
    for i in range(len(xs)):

        def f(h: mpf, i: int = i) -> mpf:
            ns = [xs[j] + (h if j == i else 0) for j in range(len(xs))]
            return ares_rt(family, c, tt, vol, ns) / (gas() * tt)

        out.append(mpmath.diff(f, mpf(0)) - mpmath.log(z))
    return out


def residual_o(family: int, c: dict[str, list[float]], t: float, p: float, z: mpf) -> tuple:
    """Return (h_res, s_res, g_res) at the given Z (route O)."""
    a, b, da, _ = mix_o(family, c, t)
    tt = m(t)
    rt = gas() * tt
    bb = b * m(p) / rt
    ell = lterm(family, z, bb)
    h = rt * (z - 1) + (tt * da - a) * ell / b
    s = gas() * mpmath.log(z - bb) + da * ell / b
    g = rt * (z - 1) - a * ell / b - rt * mpmath.log(z - bb)
    return h, s, g


def residual_s(family: int, c: dict[str, list[float]], t: float, p: float, z: mpf) -> tuple:
    """Return (h_res, s_res, g_res) from T-derivatives of A_res at constant V (route S)."""
    xs = fractions(c["x"])
    tt = m(t)
    vol = z * gas() * tt / m(p)

    def ares(t2: mpf) -> mpf:
        return ares_rt(family, c, t2, vol, xs)

    a0 = ares(tt)
    sv = -mpmath.diff(ares, tt)
    u = a0 + tt * sv
    h = u + gas() * tt * (z - 1)
    s = sv + gas() * mpmath.log(z)
    return h, s, h - tt * s


def pressure_o(family: int, c: dict[str, list[float]], t: float, v: float) -> mpf:
    """Return P = R T / (v - b) - a / ((v + d1 b)(v + d2 b)) (route O)."""
    a, b, _, _ = mix_o(family, c, t)
    d1, d2 = deltas(family)
    vv = m(v)
    return gas() * m(t) / (vv - b) - a / ((vv + d1 * b) * (vv + d2 * b))


def pressure_s(family: int, c: dict[str, list[float]], t: float, v: float) -> mpf:
    """Return P = R T / v - dA_res/dV (route S)."""
    xs = fractions(c["x"])
    tt = m(t)
    return gas() * tt / m(v) - mpmath.diff(lambda vol: ares_rt(family, c, tt, vol, xs), m(v))


# ---------------------------------------------------------------- Rachford-Rice and flash


def rr_g(z: Sequence[mpf], k: Sequence[mpf], v: mpf) -> mpf:
    """Return the Rachford-Rice function."""
    return mpmath.fsum(z[i] * (k[i] - 1) / (1 + v * (k[i] - 1)) for i in range(len(z)))


def rr_bracket(z: Sequence[mpf], k: Sequence[mpf]) -> tuple[mpf, mpf]:
    """Return (V_min, V_max) of the components with z_i > 0."""
    used = [k[i] for i in range(len(z)) if z[i] > 0]
    return 1 / (1 - max(used)), 1 / (1 - min(used))


def rr_o(z: Sequence[mpf], k: Sequence[mpf]) -> mpf:
    """Return the Rachford-Rice root by bisection and Newton (route O)."""
    lo, hi = rr_bracket(z, k)
    width = hi - lo
    lo2, hi2 = lo + width * mpf(10) ** -40, hi - width * mpf(10) ** -40
    for _ in range(400):
        mid = (lo2 + hi2) / 2
        if rr_g(z, k, mid) > 0:
            lo2 = mid
        else:
            hi2 = mid
    return mpmath.findroot(lambda v: rr_g(z, k, v), (lo2 + hi2) / 2)


def rr_s(z: Sequence[mpf], k: Sequence[mpf], start: mpf) -> mpf:
    """Return the root of (V - V_min)(V_max - V) g(V) (route S)."""
    lo, hi = rr_bracket(z, k)
    return mpmath.findroot(lambda v: (v - lo) * (hi - v) * rr_g(z, k, v), start)


def compositions(z: Sequence[mpf], k: Sequence[mpf], v: mpf) -> tuple[list[mpf], list[mpf]]:
    """Return (x, y) of a vapor fraction (route O)."""
    x = [z[i] / (1 + v * (k[i] - 1)) for i in range(len(z))]
    return x, [k[i] * x[i] for i in range(len(z))]


def wilson_ln_k_o(tc: mpf, pc: mpf, omega: mpf, t: mpf, p: mpf) -> mpf:
    """Return the Wilson ln K."""
    return mpmath.log(pc / p) + mpf(WILSON) * (1 + omega) * (1 - tc / t)


def flash_equations(
    family: int, c: dict[str, list[float]], t: float, p: float, lnk: Sequence[mpf]
) -> tuple[list[mpf], mpf, list[mpf], list[mpf], mpf, mpf]:
    """Return (residuals, V, x, y, Z_L, Z_V) of the successive substitution map at ln K."""
    z = fractions(c["x"])
    k = [mpmath.exp(v) for v in lnk]
    v = rr_o(z, k)
    x, y = compositions(z, k, v)
    rt = gas() * m(t)
    al, bl, _, _ = mix_o(family, c, t, x)
    av, bv, _, _ = mix_o(family, c, t, y)
    zl = phase_root_o(family, al * m(p) / rt**2, bl * m(p) / rt, 0)
    zv = phase_root_o(family, av * m(p) / rt**2, bv * m(p) / rt, 1)
    fl = ln_phi_o(family, c, (t, p), zl, x)
    fv = ln_phi_o(family, c, (t, p), zv, y)
    res = [lnk[i] - (fl[i] - fv[i]) for i in range(len(z))]
    return res, v, x, y, zl, zv


def flash_o(family: int, c: dict[str, list[float]], t: float, p: float, start: list[float]) -> dict:
    """Return the two-phase flash solution by Newton on ln K from a float start (route O)."""
    n = len(start)

    def f(*lnk: mpf) -> list[mpf]:
        return flash_equations(family, c, t, p, list(lnk))[0]

    sol = mpmath.findroot(f, [m(v) for v in start])
    lnk = [sol[i] for i in range(n)] if n > 1 else [sol]
    _, v, x, y, zl, zv = flash_equations(family, c, t, p, lnk)
    return {"v": v, "x": x, "y": y, "zl": zl, "zv": zv}


def flash_s(family: int, c: dict[str, list[float]], t: float, p: float, o: dict) -> dict:
    """Return the flash by Newton on (x, y, V) with the route S fugacities (route S)."""
    z = fractions(c["x"])
    n = len(z)
    rt = gas() * m(t)

    def unpack(u: Sequence[mpf]) -> tuple[list[mpf], list[mpf], mpf]:
        return list(u[:n]), list(u[n : 2 * n]), u[2 * n]

    def f(*u: mpf) -> list[mpf]:
        x, y, v = unpack(u)
        al, bl, _, _ = mix_at(family, c, m(t), x)
        av, bv, _, _ = mix_at(family, c, m(t), y)
        zl = roots_o(family, al * m(p) / rt**2, bl * m(p) / rt)[0]
        zv = roots_o(family, av * m(p) / rt**2, bv * m(p) / rt)[-1]
        fl = ln_phi_s(family, c, (t, p), zl, x)
        fv = ln_phi_s(family, c, (t, p), zv, y)
        eq = [(1 - v) * x[i] + v * y[i] - z[i] for i in range(n)]
        eq += [mpmath.log(x[i]) + fl[i] - mpmath.log(y[i]) - fv[i] for i in range(n)]
        eq.append(mpmath.fsum(y) - mpmath.fsum(x))
        return eq

    start = [*o["x"], *o["y"], o["v"]]
    sol = mpmath.findroot(f, start)
    x, y, v = unpack([sol[i] for i in range(2 * n + 1)])
    al, bl, _, _ = mix_at(family, c, m(t), x)
    av, bv, _, _ = mix_at(family, c, m(t), y)
    zl = roots_o(family, al * m(p) / rt**2, bl * m(p) / rt)[0]
    zv = roots_o(family, av * m(p) / rt**2, bv * m(p) / rt)[-1]
    return {"v": v, "x": x, "y": y, "zl": zl, "zv": zv}


# ---------------------------------------------------------------- dispatch


HINTS: dict[tuple[float, ...], list[float]] = {}


def wilson_class(c: dict[str, list[float]], t: float, p: float) -> int | None:
    """Return 1 (vapor) when every Wilson K >= 1, 0 (liquid) when every K <= 1, else None."""
    ks = [
        wilson_ln_k_o(tc, pc, om, m(t), m(p))
        for (tc, pc, om), zi in zip(comps(c), c["x"], strict=True)
        if zi > 0
    ]
    if all(v >= 0 for v in ks):
        return 1
    if all(v <= 0 for v in ks):
        return 0
    return None


@cache
def flash_cached(fam: int, cid: int, t: float, p: float, route: str) -> dict:
    """Return the flash result of a case (route O or S), cached over the output codes."""
    c = CASES[cid]
    single = wilson_class(c, t, p)
    if single is not None:
        z = fractions(c["x"])
        aa, bb = reduced_o(fam, c, t, p)
        zs = roots_o(fam, aa, bb) if route == "O" else roots_s(fam, aa, bb, roots_o(fam, aa, bb))
        gdep = gibbs_dep if route == "O" else gibbs_dep_s
        root = select(zs, 2, lambda zz: gdep(fam, aa, bb, zz))
        return {"v": mpf(single), "phase": single, "x": z, "y": z, "zl": root, "zv": root}
    o = flash_o(fam, c, t, p, HINTS[(fam, cid, t, p)])
    res = o if route == "O" else flash_s(fam, c, t, p, o)
    return {**res, "phase": 2}


@cache
def vector_cached(name: str, a: tuple[float, ...], route: str) -> tuple:
    """Return the vector result of ln_phi or mixture_params (cached over the index)."""
    fam, c = int(a[0]), case(a[1])
    if name == "ln_phi":
        f = ln_phi_o if route == "O" else ln_phi_s
        return tuple(f(fam, c, (a[2], a[3]), m(a[4])))
    f = mix_o if route == "O" else mix_s
    aa, b, da, sxa = f(fam, c, a[2])
    return (aa, b, da, *sxa)


def flash_value(res: dict, code: int, n: int) -> mpf:
    """Return the output of a flash code: 0 V, 1 phase, 2 Z_L, 3 Z_V, 4+i x_i, 4+n+i y_i."""
    if code == 0:
        return res["v"]
    if code == 1:
        return mpf(res["phase"])
    if code == 2:
        return res["zl"]
    if code == 3:
        return res["zv"]
    i = code - 4
    return res["x"][i] if i < n else res["y"][i - n]


def _val_omega(name: str, a: Args, route: str) -> mpf:
    """Return omega_a or omega_b."""
    pair = omegas_o(int(a[0])) if route == "O" else omegas_s(int(a[0]))
    return pair[0] if name == "omega_a" else pair[1]


def _val_m_factor(_name: str, a: Args, route: str) -> mpf:
    """Return the m factor."""
    return (m_o if route == "O" else m_s)(int(a[0]), m(a[1]))


def _val_alpha(_name: str, a: Args, route: str) -> mpf:
    """Return alpha."""
    o = route == "O"
    mm = (m_o if o else m_s)(int(a[0]), m(a[1]))
    r = 1 - mpmath.sqrt(m(a[2]))
    return (1 + mm * r) ** 2 if o else 1 + 2 * mm * r + mm * mm * r * r


def _val_pure(name: str, a: Args, route: str) -> mpf:
    """Return pure_a, pure_da_dt or pure_b."""
    args = [m(v) for v in a[1:4]] + [m(a[4]) if len(a) > 4 else mpf(1)]
    if route == "O":
        res = pure_o(int(a[0]), *args)
    else:
        res = pure_s(int(a[0]), (args[0], args[1], args[2]), args[3])
    return res[{"pure_a": 0, "pure_da_dt": 1, "pure_b": 2}[name]]


def _val_wilson(name: str, a: Args, route: str) -> mpf:
    """Return wilson_k, wilson_ln_k or wilson_pressure."""
    o = route == "O"
    tc, pc, om, t = (m(v) for v in a[:4])
    p = m(a[4]) if name != "wilson_pressure" else pc
    lnk = wilson_ln_k_o(tc, pc, om, t, p)
    if name == "wilson_ln_k":
        return lnk if o else mpmath.log(pc) - mpmath.log(p) + mpf(WILSON) * (1 + om) * (t - tc) / t
    e = mpf(WILSON) * (1 + om) * (1 - tc / t)
    if name == "wilson_pressure":
        return pc * mpmath.exp(e) if o else mpmath.exp(mpmath.log(pc) + e)
    return pc / p * mpmath.exp(e) if o else mpmath.exp(lnk)


def _val_z(name: str, a: Args, route: str) -> mpf:
    """Return z_roots or z_phase."""
    o = route == "O"
    fam, aa, bb = int(a[0]), m(a[1]), m(a[2])
    zs = roots_o(fam, aa, bb)
    if not o:
        zs = roots_s(fam, aa, bb, zs)
    if name == "z_phase":
        gdep = gibbs_dep if o else gibbs_dep_s
        return select(zs, int(a[3]), lambda zz: gdep(fam, aa, bb, zz))
    code = int(a[3])
    return mpf(len(zs)) if code == 0 else zs[code - 1]


def _val_ln_phi_shift(_name: str, a: Args, route: str) -> mpf:
    """Return ln_phi_shift."""
    if route == "O":
        return -m(a[0]) * m(a[2]) / (gas() * m(a[1]))
    return -(m(a[0]) / gas()) * (m(a[2]) / m(a[1]))


def _val_translated_volume(_name: str, a: Args, route: str) -> mpf:
    """Return translated_volume."""
    c = case(a[0])
    if route == "O":
        xs = fractions(c["x"])
        return m(a[1]) - mpmath.fsum(xs[i] * m(c["c"][i]) for i in range(len(xs)))
    s = mpmath.fsum(m(v) for v in c["x"])
    return m(a[1]) - mpmath.fsum(m(c["x"][i]) * m(c["c"][i]) for i in range(len(c["x"]))) / s


def _val_rr(name: str, a: Args, route: str) -> mpf:
    """Return rachford_rice or phase_compositions."""
    o = route == "O"
    c = case(a[0])
    z, k = fractions(c["x"]), [m(v) for v in c["k"]]
    if name == "rachford_rice":
        root = rr_o(z, k)
        return root if o else rr_s(z, k, root)
    v, code, n = m(a[1]), int(a[2]), len(z)
    if o:
        x, y = compositions(z, k, v)
        return x[code] if code < n else y[code - n]
    i = code % n
    y = k[i] * z[i] / (1 + v * (k[i] - 1))
    return y if code >= n else (z[i] - v * y) / (1 - v) if v != 1 else y / k[i]


def _val_vector(name: str, a: Args, route: str) -> mpf:
    """Return ln_phi or mixture_params (an entry of the cached vector)."""
    idx = int(a[5]) if name == "ln_phi" else int(a[3])
    return vector_cached(name, tuple(a[:5]) if name == "ln_phi" else tuple(a[:3]), route)[idx]


def _val_residual(name: str, a: Args, route: str) -> mpf:
    """Return residual_enthalpy, residual_entropy or residual_gibbs."""
    c = case(a[1])
    res = (residual_o if route == "O" else residual_s)(int(a[0]), c, a[2], a[3], m(a[4]))
    return res[["residual_enthalpy", "residual_entropy", "residual_gibbs"].index(name)]


def _val_pressure(_name: str, a: Args, route: str) -> mpf:
    """Return pressure."""
    c = case(a[1])
    return (pressure_o if route == "O" else pressure_s)(int(a[0]), c, a[2], a[3])


def _val_pt_flash(_name: str, a: Args, route: str) -> mpf:
    """Return an output of pt_flash."""
    c = case(a[1])
    res = flash_cached(int(a[0]), int(a[1]), a[2], a[3], route)
    return flash_value(res, int(a[4]), len(c["tc"]))


_VALUES: dict[str, Callable[[str, Args, str], mpf]] = {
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
    "z_roots": _val_z,
    "z_phase": _val_z,
    "ln_phi_shift": _val_ln_phi_shift,
    "translated_volume": _val_translated_volume,
    "rachford_rice": _val_rr,
    "phase_compositions": _val_rr,
    "ln_phi": _val_vector,
    "mixture_params": _val_vector,
    "residual_enthalpy": _val_residual,
    "residual_entropy": _val_residual,
    "residual_gibbs": _val_residual,
    "pressure": _val_pressure,
    "pt_flash": _val_pt_flash,
}


def value(name: str, a: Args, route: str) -> mpf:
    """Return the value of a function at the arguments by one route."""
    handler = _VALUES.get(name)
    if handler is None:
        msg = f"no oracle for {name}"
        raise KeyError(msg)
    return handler(name, a, route)


def route_o(name: str, a: Args) -> mpf:
    """Return route O at 60 digits."""
    with mp.workdps(DPS_O):
        return +value(name, a, "O")


def route_s(name: str, a: Args) -> mpf:
    """Return route S at 80 digits."""
    with mp.workdps(DPS_S):
        return +value(name, a, "S")
