"""Replay Rust core results written as hex by fixture_results, including f32 bits."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from dataclasses import astuple
from pathlib import Path

import pyrmathcubiceos as eos
import pytest
from pyrmathcubiceos._errors import check
from pyrmathcubiceos._functions import FUNCTIONS, LIB
from pyrmathcubiceos._native import ROOT, ErrorDetail


def _unpack(text: str) -> list[float]:
    return (
        [] if text == "-" else [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]
    )


def _arguments(name: str, values: list[float]) -> list[object]:
    remaining = iter(values)
    args: list[object] = []
    n = 0
    if name.startswith("pure_"):
        args = [int(next(remaining)), eos.Component(*(next(remaining) for _ in range(3)))]
    elif name in {"mixture_params", "mixture_d2a_dt2", "pressure"} or name.startswith("residual_"):
        family, n = int(next(remaining)), int(next(remaining))
        comps = tuple(eos.Component(*(next(remaining) for _ in range(3))) for _ in range(n))
        kij = tuple(next(remaining) for _ in range(int(next(remaining))))
        args = [eos.Mixture(family, comps, kij), [next(remaining) for _ in range(n)]]
    elif name in {"rachford_rice", "phase_compositions", "translated_volume"}:
        n = int(next(remaining))
        args = [[next(remaining) for _ in range(n)], [next(remaining) for _ in range(n)]]
    args.extend(remaining)
    if "work" in FUNCTIONS[name]:
        args.append([0.0] * (3 * n))
    if name == "phase_compositions":
        args += [[0.0] * n, [0.0] * n]
    return args


def _rows() -> list[tuple[str, str, str, list[float], list[float]]]:
    path = Path(
        os.environ.get("RICEMATH_CUBIC_EOS_RESULTS", ROOT / "target/python/fixture_results.tsv")
    )
    rows = []
    counts = {}
    for line in path.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, number, label, args, result, status, _ = line.split("\t")
        number = int(number)
        if number >= 19 or status != "0":
            continue
        name = list(FUNCTIONS)[number]
        key = (precision, name)
        seen = counts.setdefault(key, set())
        if args not in seen and len(seen) < 2:
            rows.append((precision, name, label, _unpack(args), _unpack(result)))
        seen.add(args)
    assert len(counts) == 38
    assert min(map(len, counts.values())) >= 2
    return rows


@pytest.mark.parametrize(("precision", "name", "label", "values", "want"), _rows())
def test_core_bits(precision: str, name: str, label: str, values: list, want: list) -> None:
    """Given valid fixture inputs, when called, then both precisions match Rust bits."""
    args = _arguments(name, values)
    result = getattr(eos, name + ("_f32" if precision == "f32" else ""))(*args)
    if name == "phase_compositions":
        x, y = args[-2:]
        assert isinstance(x, list)
        assert isinstance(y, list)
        got = x + y
    elif isinstance(result, eos.Roots):
        got = [result.count, *result.z, *([0.0] * (3 - result.count))]
    elif isinstance(result, eos.MixParams):
        got = list(astuple(result))
    else:
        got = [result]
    fmt = "<f" if precision == "f32" else "<d"
    assert [struct.pack(fmt, v) for v in got] == [struct.pack(fmt, v) for v in want], label


def test_public_api() -> None:
    """Given the package, when inspected, then exports, stubs and version agree."""
    tree = ast.parse((ROOT / "python/pyrmathcubiceos/__init__.pyi").read_text())
    names = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    imported = {
        a.asname or a.name for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names
    }
    assert set(eos.__all__) == set(names) | imported
    for name, node in names.items():
        assert list(inspect.signature(getattr(eos, name)).parameters) == [
            a.arg for a in node.args.args
        ]
    version = next(
        line
        for line in (ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    )
    assert eos.__version__ == ast.literal_eval(version.split("=", 1)[1].strip())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the error names all three places."""
    env = os.environ | {"RICEMATH_CUBIC_EOS_LIB": str(tmp_path / "missing.so")}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathcubiceos"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(tmp_path / "missing.so") in result.stderr
    assert "target/release" in result.stderr
    assert "_lib" in result.stderr


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "field", "position"),
    [
        ("alpha", [2, 0.1, -1.0], "tr", 2),
        (
            "mixture_params",
            [eos.Mixture(2, (eos.Component(190.0, 4e6, 0.1),)), [1.0], -1.0, [0.0] * 3],
            "t",
            3,
        ),
        ("rachford_rice", [[1.0], [-1.0]], "k", 2),
        (
            "residual_gibbs",
            [eos.Mixture(2, (eos.Component(190.0, 4e6, 0.1),)), [1.0], -1.0, 1e5, 1.0, [0.0] * 3],
            "t",
            3,
        ),
        ("z_roots", [2, -1.0, 0.01], "a", 1),
        ("ln_phi_shift", [0.0, -1.0, 1e5], "t", 1),
    ],
)
def test_call_error(suffix: str, name: str, args: list, field: str, position: int) -> None:
    """Given invalid inputs, when called, then the C detail belongs to this call."""
    with pytest.raises(eos.InvalidInputError) as caught:
        getattr(eos, name + suffix)(*args)
    error = caught.value
    assert error.status == 1 + 256 * (position + 1)
    assert error.name == field
    assert error.position == position
    assert error.reason


@pytest.mark.parametrize(
    ("kind", "name"),
    enumerate(
        [
            "InvalidInputError",
            "NoValueError",
            "NoConvergenceError",
            "NullPointerError",
            "PanicError",
            "UnknownError",
        ],
        1,
    ),
)
def test_error_details(kind: int, name: str) -> None:
    """Given a C detail, when checked, then kind, numbers and text are preserved."""
    detail = ErrorDetail(
        set=31,
        expected=3,
        found=2,
        index=1,
        expected_value=4.0,
        found_value=5.0,
        field=b"x",
        reason=b"bad value",
    )
    with pytest.raises(getattr(eos, name)) as caught:
        check(kind, detail)
    error = caught.value
    assert error.position is None
    assert (error.name, error.reason) == ("x", "bad value")
    assert (error.expected, error.found, error.index, error.expected_value, error.found_value) == (
        3,
        2,
        1,
        4.0,
        5.0,
    )
    assert error.kind_name == LIB.rm_cubiceos_error_kind_name(kind).decode()
    check(0, detail)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_short_output(suffix: str) -> None:
    """Given unequal output buffers, when called, then C rejects safely without writes."""
    x, y = [9.0, 9.0], [8.0]
    with pytest.raises(eos.InvalidInputError):
        getattr(eos, "phase_compositions" + suffix)([0.5, 0.5], [2.0, 0.5], 0.5, x, y)
    assert (x, y) == ([9.0, 9.0], [8.0])
