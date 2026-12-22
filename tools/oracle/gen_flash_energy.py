"""Generate PH/PS forward targets by quadrature and independent EOS backends."""

from __future__ import annotations

import argparse
import platform
import runpy
from importlib import import_module
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
mp = import_module("mpmath")
scipy = import_module("scipy")
integrate = import_module("scipy.integrate")
S = runpy.run_path(str(Path(__file__).with_name("gen_pure_saturation.py")))
F: ModuleType = S["F"]
M: ModuleType = S["M"]
X: ModuleType = S["X"]


def coefficients(index: int, dtype: type) -> list[float]:
    """Caller test polynomials, rounded to the target type before integration."""
    return [float(dtype(v)) for v in (30 + 5 * index, 0.01, 0.00001)]


def ideal(q: list, t: float, p: float, *, coarse: bool, dtype: type) -> tuple:
    """Integrate Cp and Cp/T by quadrature, rather than porting Rust antiderivatives."""
    if coarse:
        q, t, p = list(map(float, q)), float(t), float(p)
    h, s = 0, 0
    for i, fraction in enumerate(q):
        if fraction == 0:
            continue
        cs = coefficients(i, dtype)
        if coarse:
            dh = integrate.quad(lambda u, cs=cs: sum(a * u**k for k, a in enumerate(cs)), 300, t)[0]
            ds = integrate.quad(
                lambda u, cs=cs: sum(a * u**k for k, a in enumerate(cs)) / u, 300, t
            )[0]
            log, r = np.log, X.R
        else:
            cs = list(map(mp.mpf, cs))
            dh = mp.quad(lambda u, cs=cs: mp.fsum(a * u**k for k, a in enumerate(cs)), [300, t])
            ds = mp.quad(lambda u, cs=cs: mp.fsum(a * u**k for k, a in enumerate(cs)) / u, [300, t])
            log, r = mp.log, F.gas()
        h += fraction * (100 * i + dh)
        s += fraction * (i + ds - r * log(fraction * p / 100000))
    return h, s


def caloric(model: tuple, tp: tuple, state: dict, *, coarse: bool, dtype: type) -> tuple:
    """Add independently computed EOS departures to each phase ideal property."""
    fam, case = model
    t, p = tp
    totals = []
    for q, root in ((state["x"], state["zl"]), (state["y"], state["zv"])):
        cs = {**case, "x": q}
        if coarse:
            residual = [X.value(name, [fam, 1, float(t), float(p), float(root)], {1: cs})
                        for name in ("residual_enthalpy", "residual_entropy")]
        else:
            residual = F.residual_o(fam, cs, t, p, root)[:2]
        ig = ideal(q, t, p, coarse=coarse, dtype=dtype)
        totals.append([a + b for a, b in zip(residual, ig, strict=True)])
    v = state["v"]
    return tuple((1 - v) * a + v * b for a, b in zip(*totals, strict=True))


def state_at(fam: int, cid: int, t: float, p: float) -> tuple:
    """High precision equilibrium; scipy root is the separate coarse check."""
    case = F.CASES[cid]
    start = M.flash(np.float64, fam, case, np.float64(t), np.float64(p))
    if start["phase"] == 2:
        state = F.flash_o(fam, case, t, p, start["lnk"])
        coarse = X.flash(fam, case, t, p)
        assert coarse is not None
    else:
        q = F.fractions(case["x"])
        a, b, _, _ = F.mix_o(fam, case, t)
        rt = F.gas() * t
        root = F.phase_root_o(fam, a * p / rt**2, b * p / rt, 2)
        state = {"v": start["v"], "x": q, "y": q, "zl": root, "zv": root}
        coarse = {k: [float(v) for v in val] if isinstance(val, list) else float(val)
                  for k, val in state.items()}
    return state, coarse


def generate(date: str) -> None:
    """Write references for both precisions; existing fixture files stay untouched."""
    mp.mp.dps = 60
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        for fam in range(4):
            for cid, temp, pressure in ((1, 300, 100000), (1, 110, 1000000),
                                       (2, 300, 2000000), (8, 250, 2000000)):
                t, p = float(dtype(temp)), float(dtype(pressure))
                state, coarse = state_at(fam, cid, t, p)
                rows.extend(make_rows((fam, cid, t, p), (state, coarse), dtype, mode="pt"))
            case = F.CASES[1]
            comp = tuple(v[0] for v in (case["tc"], case["pc"], case["omega"]))
            t = float(dtype(comp[0] * 0.7))
            seed = S["Mirror"](fam, comp, np.float64).pressure(t)[0]
            p = float(dtype(S["reference"]((fam, comp), t, seed)[0]))
            ts, zl, zv = S["reference"]((fam, comp), t, p, inverse=True)
            tx, zlx, zvx = S["reference"]((fam, comp), t, p, inverse=True, coarse=True)
            for vapor in (0.0, 0.25, 0.75, 1.0):
                state = {"v": mp.mpf(vapor), "x": [mp.mpf(1)], "y": [mp.mpf(1)],
                         "zl": zl, "zv": zv}
                coarse = {**state, "zl": zlx, "zv": zvx}
                rows.extend(make_rows((fam, 1, ts, p), (state, coarse), dtype, mode="dome", tx=tx))
        header = [
            (f"# generator: tools/oracle/gen_flash_energy.py 1.0; date {date}; "
            f"python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"),
            "# O: 60-digit EOS equilibrium and quadrature; X: scipy equilibrium and quadrature",
            "# caller Cp_i: [30+5*i, 0.01, 0.00001]; Tr=300 K; Pr=100000 Pa; hr=100*i; sr=i",
            "# bounds: relative 2e-8 f64, 3e-3 f32; absolute 1e-8 f64, 3e-4 f32",
            "function\tfamily\tcase\tmode\tt\tp\ttarget\tx_target\tv\tzl\tzv\tx\ty",
        ]
        (ROOT / "tests" / "data" / f"flash_energy{suffix}.tsv").write_text(
            "\n".join(header + rows) + "\n", encoding="utf-8")


def make_rows(inputs: tuple, states: tuple, dtype: type,
              *, mode: str, tx: float | None = None) -> list[str]:
    """Serialize both property targets and their complete equilibrium solution."""
    fam, cid, t, p = inputs
    state, coarse = states
    model = (fam, F.CASES[cid])
    targets = caloric(model, (t, p), state, coarse=False, dtype=dtype)
    checks = caloric(model, (t if tx is None else tx, p), coarse, coarse=True, dtype=dtype)
    rows = []
    for name, target, check in zip(("ph_flash", "ps_flash"), targets, checks, strict=True):
        assert abs(float(target) - float(check)) < 1e-7 * max(1, abs(float(target)))
        values = (t, p, target, check, state["v"], state["zl"], state["zv"])
        fields = [name, str(fam), str(cid), mode,
                  *(repr(float(v)) for v in values),
                  *("~".join(repr(float(v)) for v in state[k]) for k in ("x", "y"))]
        rows.append("\t".join(fields))
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
