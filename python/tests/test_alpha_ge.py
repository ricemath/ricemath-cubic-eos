"""Replay the alpha, excess-Gibbs and stable-flash reference files through the Python layer."""

import math
from pathlib import Path

import pyrmathcubiceos as eos
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
FAMILY = {"Srk": 1, "Pr": 2}
FORM = {"rk": 0, "twu": 1, "mc": 2}
PHASE = {"Liquid": 0, "Vapor": 1, "-": 1}
GAS_CONSTANT = 8.314_462_618_153_24
PAIRS = [
    [(190.564, 4.5992e6, 0.01142), (425.125, 3.796e6, 0.201)],
    [(304.13, 7.3773e6, 0.22394), (369.83, 4.248e6, 0.1523)],
]
KA = [0.0, 0.03, 0.01, 0.0]
KB = [0.0, 1.0e-4, -5.0e-5, 0.0]
KC = [0.0, 2.0, -1.0, 0.0]
MARGULES = 0.3


def rows(name: str) -> list[list[str]]:
    """Read the data rows of a reference file."""
    lines = (DATA / name).read_text().splitlines()
    return [line.split("\t") for line in lines if not line.startswith("#")][1:]


def close(got: float, want: float, tol: float) -> bool:
    """Say whether got is within the relative tolerance."""
    return abs(got - want) <= tol * max(abs(want), 1e-3)


def alpha_row(c: list[str], suffix: str, tol: float) -> None:
    """Check one alpha reference row."""
    form = FORM[c[2]]
    f = [float(v) for v in c[3:6]]
    comps = [eos.Component(*(float(q) for q in s.split(":"))) for s in c[6].split(";")]
    x = [float(v) for v in c[7].split(";")]
    n = len(comps)
    kij = [0.0 if i == j else float(c[8]) for i in range(n) for j in range(n)]
    mix = eos.Mixture(FAMILY[c[1]], tuple(comps), tuple(kij))
    forms = [v for _ in comps for v in (float(form), *f)]
    t, arg, idx = float(c[9]), float(c[10]), int(c[12])
    phase, want = PHASE[c[11]], float(c[13])
    call = {s: getattr(eos, s) for s in (c[0] + suffix, "x")[:1]}[c[0] + suffix]
    fam, comp = FAMILY[c[1]], comps[0]
    got = {
        "alpha_derivs": lambda: call(form, *f, comp.tc, t)[idx],
        "pure_a_derivs": lambda: call(fam, form, *f, comp, t)[idx],
        "pressure_alpha": lambda: call(fam, form, *f, comp, t, arg),
        "z_alpha": lambda: call(fam, form, *f, comp, t, arg, phase),
        "ln_phi_alpha": lambda: call(fam, form, *f, comp, t, arg, phase)[0],
        "mixture_pressure_alpha": lambda: call(mix, forms, x, t, arg),
        "mixture_z_alpha": lambda: call(mix, forms, x, t, arg, phase),
        "mixture_ln_phi_alpha": lambda: call(mix, forms, x, t, arg, phase)[idx],
    }[c[0]]()
    assert close(got, want, tol), c


@pytest.mark.parametrize(("suffix", "tol"), [("", 1e-9), ("_f32", 2e-3)])
def test_alpha_rows_agree_with_the_reference_file(suffix: str, tol: float) -> None:
    """Given the alpha rows, when replayed, then the values agree."""
    table = rows("alpha.tsv")
    for c in table:
        alpha_row(c, suffix, tol)
    assert len(table) > 500


def ge_inputs(c: list[str]) -> tuple[list[eos.Component], float, float, list[float], list[float]]:
    """Make the inputs of one excess-Gibbs row."""
    comps = [eos.Component(*q) for q in PAIRS[int(c[2])]]
    t, x1 = float(c[3]), float(c[5])
    x = [x1, 1.0 - x1]
    ge = GAS_CONSTANT * t * MARGULES * x[0] * x[1]
    return comps, t, ge, x, [MARGULES * x[1] ** 2, MARGULES * x[0] ** 2]


def test_ge_rows_agree_with_the_reference_file() -> None:
    """Given the mixing rows, when replayed, then the values agree."""
    method = {"vdw": 0, "hv": 1, "ws": 2}
    table = rows("mixing_ge.tsv")
    for c in table:
        comps, t, ge, x, lng = ge_inputs(c)
        fam, o = int(c[1]), [float(v) for v in c[7:]]
        for suffix, rel, ab in (("", 1e-9, 1e-12), ("_f32", 1e-3, 1e-5)):
            args = (method[c[6]], fam, comps, KA, KB, KC, x, t)
            if c[0] == "ln_phi_ge":
                out = getattr(eos, "ge_ln_phi" + suffix)(*args, float(c[4]), 1, ge, lng)
                pair = out[:2]
                assert len(out) == 2
                want = o[:2]
            else:
                pair = getattr(eos, "ge_params" + suffix)(*args, ge, lng)
                want = o[:2]
            assert all(abs(g - w) <= rel * abs(w) + ab for g, w in zip(pair, want, strict=True)), c
    assert len(table) == 288


def test_kij_value_follows_a_plus_b_t_plus_c_over_t() -> None:
    """Given the kij model, when evaluated, then it is A plus B t plus C over t."""
    for t in (150.0, 300.0, 500.0):
        got = eos.kij_value(2, KA, KB, KC, 0, 1, t)
        assert math.isclose(got, KA[1] + KB[1] * t + KC[1] / t, rel_tol=1e-12)
        assert math.isclose(
            eos.kij_value_f32(2, KA, KB, KC, 1, 0, t), KA[2] + KB[2] * t + KC[2] / t, rel_tol=1e-4
        )
    assert eos.kij_value(2, KA, KB, KC, 1, 1, 300.0) == 0.0


def cases() -> dict[int, dict[str, list[float]]]:
    """Read the case table."""
    out: dict[int, dict[str, list[float]]] = {}
    for c in rows("../fixtures/cases.tsv"):
        out.setdefault(int(c[0]), {})[c[1]] = (
            [] if c[2] == "-" else [float(v) for v in c[2].split(",")]
        )
    return out


def test_flash_stable_rows_agree_with_the_reference_file() -> None:
    """Given the flash rows, when solved, then they agree with the oracle."""
    table = [c for c in rows("flash_stable.tsv") if c[5] == "64"]
    assert table
    for c in table:
        case = cases()[int(c[2])]
        comps = tuple(
            eos.Component(*q) for q in zip(case["tc"], case["pc"], case["omega"], strict=True)
        )
        n = len(comps)
        mix = eos.Mixture(int(c[1]), comps, tuple(case["kij"]))
        x, y = [0.0] * (n + 1), [0.0] * (n + 1)
        work = [0.0] * (n * n + 12 * n + 1)
        flash = eos.pt_flash_stable(mix, case["x"], float(c[3]), float(c[4]), work, x, y)
        oracle = [float(v) for v in c[7].split(",")]
        tol = float(c[6]) * 2.220446049250313e-16
        got = [flash.v, flash.z_liquid, flash.z_vapor, *x[:n], *y[:n]]
        if flash.phase == 3:
            continue
        assert all(
            abs(g - o) <= tol * max(abs(o), 1.0) for g, o in zip(got, oracle, strict=True)
        ), c


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_input_raises_the_python_error(suffix: str) -> None:
    """Given invalid input, when called, then the Python error is raised."""
    comp = eos.Component(190.6, 4.6e6, 0.011)
    with pytest.raises(eos.InvalidInputError):
        getattr(eos, "alpha_derivs" + suffix)(0, 0.0, 0.0, 0.0, -1.0, 300.0)
    with pytest.raises(eos.InvalidInputError):
        getattr(eos, "pressure_alpha" + suffix)(2, 0, 0.0, 0.0, 0.0, comp, -5.0, 1e-3)
    with pytest.raises(eos.InvalidInputError):
        getattr(eos, "kij_value" + suffix)(2, KA, KB, KC, 5, 0, 300.0)
    mix = eos.Mixture(2, (comp,), ())
    with pytest.raises(eos.InvalidInputError):
        getattr(eos, "pt_flash_stable" + suffix)(
            mix, [0.0], 300.0, 1e5, [0.0] * 13, [0.0] * 2, [0.0] * 2
        )
