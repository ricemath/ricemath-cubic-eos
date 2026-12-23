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
import importlib.util
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator, Sequence

mpmath = importlib.import_module("mpmath")
mp = mpmath.mp
mpf = mpmath.mpf

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "uncertain_reference.tsv"
mp.dps = 50

spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools" / "oracle" / "formulas.py")
formulas = importlib.util.module_from_spec(spec)
spec.loader.exec_module(formulas)
mp.dps = 50

R = mpf("8.31446261815324")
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
        return (z - b) * (z + d1 * b) * (z + d2 * b) - (z + d1 * b) * (z + d2 * b) + a * (z - b)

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


def resid_z(fam: int, form: str, x: Sequence[Num], z: Num) -> Num:
    """Return F as a function of Z."""
    return resid(fam, form, z, x)


def resid_x(fam: int, form: str, z: Num, *x: Num) -> Num:
    """Return F as a function of the inputs."""
    return resid(fam, form, z, x)


def lnphi_z(fam: int, form: str, x: Sequence[Num], z: Num) -> Num:
    """Return ln phi as a function of Z."""
    return ln_phi_f(fam, form, z, x)


def lnphi_x(fam: int, form: str, z: Num, *x: Num) -> Num:
    """Return ln phi as a function of the inputs."""
    return ln_phi_f(fam, form, z, x)


def root_grad(fam: int, form: str, z: Num, x: Sequence[Num]) -> list[Num]:
    """Return the gradient of the root Z by the implicit derivative."""
    fz = mp.diff(partial(resid_z, fam, form, x), z)
    fx = grads(partial(resid_x, fam, form, z), x)
    return [-g / fz for g in fx]


def b_f(ob: Num, a: Num, b: Num) -> Num:
    """Return the co-volume."""
    return ob * R * a / b


def a_deriv(par: tuple[Num, str, int], a: Num, b: Num, _c: Num, d: Num) -> Num:
    """Return the k-th derivative with respect to T of a(T)."""
    oa, form, k = par
    ac = oa * (R * a) ** 2 / b
    return ac * mp.diff(partial(alpha_f, form, a), d, k)


def alpha_deriv(form: str, k: int, a: Num, d: Num) -> Num:
    """Return the k-th derivative with respect to T of alpha."""
    return mp.diff(partial(alpha_f, form, a), d, k)


def pressure_f(par: tuple[int, str], *x: Num) -> Num:
    """Return the pressure at the volume e."""
    fam, form = par
    a, b, _c, d, e = x
    oa, ob, e1, e2 = consts(fam)
    ac = oa * (R * a) ** 2 / b * alpha_f(form, a, d)
    bb = ob * R * a / b
    return R * d / (e - bb) - ac / ((e + e1 * bb) * (e + e2 * bb))


def shift_f(a: Num, b: Num, d: Num) -> Num:
    """Return the volume-translation term."""
    return -(a * d) / (R * b)


def wexp(a: Num, c: Num, d: Num) -> Num:
    """Return the Wilson exponent."""
    return mpf("5.373") * (1 + c) * (1 - a / d)


def wk(a: Num, b: Num, c: Num, d: Num, f: Num) -> Num:
    """Return the Wilson K."""
    return b / f * mpmath.exp(wexp(a, c, d))


def wlk(a: Num, b: Num, c: Num, d: Num, f: Num) -> Num:
    """Return the logarithm of the Wilson K."""
    return mpmath.log(b / f) + wexp(a, c, d)


def wp(a: Num, b: Num, c: Num, d: Num) -> Num:
    """Return the Wilson pressure."""
    return b * mpmath.exp(wexp(a, c, d))


def mp_list(v: Sequence[float]) -> list[Num]:
    """Return the inputs as mpf numbers."""
    return [mpf(i) for i in v]


def rows_b() -> Iterator[Row]:
    """Yield the rows of pure_b."""
    for fam in range(4):
        ob = consts(fam)[1]
        for tc, pc, w in COMPS:
            x = mp_list([tc, pc, w])
            g = [ob * R / x[1], -ob * R * x[0] / x[1] ** 2, 0]
            yield ("pure_b", fam, "-", "-", [tc, pc, w], "b", b_f(ob, x[0], x[1]), g)


def rows_alpha() -> Iterator[Row]:
    """Yield the rows of alpha_derivs and pure_a_derivs."""
    names = ["value", "d1", "d2"]
    for form in FORMS:
        for tc, pc, w in COMPS:
            for t in (0.7 * tc, 1.3 * tc):
                for k, nm in enumerate(names):
                    g2 = partial(alpha_deriv, form, k)
                    x2 = mp_list([tc, t])
                    yield ("alpha_derivs", 1, form, "-", [tc, t], nm, g2(*x2), grads(g2, x2))
                    for fam in (1, 2):
                        g = partial(a_deriv, (consts(fam)[0], form, k))
                        x = mp_list([tc, pc, w, t])
                        ins = [tc, pc, w, t]
                        yield ("pure_a_derivs", fam, form, "-", ins, nm, g(*x), grads(g, x))


def rows_pressure() -> Iterator[Row]:
    """Yield the rows of pressure_alpha."""
    tc, pc, w = COMPS[1]
    for form in FORMS:
        for fam in range(4):
            for t, v in ((0.9 * tc, 1e-3), (0.9 * tc, 2.0e-4)):
                ins = [tc, pc, w, t, v]
                x = mp_list(ins)
                g = partial(pressure_f, (fam, form))
                yield ("pressure_alpha", fam, form, "-", ins, "p", g(*x), grads(g, x))


def rows_root() -> Iterator[Row]:
    """Yield the rows of z_alpha and ln_phi_alpha."""
    tc, pc, w = COMPS[1]
    states = ((1.1 * 300, 1.0e6, 1), (0.8 * tc, 3.0e6, 0), (1.05 * tc, 1.0e6, 1))
    for form in FORMS:
        for fam in range(4):
            for t, p, ph in states:
                ins = [tc, pc, w, t, p]
                x = mp_list(ins)
                a, b = ab(fam, form, x)
                roots = cubic_roots(fam, a, b)
                z = roots[-1] if ph == 1 else roots[0]
                gz = root_grad(fam, form, z, x)
                ph_s = str(ph)
                yield ("z_alpha", fam, form, ph_s, ins, "z", z, gz)
                lp = ln_phi_f(fam, form, z, x)
                dz = mp.diff(partial(lnphi_z, fam, form, x), z)
                dx = grads(partial(lnphi_x, fam, form, z), x)
                g = [u + dz * v for u, v in zip(dx, gz, strict=True)]
                yield ("ln_phi_alpha", fam, form, ph_s, ins, "ln_phi", lp, g)
                yield ("ln_phi_alpha", fam, form, ph_s, ins, "z", z, gz)


def rows_simple() -> Iterator[Row]:
    """Yield the rows of ln_phi_shift and the Wilson functions."""
    for c in (1e-5, -2e-5):
        for t, p in ((300.0, 1e5), (450.0, 5e6)):
            x = mp_list([c, t, p])
            ins = [c, t, p]
            yield ("ln_phi_shift", 0, "-", "-", ins, "ln_phi_shift", shift_f(*x), grads(shift_f, x))
    for tc, pc, w in COMPS:
        for t, p in ((0.8 * tc, 1e5), (1.2 * tc, 3e6)):
            x4 = mp_list([tc, pc, w, t])
            x5 = mp_list([tc, pc, w, t, p])
            ins = [tc, pc, w, t, p]
            yield ("wilson_k", 0, "-", "-", ins, "k", wk(*x5), grads(wk, x5))
            yield ("wilson_ln_k", 0, "-", "-", ins, "ln_k", wlk(*x5), grads(wlk, x5))
            yield ("wilson_pressure", 0, "-", "-", ins[:4], "p", wp(*x4), grads(wp, x4))


def rows() -> Iterator[Row]:
    """Yield (function, family, form, phase, inputs, output, value, gradient)."""
    yield from rows_b()
    yield from rows_alpha()
    yield from rows_pressure()
    yield from rows_root()
    yield from rows_simple()


def main() -> None:
    """Write the reference table."""
    lines = ["function\tfamily\tform\tphase\tinputs\toutput\tvalue\tgradient"]
    lines.append(
        "# generator: tools/oracle/uncertain_reference.py; mpmath 50 digits; "
        "mpmath.diff and implicit root slopes"
    )
    for fn, fam, form, ph, ins, nm, val, g in rows():
        gs = ",".join(mp.nstr(mpf(v), 30) for v in g)
        inputs = ",".join(repr(float(v)) for v in ins)
        lines.append("\t".join([fn, str(fam), form, ph, inputs, nm, mp.nstr(val, 30), gs]))
    OUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
