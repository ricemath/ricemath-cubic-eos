"""Reference values and gradients for the uncertain forms of the alpha, volume and Wilson parts.

mpmath at 50 digits. The formulas are written here from the definitions of the specification
(`spec/`); the partial derivatives come from `mpmath.diff` on those formulas, and the slope of
a root of Z from the implicit derivative `-dF/dx / dF/dZ` with `F` differentiated by
`mpmath.diff`. Nothing is shared with the derivatives of the crate. The component data, form
coefficients and states are test inputs, not fitted data.

Run: `python3 -I tools/oracle/uncertain_reference.py` writes `tests/data/uncertain_reference.tsv`.
Columns: function, family, form (`rk`, `twu:l,m,n`, `mc:c1,c2,c3` or `-`), phase (`-`, `0`, `1`),
inputs (comma separated), output name, value, gradient (comma separated).
"""

from __future__ import annotations

import importlib
import sys
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator, Sequence

sys.path.insert(0, str(Path(__file__).resolve().parent))
mpmath = importlib.import_module("mpmath")
formulas = importlib.import_module("formulas")
mp = mpmath.mp
mpf = mpmath.mpf

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "uncertain_reference.tsv"

R = mpmath.fdiv(831446261815324, 10**14, prec=170)
COMPS = [(190.564, 4.5992e6, 0.01142), (369.89, 4.2512e6, 0.1521)]
FORMS = ["rk", "twu:0.5,0.9,1.5", "mc:0.7,0.2,0.1"]

Num = Any
Row = tuple[str, int, str, str, list[float], str, Num, list[Num]]


def consts(fam: int) -> tuple[Num, Num, Num, Num]:
    """Return omega_a, omega_b, d1, d2 of a family."""
    oa, ob = formulas.omegas_o(fam)
    d1, d2 = formulas.deltas(fam)
    return mpf(oa), mpf(ob), mpf(d1), mpf(d2)


def alpha_f(form: str, tc: Num, t: Num) -> Num:
    """Return alpha(T / Tc) of a form."""
    u = t / tc
    kind, _, par = form.partition(":")
    p = [mpf(s) for s in par.split(",")] if par else []
    if kind == "rk":
        return u ** mpf(-0.5)
    if kind == "twu":
        el, m, n = p
        return u ** (n * (m - 1)) * mpmath.exp(el * (1 - u ** (n * m)))
    c1, c2, c3 = p
    w = 1 - mpmath.sqrt(u)
    f = 1 + c1 * w + ((c2 * w**2 + c3 * w**3) if u < 1 else 0)
    return f * f


def grads(f: Callable[..., Num], x: Sequence[Num]) -> list[Num]:
    """Return the partial derivatives of f at x."""
    out = []
    for i in range(len(x)):
        o = [0] * len(x)
        o[i] = 1
        out.append(mp.diff(f, tuple(x), tuple(o)))
    return out


def cubic_roots(fam: int, a: Num, b: Num) -> list[Num]:
    """Return the real roots of the cubic in Z that are above B, sorted."""
    _, _, d1, d2 = consts(fam)

    def cubic(z: Num) -> Num:
        return (
            (z - b) * (z + d1 * b) * (z + d2 * b)
            - (z + d1 * b) * (z + d2 * b)
            + a * (z - b)
        )

    roots = mpmath.polyroots(mp.taylor(cubic, 0, 3)[::-1], maxsteps=500, extraprec=200)
    return sorted(r.real for r in roots if abs(r.imag) < mpf(10) ** -30 and r.real > b)


def ab(fam: int, form: str, x: Sequence[Num]) -> tuple[Num, Num]:
    """Return A and B of the state (x = tc, pc, omega, t, p)."""
    tc, pc, _w, t, p = x
    oa, ob, _, _ = consts(fam)
    rtc = R * tc
    a = oa * rtc * rtc / pc * alpha_f(form, tc, t)
    b = ob * R * tc / pc
    return a * p / (R * t) ** 2, b * p / (R * t)


def resid(fam: int, form: str, z: Num, x: Sequence[Num]) -> Num:
    """Return F(Z; inputs) = Z - Z / (Z - B) + A Z / ((Z + d1 B)(Z + d2 B))."""
    _, _, d1, d2 = consts(fam)
    a, b = ab(fam, form, x)
    return z - z / (z - b) + a * z / ((z + d1 * b) * (z + d2 * b))


def ln_phi_f(fam: int, form: str, z: Num, x: Sequence[Num]) -> Num:
    """Return ln phi of the pure component."""
    _, _, d1, d2 = consts(fam)
    a, b = ab(fam, form, x)
    q = b / (z - b) - a * z / ((z + d1 * b) * (z + d2 * b))
    big_l = b / z if d1 == d2 else mpmath.log((z + d1 * b) / (z + d2 * b)) / (d1 - d2)
    return q - mpmath.log(z - b) - a / b * big_l


def lnphi_x(fam: int, form: str, z: Num, *x: Num) -> Num:
    """Return ln phi as a function of the inputs."""
    return ln_phi_f(fam, form, z, x)


def alpha_deriv(form: str, k: int, a: Num, d: Num) -> Num:
    """Return the k-th derivative with respect to T of alpha."""
    return mp.diff(partial(alpha_f, form, a), d, k)


def root_grad(fam: int, form: str, z: Num, x: Sequence[Num]) -> list[Num]:
    """Return the gradient of the root Z by the implicit derivative."""
    fz = mp.diff(lambda y: resid(fam, form, y, x), z)
    fx = grads(lambda *v: resid(fam, form, z, v), x)
    return [-g / fz for g in fx]


def a_deriv(par: tuple[Num, str, int], a: Num, b: Num, _c: Num, d: Num) -> Num:
    """Return the k-th derivative with respect to T of a(T)."""
    oa, form, k = par
    ac = oa * (R * a) ** 2 / b
    return ac * mp.diff(partial(alpha_f, form, a), d, k)


def pressure_f(par: tuple[int, str], *x: Num) -> Num:
    """Return the pressure at the volume e."""
    fam, form = par
    a, b, _c, d, e = x
    oa, ob, e1, e2 = consts(fam)
    ac = oa * (R * a) ** 2 / b * alpha_f(form, a, d)
    bb = ob * R * a / b
    return R * d / (e - bb) - ac / ((e + e1 * bb) * (e + e2 * bb))


def wilson(kind: str, *x: Num) -> Num:
    """Return K, ln K or the Wilson pressure (kind k, lnk, p); x=Tc, Pc, omega, T[, P]."""
    a, b, c, d = x[:4]
    f = x[4] if len(x) > 4 else 1
    ex = mpf("5.373") * (1 + c) * (1 - a / d)
    return {
        "k": b / f * mpmath.exp(ex),
        "lnk": mpmath.log(b / f) + ex,
        "p": b * mpmath.exp(ex),
    }[kind]


def shift(a: Num, b: Num, d: Num) -> Num:
    """Return the volume-translation term."""
    return -(a * d) / (R * b)


def rows_b() -> Iterator[Row]:
    """Yield the pure_b rows."""
    for fam in range(4):
        ob = consts(fam)[1]
        for tc, pc, w in COMPS:
            x = list(map(mpf, [tc, pc, w]))
            g = [ob * R / x[1], -ob * R * x[0] / x[1] ** 2, 0]
            yield ("pure_b", fam, "-", "-", [tc, pc, w], "b", ob * R * x[0] / x[1], g)


def rows_alpha() -> Iterator[Row]:
    """Yield the alpha_derivs and pure_a_derivs rows."""
    for form in FORMS:
        for tc, pc, w in COMPS:
            for t in (0.7 * tc, 1.3 * tc):
                for k, nm in enumerate(["value", "d1", "d2"]):
                    g2 = partial(alpha_deriv, form, k)
                    xs = list(map(mpf, [tc, t]))
                    yield (
                        "alpha_derivs",
                        1,
                        form,
                        "-",
                        [tc, t],
                        nm,
                        g2(*xs),
                        grads(g2, xs),
                    )
                    for fam in (1, 2):
                        g = partial(a_deriv, (consts(fam)[0], form, k))
                        x = list(map(mpf, [tc, pc, w, t]))
                        yield (
                            "pure_a_derivs",
                            fam,
                            form,
                            "-",
                            [tc, pc, w, t],
                            nm,
                            g(*x),
                            grads(g, x),
                        )


def rows_pressure() -> Iterator[Row]:
    """Yield the pressure_alpha rows."""
    tc, pc, w = COMPS[1]
    for form in FORMS:
        for fam in range(4):
            for t, v in ((0.9 * tc, 1e-3), (0.9 * tc, 2.0e-4)):
                ins = [tc, pc, w, t, v]
                g = partial(pressure_f, (fam, form))
                yield (
                    "pressure_alpha",
                    fam,
                    form,
                    "-",
                    ins,
                    "p",
                    g(*map(mpf, ins)),
                    grads(g, list(map(mpf, ins))),
                )


def rows_z() -> Iterator[Row]:
    """Yield the z_alpha and ln_phi_alpha rows."""
    tc, pc, w = COMPS[1]
    states = ((1.1 * 300, 1.0e6, 1), (0.8 * tc, 3.0e6, 0), (1.05 * tc, 1.0e6, 1))
    for form in FORMS:
        for fam in range(4):
            for t, p, ph in states:
                ins = [tc, pc, w, t, p]
                x = list(map(mpf, ins))
                roots = cubic_roots(fam, *ab(fam, form, x))
                z = roots[-1] if ph == 1 else roots[0]
                gz = root_grad(fam, form, z, x)
                yield ("z_alpha", fam, form, str(ph), ins, "z", z, gz)
                dz = mp.diff(partial(ln_phi_f, fam, form, x=x), z)
                dx = grads(partial(lnphi_x, fam, form, z), x)
                g = [u + dz * v for u, v in zip(dx, gz, strict=True)]
                lp = ln_phi_f(fam, form, z, x)
                yield ("ln_phi_alpha", fam, form, str(ph), ins, "ln_phi", lp, g)
                yield ("ln_phi_alpha", fam, form, str(ph), ins, "z", z, gz)


def rows_wilson() -> Iterator[Row]:
    """Yield the ln_phi_shift and Wilson rows."""
    for c in (1e-5, -2e-5):
        for t, p in ((300.0, 1e5), (450.0, 5e6)):
            x = list(map(mpf, [c, t, p]))
            yield (
                "ln_phi_shift",
                0,
                "-",
                "-",
                [c, t, p],
                "ln_phi_shift",
                shift(*x),
                grads(shift, x),
            )
    for tc, pc, w in COMPS:
        for t, p in ((0.8 * tc, 1e5), (1.2 * tc, 3e6)):
            ins = [tc, pc, w, t, p]
            kinds = (("wilson_k", "k", "k", 5), ("wilson_ln_k", "lnk", "ln_k", 5))
            for fn, kind, nm, n in (*kinds, ("wilson_pressure", "p", "p", 4)):
                f = partial(wilson, kind)
                yield (
                    fn,
                    0,
                    "-",
                    "-",
                    ins[:n],
                    nm,
                    f(*map(mpf, ins[:n])),
                    grads(f, list(map(mpf, ins[:n]))),
                )


SAT_COMPS = [*COMPS, (540.0, 2.7e6, 0.6)]
PHASES = {0: "liquid", 1: "vapor", 2: "stable"}


def m_of(fam: int, w: Num) -> Num:
    """Return the m factor of the alpha function of the family (spec/)."""
    if fam == 0:
        return mpf(0)
    if fam == 1:
        return mpf("0.48") + mpf("1.574") * w - mpf("0.176") * w**2
    if fam == 3 and w > mpf("0.491"):
        return (
            mpf("0.379642")
            + mpf("1.48503") * w
            - mpf("0.164423") * w**2
            + mpf("0.016666") * w**3
        )
    return mpf("0.37464") + mpf("1.54226") * w - mpf("0.26992") * w**2


def cubic_ab(fam: int, z: Num, a: Num, b: Num) -> Num:
    """Return the cubic of Z in A and B."""
    _, _, d1, d2 = consts(fam)
    return (z - b) * (z + d1 * b) * (z + d2 * b) - (z + d1 * b) * (z + d2 * b) + a * (z - b)


def lnphi_ab(fam: int, z: Num, a: Num, b: Num) -> Num:
    """Return ln phi of the pure component at the root z."""
    _, _, d1, d2 = consts(fam)
    big_l = b / z if d1 == d2 else mpmath.log((z + d1 * b) / (z + d2 * b)) / (d1 - d2)
    return z - 1 - mpmath.log(z - b) - a / b * big_l


def sat_ab(fam: int, x: Sequence[Num]) -> tuple[Num, Num]:
    """Return A and B at x = (tc, pc, omega, t, ln p)."""
    tc, pc, w, t, lnp = x
    oa, ob, _, _ = consts(fam)
    s = 1 + m_of(fam, w) * (1 - mpmath.sqrt(t / tc))
    a = oa * (R * tc) ** 2 / pc * s * s
    b = ob * R * tc / pc
    p = mpmath.exp(lnp)
    return a * p / (R * t) ** 2, b * p / (R * t)


def sat_roots(fam: int, x: Sequence[Num]) -> list[Num]:
    """Return the roots of the cubic at x."""
    return cubic_roots(fam, *sat_ab(fam, x))


def sat_g(fam: int, *x: Num) -> Num:
    """Return ln phi of the liquid root minus that of the vapor root."""
    a, b = sat_ab(fam, x)
    roots = cubic_roots(fam, a, b)
    return lnphi_ab(fam, roots[0], a, b) - lnphi_ab(fam, roots[-1], a, b)


def solve_sat(fam: int, x: list[Num], var: int, lo: Num, hi: Num) -> Num:
    """Return the value of x[var] in [lo, hi] where G = 0 and there are two roots."""

    def g(v: Num) -> Num:
        y = list(x)
        y[var] = v
        return sat_g(fam, *y) if len(sat_roots(fam, y)) > 1 else mpf(0)

    pts = [lo + (hi - lo) * i / 400 for i in range(401)]
    vals = [g(v) for v in pts]
    for i in range(400):
        if vals[i] != 0 and vals[i + 1] != 0 and vals[i] * vals[i + 1] < 0:
            return mpmath.findroot(g, (pts[i], pts[i + 1]), solver="illinois", tol=mpf(10) ** -45)
    msg = "no saturation root"
    raise ValueError(msg)


def rows_roots() -> Iterator[Row]:
    """Yield the z_roots and z_phase rows."""
    states = ((0.0, 0.125), (0.3, 0.03), (1.2, 0.05), (0.9, 0.04), (3.0, 0.5))
    for fam in range(4):
        for a, b in states:
            roots = cubic_roots(fam, mpf(a), mpf(b))
            for i, z in enumerate(roots):
                gz = root_slope(fam, z, a, b)
                yield ("z_roots", fam, "-", str(i), [a, b], "z", z, gz)
            if len(roots) > 1:
                for code, z in ((0, roots[0]), (1, roots[-1])):
                    yield ("z_phase", fam, "-", str(code), [a, b], "z", z, root_slope(fam, z, a, b))
                gib = [lnphi_ab(fam, r, mpf(a), mpf(b)) for r in roots]
                z = roots[gib.index(min(gib))]
                yield ("z_phase", fam, "-", "2", [a, b], "z", z, root_slope(fam, z, a, b))
            else:
                z = roots[0]
                for code in (0, 1, 2):
                    yield ("z_phase", fam, "-", str(code), [a, b], "z", z, root_slope(fam, z, a, b))


def root_slope(fam: int, z: Num, a: float, b: float) -> list[Num]:
    """Return [dZ/dA, dZ/dB] by the implicit derivative."""
    fz = mp.diff(lambda y: cubic_ab(fam, y, mpf(a), mpf(b)), z)
    fx = grads(lambda u, v: cubic_ab(fam, z, u, v), [mpf(a), mpf(b)])
    return [-g / fz for g in fx]


def rows_saturation() -> Iterator[Row]:
    """Yield the saturation_pressure, saturation_z and saturation_temperature rows."""
    for fam in (1, 2, 3):
        for tc, pc, w in SAT_COMPS:
            t = 0.7 * tc
            x = [mpf(tc), mpf(pc), mpf(w), mpf(t), mpf(0)]
            lnp = solve_sat(fam, x, 4, mpmath.log(pc) - 9, mpmath.log(pc) - mpf("0.05"))
            x[4] = lnp
            ins = [tc, pc, w, t]
            gl = grads(partial(sat_g, fam), x)
            dl = [-v / gl[4] for v in gl[:4]]
            p = mpmath.exp(lnp)
            yield ("saturation_pressure", fam, "-", "-", ins, "p", p, [p * v for v in dl])
            a, b = sat_ab(fam, x)
            roots = cubic_roots(fam, a, b)
            for nm, z in (("z_l", roots[0]), ("z_v", roots[-1])):
                gx = grads(partial(cubic_fx, fam, z), x)
                fz = mp.diff(partial(cubic_z, fam, a, b), z)
                tot = [-gx[k] / fz + (-gx[4] / fz) * dl[k] for k in range(4)]
                yield ("saturation_z", fam, "-", "-", ins, nm, z, tot)
            pf = float(p)
            x2 = [mpf(tc), mpf(pc), mpf(w), mpf(t), mpmath.log(mpf(pf))]
            tsat = solve_sat(fam, x2, 3, mpf("0.4") * tc, mpf("0.999") * tc)
            x2[3] = tsat
            gt = grads(partial(sat_g, fam), x2)
            dt = [-gt[k] / gt[3] for k in range(3)] + [-gt[4] / gt[3] / mpf(pf)]
            yield ("saturation_temperature", fam, "-", "-", [tc, pc, w, pf], "t", tsat, dt)


def cubic_z(fam: int, a: Num, b: Num, z: Num) -> Num:
    """Return the cubic as a function of Z."""
    return cubic_ab(fam, z, a, b)


def cubic_fx(fam: int, z: Num, *y: Num) -> Num:
    """Return the cubic at fixed z as a function of x = (tc, pc, omega, t, ln p)."""
    a, b = sat_ab(fam, y)
    return cubic_ab(fam, z, a, b)


def rows() -> Iterator[Row]:
    """Yield (function, family, form, phase, inputs, output, value, gradient)."""
    for part in (
        rows_b,
        rows_alpha,
        rows_pressure,
        rows_z,
        rows_wilson,
        rows_roots,
        rows_saturation,
    ):
        yield from part()


def main() -> None:
    """Write the reference table."""
    lines = ["function\tfamily\tform\tphase\tinputs\toutput\tvalue\tgradient"]
    lines.append(
        "# generator: tools/oracle/uncertain_reference.py; mpmath 50 digits; "
        "mpmath.diff and implicit root slopes"
    )
    for fn, fam, form, ph, ins, nm, val, g in rows():
        gs = ",".join(mp.nstr(mpf(v), 30) for v in g)
        inputs = ",".join(repr(v) for v in ins)
        lines.append(
            "\t".join([fn, str(fam), form, ph, inputs, nm, mp.nstr(val, 30), gs])
        )
    OUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    with mpmath.workdps(50):
        main()
