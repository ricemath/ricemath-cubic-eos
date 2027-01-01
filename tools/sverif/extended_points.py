"""Fresh saturation, phase split and stability references; no library calls."""
from __future__ import annotations

import sys
from operator import itemgetter
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType
    from typing import SupportsFloat

ROOT = Path(__file__).resolve().parents[2]


def bound(stem: str, name: str, label: str, column: int) -> int:
    """Read the existing per-type fixture ceiling, without changing it."""
    suffix = "_f32" if label == "f32" else ""
    rows = (ROOT / f"tests/data/{stem}{suffix}.tsv").read_text().splitlines()
    return max(int(v[column]) for v in (r.split("\t") for r in rows)
               if v[0] == name and v[column] != "-")


def row(label: str, name: str, args: list, value: SupportsFloat, limits: tuple) -> str:
    """Serialize a computed reference; retain a conditioning scale when needed."""
    k, scale = limits
    return (f"{label}\t{name}\t" + ",".join(f"{float(v):.17g}" for v in args)
            + f"\t{float(value):.17g}\t{k}\t-\t"
            + ("-" if scale is None else f"{scale:.17g}"))


def pure_rows(g: ModuleType, typ: type, label: str) -> list[str]:
    """Solve equal Gibbs energies at 60 and 90 digits with unchanged gap scaling."""
    s = sys.modules["gen_pure_saturation"]
    out = []
    for family in range(4):
        comp = tuple(float(typ(v)) for v in g.F.COMP["c1"])
        for tr in (0.37, 0.73, 0.993):
            t = float(typ(comp[0] * tr))
            seed = s.Mirror(family, comp, g.np.float64).pressure(t)[0]
            with g.mpmath.workdps(60):
                oracle = s.reference((family, comp), t, seed)
            with g.mpmath.workdps(90):
                other = s.reference((family, comp), t, seed)
                assert all(abs(a - b) <= abs(b) * g.mpmath.mpf("1e-40")
                           for a, b in zip(oracle, other, strict=True))
                p = float(typ(oracle[0]))
                inverse = s.reference((family, comp), t, p, inverse=True)[0]
            with g.mpmath.workdps(60):
                inverse_check = s.reference((family, comp), t, p, inverse=True)[0]
            with g.mpmath.workdps(90):
                assert abs(inverse - inverse_check) <= abs(inverse) * g.mpmath.mpf("1e-40")
            gap = float(other[2] - other[1])
            for name, arg, i, value in (
                    ("saturation_pressure", t, 0, other[0]),
                    ("saturation_z", t, 0, other[1]),
                    ("saturation_z", t, 1, other[2]),
                    ("saturation_temperature", p, 0, inverse)):
                out.append(row(label, name, [family, *comp, arg, i], value,
                               (bound("pure_saturation", name, label, 10),
                                abs(float(value)) / gap)))
    return out


def rr_rows(g: ModuleType, typ: type, label: str) -> list[str]:
    """Perturb feed amounts (not K) and check independent Rachford-Rice equations."""
    out = []
    for cid in range(20, 27):
        case = g.CASES[cid]
        z = [float(typ(v)) for v in case["x"]]
        z[0] = float(typ(z[0] * 1.00037))
        ks = [float(typ(v)) for v in case["k"]]
        with g.mpmath.workdps(80):
            zz, kk = g.F.fractions(z), list(map(g.F.m, ks))
            o = g.F.rr_o(zz, kk)
            s = g.F.rr_s(zz, kk, o)
            assert abs(o - s) <= abs(o) * g.mpmath.mpf("1e-40")
        suffix = "_f32" if label == "f32" else ""
        fixture = (ROOT / f"tests/fixtures/values{suffix}.tsv").read_text().splitlines()
        k = max(int(v[11]) for v in (r.split("\t") for r in fixture)
                if v[0] == "rachford_rice" and v[8] == "-")
        out.append(row(label, "rachford_rice", [cid, z[0]], s, (k, None)))
    return out


def mixture_rows(g: ModuleType, typ: type, label: str) -> list[str]:
    """Solve independent fugacity/normalization equations for every incipient element."""
    s = sys.modules["gen_mix_saturation"]
    out = []
    for j, (lo, hi) in enumerate(((0, 2), (1, 3), (2, 4), (1, 4))):
        case = {k: [float(typ(x)) for x in v[lo:hi]] for k, v in s.B["CASES"][3].items()}
        case["x"] = [1.0] * (hi - lo)
        family = 1 + j % 2
        t = float(typ(case["tc"][0] * 0.837))
        for dew in (False, True):
            name = "dew_pressure" if dew else "bubble_pressure"
            seed = s.mirror((family, case, t, g.np.float64), dew=dew)
            with g.mpmath.workdps(60):
                o = s.reference((family, case, g.mpmath.mpf(t), g.mpmath.mpf), seed, dew=dew)
            with g.mpmath.workdps(90):
                other = s.reference((family, case, g.mpmath.mpf(t), g.mpmath.mpf), seed, dew=dew)
                assert all(abs(a-b) <= abs(b) * g.mpmath.mpf("1e-40")
                           for a, b in zip(o, other, strict=True))
            for i, value in enumerate(other):
                out.append(row(label, name, [family, j, t, i], value,
                               (bound("mix_saturation", name, label, 6), None)))
    return out


def stability_rows(g: ModuleType, typ: type, label: str) -> list[str]:
    """Check TPD and both Wilson stationary trials at two arbitrary precisions."""
    s = sys.modules["gen_stability"]
    out = []
    for family in (1, 2):
        for cid in (2, 8):
            original = s.CASES[cid]
            s.CASES[cid] = {k: [float(typ(v)) for v in vs] for k, vs in original.items()}
            try:
                args = family, cid, float(typ(300.111)), float(typ(1000370.0))
                for stability in (False, True):
                    with g.mpmath.workdps(60):
                        state = s.State(args, g.mpmath.mpf)
                        w = list(reversed(state.z))
                        o, trial = (min((state.trial(vapor=v) for v in (True, False)),
                                        key=itemgetter(0)) if stability else (state.tpd(w), w))
                    with g.mpmath.workdps(90):
                        state = s.State(args, g.mpmath.mpf)
                        w = list(reversed(state.z))
                        other, trial = (min((state.trial(vapor=v) for v in (True, False)),
                                            key=itemgetter(0)) if stability else (state.tpd(w), w))
                        assert abs(o-other) <= g.mpmath.mpf("1e-40") * max(abs(other), 1)
                        scale = float(abs(other) + sum(abs(v*d) for v, d in
                                                      zip(trial, state.d, strict=True)))
                    name = "stability_test" if stability else "tangent_plane_distance"
                    out.append(row(label, name, [*args, 0], other,
                                   (bound("stability", name, label, 8), scale)))
            finally:
                s.CASES[cid] = original
    return out


def generate(g: ModuleType, typ: type, label: str) -> list[str]:
    """Collect fresh independent references for the missing functions."""
    return (pure_rows(g, typ, label) + rr_rows(g, typ, label)
            + mixture_rows(g, typ, label) + stability_rows(g, typ, label))
