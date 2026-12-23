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
from pathlib import Path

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


def consts(fam: int):
    """Return omega_a, omega_b, d1, d2 of a family."""
    oa, ob = formulas.omegas_o(fam)
    d1, d2 = formulas.deltas(fam)
    return mpf(oa), mpf(ob), mpf(d1), mpf(d2)


def alpha_f(form: str, tc, t):
    """alpha(T / Tc) of a form."""
    u = t / tc
    kind, _, par = form.partition(":")
    p = [mpf(s) for s in par.split(",")] if par else []
    if kind == "rk":
        return u ** mpf(-0.5)
    if kind == "twu":
        l, m, n = p
        return u ** (n * (m - 1)) * mpmath.exp(l * (1 - u ** (n * m)))
    c1, c2, c3 = p
    w = 1 - mpmath.sqrt(u)
    f = 1 + c1 * w + ((c2 * w**2 + c3 * w**3) if u < 1 else 0)
    return f * f


def grads(f, x, order_extra=None):
    """Partial derivatives of f at x (and optional extra order on input 'order_extra')."""
    out = []
    for i in range(len(x)):
        o = [0] * len(x)
        o[i] = 1
        out.append(mp.diff(f, tuple(x), tuple(o)))
    return out


def cubic_roots(fam, a, b):
    """Real roots of the cubic in Z, sorted; only roots above B."""
    _, _, d1, d2 = consts(fam)
    # (Z - B)(Z + d1 B)(Z + d2 B) - (Z + d1 B)(Z + d2 B) + A (Z - B) = 0
    p = mpmath.polyroots(
        mp.taylor(
            lambda z: (z - b) * (z + d1 * b) * (z + d2 * b) - (z + d1 * b) * (z + d2 * b) + a * (z - b),
            0,
            3,
        )[::-1],
        maxsteps=500,
        extraprec=200,
    )
    return sorted(r.real for r in p if abs(r.imag) < mpf(10) ** -30 and r.real > b)


def ab(fam, form, x):
    """A and B of the state (x = tc, pc, omega, t, p)."""
    tc, pc, _w, t, p = x
    oa, ob, _, _ = consts(fam)
    rtc = R * tc
    a = oa * rtc * rtc / pc * alpha_f(form, tc, t)
    b = ob * R * tc / pc
    return a * p / (R * t) ** 2, b * p / (R * t)


def resid(fam, form, z, x):
    """F(Z; inputs) = Z - Z / (Z - B) + A Z / ((Z + d1 B)(Z + d2 B))."""
    _, _, d1, d2 = consts(fam)
    a, b = ab(fam, form, x)
    return z - z / (z - b) + a * z / ((z + d1 * b) * (z + d2 * b))


def ln_phi_f(fam, form, z, x):
    """ln phi of the pure component."""
    _, _, d1, d2 = consts(fam)
    a, b = ab(fam, form, x)
    q = b / (z - b) - a * z / ((z + d1 * b) * (z + d2 * b))
    big_l = b / z if d1 == d2 else mpmath.log((z + d1 * b) / (z + d2 * b)) / (d1 - d2)
    return q - mpmath.log(z - b) - a / b * big_l


def root_grad(fam, form, z, x):
    """Gradient of the root Z by the implicit derivative."""
    fz = mp.diff(lambda zz: resid(fam, form, zz, x), z)
    fx = grads(lambda *a: resid(fam, form, z, a), x)
    return [-g / fz for g in fx]


def rows():
    """Yield (function, family, form, phase, inputs, output, value, gradient)."""
    for fam in range(4):
        for tc, pc, w in COMPS:
            x = [mpf(tc), mpf(pc), mpf(w)]
            _, ob, _, _ = consts(fam)
            f = lambda a, b, c, ob=ob: ob * R * a / b
            yield ("pure_b", fam, "-", "-", [tc, pc, w], "b", f(*x), [ob * R / x[1], -ob * R * x[0] / x[1] ** 2, 0])
    for form in FORMS:
        for fam in (1, 2):
            for tc, pc, w in COMPS:
                for t in (0.7 * tc, 1.3 * tc):
                    ins = [tc, pc, w, t]
                    oa = consts(fam)[0]
                    for k, nm in enumerate(["value", "d1", "d2"]):
                        def g(a, b, c, d, k=k):
                            ac = oa * (R * a) ** 2 / b
                            return ac * mp.diff(lambda tt: alpha_f(form, a, tt), d, k)
                        # the plain definition: derivatives with respect to T of ac alpha
                        x = [mpf(v) for v in ins]
                        yield ("pure_a_derivs", fam, form, "-", ins, nm, g(*x), grads(g, x))
                if fam == 1:
                    for t in (0.7 * tc, 1.3 * tc):
                        x = [mpf(tc), mpf(t)]
                        for k, nm in enumerate(["value", "d1", "d2"]):
                            def g2(a, d, k=k):
                                return mp.diff(lambda tt: alpha_f(form, a, tt), d, k)
                            yield ("alpha_derivs", 1, form, "-", [tc, t], nm, g2(*x), grads(g2, x))
    for form in FORMS:
        for fam in (0, 1, 2, 3):
            tc, pc, w = COMPS[1]
            _, ob, d1, d2 = consts(fam)
            for t, v in ((0.9 * tc, 1e-3), (0.9 * tc, 2.0e-4)):
                ins = [tc, pc, w, t, v]
                oa = consts(fam)[0]

                def pr(a, b, c, d, e, fam=fam, form=form):
                    _, ob_, e1, e2 = consts(fam)
                    ac = consts(fam)[0] * (R * a) ** 2 / b * alpha_f(form, a, d)
                    bb = ob_ * R * a / b
                    return R * d / (e - bb) - ac / ((e + e1 * bb) * (e + e2 * bb))

                x = [mpf(i) for i in ins]
                yield ("pressure_alpha", fam, form, "-", ins, "p", pr(*x), grads(pr, x))
    for form in FORMS:
        for fam in (0, 1, 2, 3):
            tc, pc, w = COMPS[1]
            for t, p, ph in ((1.1 * 300, 1.0e6, 1), (0.8 * tc, 3.0e6, 0), (1.05 * tc, 1.0e6, 1)):
                ins = [tc, pc, w, t, p]
                x = [mpf(i) for i in ins]
                a, b = ab(fam, form, x)
                roots = cubic_roots(fam, a, b)
                z = roots[-1] if ph == 1 else roots[0]
                gz = root_grad(fam, form, z, x)
                yield ("z_alpha", fam, form, str(ph), ins, "z", z, gz)
                lp = ln_phi_f(fam, form, z, x)
                dz = mp.diff(lambda zz: ln_phi_f(fam, form, zz, x), z)
                dx = grads(lambda *aa: ln_phi_f(fam, form, z, aa), x)
                yield ("ln_phi_alpha", fam, form, str(ph), ins, "ln_phi", lp, [u + dz * v for u, v in zip(dx, gz)])
                yield ("ln_phi_alpha", fam, form, str(ph), ins, "z", z, gz)
    for c in (1e-5, -2e-5):
        for t, p in ((300.0, 1e5), (450.0, 5e6)):
            x = [mpf(c), mpf(t), mpf(p)]
            g = lambda a, b, d: -(a * d) / (R * b)
            yield ("ln_phi_shift", 0, "-", "-", [c, t, p], "ln_phi_shift", g(*x), grads(g, x))
    for tc, pc, w in COMPS:
        for t, p in ((0.8 * tc, 1e5), (1.2 * tc, 3e6)):
            def e(a, b, c, d):
                return mpf("5.373") * (1 + c) * (1 - a / d)
            x4 = [mpf(tc), mpf(pc), mpf(w), mpf(t)]
            x5 = [*x4, mpf(p)]
            k = lambda a, b, c, d, f: b / f * mpmath.exp(e(a, b, c, d))
            lk = lambda a, b, c, d, f: mpmath.log(b / f) + e(a, b, c, d)
            pw = lambda a, b, c, d: b * mpmath.exp(e(a, b, c, d))
            yield ("wilson_k", 0, "-", "-", [tc, pc, w, t, p], "k", k(*x5), grads(k, x5))
            yield ("wilson_ln_k", 0, "-", "-", [tc, pc, w, t, p], "ln_k", lk(*x5), grads(lk, x5))
            yield ("wilson_pressure", 0, "-", "-", [tc, pc, w, t], "p", pw(*x4), grads(pw, x4))


def main() -> None:
    """Write the reference table."""
    lines = ["function\tfamily\tform\tphase\tinputs\toutput\tvalue\tgradient"]
    lines.append("# generator: tools/oracle/uncertain_reference.py; mpmath 50 digits; mpmath.diff and implicit root slopes")
    for fn, fam, form, ph, ins, nm, val, g in rows():
        gs = ",".join(mp.nstr(mpf(v), 30) for v in g)
        lines.append(
            "\t".join([fn, str(fam), form, ph, ",".join(repr(float(v)) for v in ins), nm, mp.nstr(val, 30), gs])
        )
    OUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
