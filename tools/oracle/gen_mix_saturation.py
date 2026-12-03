"""Generate mixture saturation references without calling the crate."""
import argparse
import math
import platform
import runpy
from pathlib import Path

import numpy as np

B = runpy.run_path(str(Path(__file__).with_name("gen_stability.py")))
F, M, X, mp = (B[k] for k in ("F", "M", "X", "mp"))
ROOT = Path(__file__).resolve().parents[2]
def phi(state: tuple, xs: list, p: object, phase: int) -> list:
    """Select a phase with the independent O, mirror, or X backend."""
    f, c, t, q = state
    if q is mp.mpf:
        a, b, *_ = F.mix_o(f, c, t, xs)
        z = F.phase_root_o(f, a * p / (F.gas() * t) ** 2, b * p / (F.gas() * t), phase)
        return F.ln_phi_o(f, c, (t, p), z, xs)
    if q is float:
        a, b, *_ = X.mix(f, c, xs, t)
        z = X.phase_root(f, a * p / (X.R * t) ** 2, b * p / (X.R * t), phase)
        return X.ln_phi(f, (c, xs), (t, p), z)
    a, b, *_ = M.mixture_params(q, f, c, xs, t)
    aa, bb = M.reduced(q, a, b, t, p)
    return M.ln_phi(q, f, (c, xs), (t, p), M.z_phase(q, f, aa, bb, phase))
def mirror(state: tuple, *, dew: bool) -> list:
    """Mirror Wilson initialization and 500 successive substitutions in numpy."""
    _, c, t, q = state
    w = [q(v) for v in c["x"]]
    w = [v / sum(w, q(0)) for v in w]
    ps = [q(p) * np.exp(q(5.373) * (q(1) + q(o)) * (q(1) - q(tc) / t))
          for tc, p, o in zip(c["tc"], c["pc"], c["omega"], strict=True)]
    p = q(1) / sum((v / s for v, s in zip(w, ps, strict=True)), q(0)) if dew else sum(
        (v * s for v, s in zip(w, ps, strict=True)), q(0))
    ks = [s / p for s in ps]
    for _ in range(500):
        u = [v / k if dew else v * k for v, k in zip(w, ks, strict=True)]
        u = [v / sum(u, q(0)) for v in u]
        x, y = (u, w) if dew else (w, u)
        logs = [lp - v for lp, v in zip(phi(state, x, p, 0), phi(state, y, p, 1), strict=True)]
        change = max(abs(lp - np.log(k)) for lp, k in zip(logs, ks, strict=True))
        ks = [np.exp(lp) for lp in logs]
        s = sum((v / k if dew else v * k for v, k in zip(w, ks, strict=True)), q(0))
        residual = max(abs(np.log(xi) + lp - np.log(yi) - vp) for xi, yi, lp, vp in zip(
            x, y, phi(state, x, p, 0), phi(state, y, p, 1), strict=True))
        if max(residual, abs(s - q(1)), change) <= q(64) * np.finfo(q).eps:
            assert max(abs(lp) for lp in logs) >= 1e-4
            return [p, *u]
        p = p / s if dew else p * s
    msg = f"mirror failed: {state}, {dew}"
    raise ArithmeticError(msg)
def reference(state: tuple, start: list, *, dew: bool) -> list:
    """Solve n fugacity equations and normalization using mpmath or scipy fsolve."""
    _, c, _, q = state
    log = mp.log if q is mp.mpf else np.log
    exp = mp.exp if q is mp.mpf else np.exp
    w = [q(v) / sum(q(v) for v in c["x"]) for v in c["x"]]
    def equations(first: float | np.ndarray, *rest: float) -> list:
        args = first if isinstance(first, np.ndarray) else (first, *rest)
        p, u = exp(args[0]), list(args[1:])
        x, y = (u, w) if dew else (w, u)
        return [log(yi) + v - log(xi) - lp for xi, yi, lp, v in zip(
            x, y, phi(state, x, p, 0), phi(state, y, p, 1), strict=True)] + [sum(u) - 1]
    initial = [log(q(float(start[0]))), *(q(float(v)) for v in start[1:])]
    sol = mp.findroot(equations, initial, tol=mp.mpf("1e-45")) if q is mp.mpf else B[
        "X"].optimize.fsolve(equations, initial, xtol=1e-11)
    assert max(abs(v) for v in equations(*sol)) < q("1e-40" if q is mp.mpf else 1e-8)
    return [exp(sol[0]), *sol[1:]]
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(50):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            lines = [f"# generator: tools/oracle/gen_mix_saturation.py 1.0; date {date}",
                     (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                     f"numpy {np.__version__}; scipy {B['scipy'].__version__}"),
                     ("# O: 50 digits, residual < 1e-40; X: fsolve < 1e-8; "
                     "k: power of two >= 4 mirror error, >= 16; bound k eps |O|"),
                     "function\tfamily\tcase\tt\terror\to\tk\tx"]
            for dew in (False, True):
                name = "dew_pressure" if dew else "bubble_pressure"
                for j in range(4):
                    lo, hi = ((0, 2), (1, 3), (2, 4), (1, 4))[j]
                    c = {k: v[lo:hi] for k, v in B["CASES"][3].items()}
                    c["x"] = [1.0] * (hi - lo)
                    for step in range(3):
                        temp = int(c["tc"][0] * (0.8 + 0.05 * step))
                        f = 1 + j % 2
                        m = mirror((f, c, dtype(temp), dtype), dew=dew)
                        o = reference((f, c, mp.mpf(temp), mp.mpf), m, dew=dew)
                        x = reference((f, c, float(temp), float), m, dew=dew)
                        fields = range(len(o)) if step == 1 else range(1)
                        err = max(abs(float(m[i]) / float(o[i]) - 1) for i in fields)
                        k = 2 ** math.ceil(math.log2(max(16, 4 * err / np.finfo(dtype).eps)))
                        oo = ",".join(f"{float(o[i]):.17g}" for i in fields)
                        xx = ",".join(f"{x[i]:.17g}" for i in fields)
                        assert all(abs(x[i] / float(o[i]) - 1) < 1e-8 for i in fields)
                        lines.append(f"{name}\t{f}\t{j}\t{temp}\t-\t{oo}\t{k}\t{xx}")
            for name in ("bubble_pressure", "dew_pressure"):
                indices = [i for i, line in enumerate(lines) if line.startswith(name)]
                bound = max(int(lines[i].split("\t")[6]) for i in indices)
                for i in indices:
                    cells = lines[i].split("\t")
                    cells[6] = str(bound)
                    lines[i] = "\t".join(cells)
            lines.extend(f"bubble_pressure\t2\t0\t180\t{e}\t0\t16\t0" for e in
                         ("InvalidInput:x", "InvalidInput:t", "InvalidInput:work",
                          "InvalidInput:y", "NoValue"))
            (ROOT / f"tests/data/mix_saturation{suffix}.tsv").write_text("\n".join(lines) + "\n")
