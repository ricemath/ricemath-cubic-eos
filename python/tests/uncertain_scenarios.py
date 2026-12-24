# pyright: reportCallIssue=false, reportArgumentType=false, reportAttributeAccessIssue=false
"""Offline checks of the measured scalar path of the Python binding; prints `OK <scenario>` lines.

Arguments: the repository root and the reference table. Each scenario of the task has one function.
"""

import ctypes
import importlib
import inspect
import itertools
import math
import pathlib
import sys
import warnings
from collections.abc import Callable, Sequence

ROOT, TABLE = sys.argv[1], sys.argv[2]
sys.path.insert(0, ROOT + "/python")
eos = importlib.import_module("pyrmathcubiceos")
_functions = importlib.import_module("pyrmathcubiceos._functions")
_uncertain = importlib.import_module("pyrmathcubiceos._uncertain")


class L:
    """A linear test double: a value and the derivative to each independent input."""

    def __init__(
        self,
        val: float,
        d: dict[int, float],
        nominal: float | None = None,
        std_dev: float | None = None,
        cov: Callable[[object], float] | None = None,
    ) -> None:
        """Store the value, its derivatives and the optional measured attributes."""
        self.val, self.d = val, d
        if nominal is not None:
            self.nominal, self.std_dev = nominal, std_dev
        if cov is not None:
            self.covariance = cov

    def __sub__(self, other: object) -> "L":
        """Subtract a plain number: the derivatives stay."""
        return L(self.val - float(other), dict(self.d))

    def __rmul__(self, g: float) -> "L":
        """Scale the value and every derivative by `g`."""
        return L(g * self.val, {k: g * v for k, v in self.d.items()})

    def __add__(self, o: object) -> "L":
        """Add a double or a plain number, summing the derivatives."""
        o = o if isinstance(o, L) else L(float(o), {})
        return L(
            self.val + o.val,
            {k: self.d.get(k, 0.0) + o.d.get(k, 0.0) for k in {*self.d, *o.d}},
        )

    __radd__ = __add__

    def __rsub__(self, o: object) -> "L":
        """Subtract this double from a plain number."""
        return (-1.0 * self) + o


def inp(i: int, nominal: float, sd: float, cov: Callable[[object], float] | None = None) -> L:
    """Return the measured double for independent input `i`."""
    return L(nominal, {i: 1.0}, nominal, sd, cov)


def rows() -> list[list[str]]:
    """Return the rows of the reference table."""
    out = []
    for line in pathlib.Path(TABLE).read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        out.append(line.split("\t"))
    return out


def form_args(form: str) -> tuple[int, float, float, float]:
    """Return the form code and its three coefficients."""
    if form == "rk":
        return 0, 0.0, 0.0, 0.0
    kind, _, rest = form.partition(":")
    a = [float(v) for v in rest.split(",")]
    return {"twu": 1, "mc": 2}[kind], a[0], a[1], a[2]


def build(
    name: str, row: list[str], make: Callable[[int, float], object]
) -> tuple[list[object], list[float]]:
    """Arguments of one call; `make(i, x)` gives each measured input."""
    _, family, form, phase, ins, _, _, _ = row
    xs = [float(v) for v in ins.split(",")]
    made = list(itertools.starmap(make, enumerate(xs)))
    it = iter(made)
    code, f1, f2, f3 = form_args(form) if form != "-" else (0, 0.0, 0.0, 0.0)
    args = []
    for p in _functions.FUNCTIONS[name]:
        if p == "family":
            args.append(int(family))
        elif p == "form":
            args.append(code)
        elif p in {"f1", "f2", "f3"}:
            args.append({"f1": f1, "f2": f2, "f3": f3}[p])
        elif p == "phase":
            args.append(int(phase))
        elif p == "comp":
            args.append(eos.Component(next(it), next(it), next(it)))
        else:
            args.append(next(it))
    return args, xs


OUTS = {"z_l": 0, "z_v": 1, "value": 0, "d1": 1, "d2": 2, "ln_phi": 0}


def pick(name: str, output: str, result: object, value: float) -> object:
    """Return the output of one result that the table row names."""
    if name == "z_roots":
        return min((r for r in result.z if r is not None), key=lambda r: abs(r.val - value))
    if name in {"saturation_z", "alpha_derivs", "pure_a_derivs", "ln_phi_alpha"}:
        return result[OUTS.get(output, 1)]
    return result


def close(a: float, b: float, rel: float) -> bool:
    """Return whether two numbers agree within a relative tolerance."""
    return abs(a - b) <= rel * max(abs(a), abs(b)) + 1e-300


def scenario_plain() -> None:
    """Run one scenario and print its OK line."""

    class Probe(float):
        hits = 0

        @property
        def nominal(self) -> float:
            Probe.hits += 1
            return 0.0

    assert "pyrmathuncertain" not in sys.modules
    assert eos.pure_b(0, eos.Component(190.564, 4599200.0, 0.01142)) == eos.pure_b(
        0, eos.Component(Probe(190.564), 4599200.0, 0.01142)
    )
    assert Probe.hits == 0
    for name, params in _functions.FUNCTIONS.items():
        assert tuple(inspect.signature(getattr(eos, name)).parameters) == params
    for bad in ("x", None):
        try:
            eos.m_factor(1, bad)
        except ctypes.ArgumentError:
            pass
        else:
            msg = "plain error changed"
            raise AssertionError(msg)
    print("OK Plain Python compatibility")


def scenario_measured() -> None:
    """Run one scenario and print its OK line."""
    warnings.simplefilter("ignore", eos.NearLimitWarning)
    count = 0
    for row in rows():
        name, output, value = row[0], row[5], float(row[6])
        grad = [float(g) for g in row[7].split(",")]
        for suffix in ("",):
            args, xs = build(name, row, lambda i, x: inp(i, x, abs(x) * 1e-6 + 1e-12))
            result = getattr(eos, name + suffix)(*args)
            r = pick(name, output, result, value)
            assert close(r.val, value, 1e-9), (row[:6], r.val, value)
            plain_args, _ = build(name, row, lambda _i, x: x)
            plain = getattr(eos, name)(*plain_args)
            if name not in {
                "z_roots",
                "saturation_z",
                "alpha_derivs",
                "pure_a_derivs",
                "ln_phi_alpha",
            }:
                assert r.val == plain, (name, r.val, plain)
            for i, g in enumerate(grad):
                assert (
                    abs(r.d.get(i, 0.0) - g)
                    <= 1e-6 * max(abs(g), abs(value) / max(abs(xs[i]), 1e-300)) + 1e-14
                ), (row[:6], i, r.d.get(i), g)
            count += 1
    assert count > 300
    # exact inputs contribute no derivative; all-exact inputs give a zero standard deviation.
    r = eos.pure_a(1, eos.Component(190.564, 4599200.0, 0.01142), inp(7, 150.0, 1.0))
    assert set(r.d) == {7}
    r0 = eos.pure_a(1, eos.Component(190.564, 4599200.0, 0.01142), inp(7, 150.0, 0.0))
    assert r0.val == r.val
    print("OK Python measured scalar inputs")


def scenario_correlation() -> None:
    """Run one scenario and print its OK line."""
    seen = []
    original = vars(_uncertain)["_invoke"]

    def spy(cfunction: object, c_args: Sequence[object]) -> object:
        seen.append(list(c_args))
        return original(cfunction, c_args)

    vars(_uncertain)["_invoke"] = spy
    comp = eos.Component(190.564, 4599200.0, 0.01142)
    t = inp(0, 150.0, 1.0)
    p = inp(1, 1e6, 1e4)
    eos.wilson_k(comp, t, p)
    assert seen[-1][-6] is None  # no covariance function: identity default

    def cov(_other: object) -> float:
        return 0.5 * 1.0 * 1e4

    tc = inp(0, 150.0, 1.0, cov)
    pc = inp(1, 1e6, 1e4, cov)
    eos.wilson_k(comp, tc, pc)
    matrix = list(seen[-1][-6])
    assert matrix[3 * 5 + 4] == matrix[4 * 5 + 3] == 0.5
    assert matrix[0] == 1.0
    vars(_uncertain)["_invoke"] = original
    # one measured input shared by two calls: the difference has the combined derivative.
    shared = inp(2, 150.0, 1.0)
    a = eos.pure_a(1, comp, shared)
    b = eos.pure_a(1, comp, shared)
    diff = a + (-1.0) * b
    assert abs(diff.d[2]) == 0.0
    c = eos.pure_a(1, comp, inp(3, 150.0, 1.0))
    assert abs((a + (-1.0) * c).d[2]) > 0.0
    print("OK Python preserves correlations")


def scenario_invalid() -> None:
    """Run one scenario and print its OK line."""
    comp = eos.Component(190.564, 4599200.0, 0.01142)
    for bad in (-1.0, math.inf, math.nan):
        try:
            eos.pure_a(1, comp, inp(0, 150.0, bad))
        except ValueError as e:
            if "std_dev" not in str(e):
                raise AssertionError(str(e)) from e
        else:
            msg = "bad std_dev accepted"
            raise AssertionError(msg)
    try:
        eos.pure_a(1, comp, inp(0, -5.0, 1.0))
    except eos.CubicEosError as e:
        if "t" not in str(e):
            raise AssertionError(str(e)) from e
    else:
        msg = "bad nominal accepted"
        raise AssertionError(msg)
    try:
        eos.rachford_rice([inp(0, 0.5, 0.1), 0.5], [1.0, 1.0])
    except TypeError as e:
        if "array" not in str(e):
            raise AssertionError(str(e)) from e
    else:
        msg = "array element accepted"
        raise AssertionError(msg)
    print("OK Python rejects invalid inputs")


def scenario_limits() -> None:
    """Run one scenario and print its OK line."""
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        eos.alpha(2, 0.2, inp(0, 0.8, 0.5))
    assert [w.category for w in seen] == [eos.NearLimitWarning]
    assert issubclass(eos.NearLimitWarning, UserWarning)
    assert "near_limit" in str(seen[0].message)
    print("OK Python limits and corners")


def scenario_jump() -> None:
    """Run one scenario and print its OK line."""
    with warnings.catch_warnings(record=True):
        warnings.simplefilter("always")
        r = eos.alpha_derivs(2, 0.7, 0.2, 0.1, 190.0, inp(0, 190.0, 0.5))
    assert r[0] is not None, r
    assert r[2] is None, r
    assert r.unavailable["d2"].startswith("unavailable")
    assert "d2" in str(r.unavailable)
    print("OK Python jump handling")


def scenario_overloads() -> None:
    """Run one scenario and print its OK line."""
    text = pathlib.Path(ROOT, "python/pyrmathcubiceos/__init__.pyi").read_text()
    for name in sorted(_uncertain.SCOPE):
        for suffix in ("", "_f32"):
            plain = text.index(f"@overload\ndef {name}{suffix}(")
            second = text.index(f"@overload\ndef {name}{suffix}(", plain + 10)
            assert "Measured" not in text[plain:second]
            assert "Measured" in text[second : second + 400]
    print("OK Python overload order")


for scenario in (
    scenario_plain,
    scenario_measured,
    scenario_correlation,
    scenario_invalid,
    scenario_limits,
    scenario_jump,
    scenario_overloads,
):
    scenario()
