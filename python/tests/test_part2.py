"""Replay part 2 Rust results written as hex by fixture_results, including f32 bits."""

import os
import struct
from pathlib import Path

import pytest
import ricemath_cubic_eos as eos
from ricemath_cubic_eos._functions import FUNCTIONS
from ricemath_cubic_eos._native import ROOT


def _unpack(text: str) -> list[float]:
    return [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]


def _rows() -> list[tuple]:
    path = Path(
        os.environ.get("RICEMATH_CUBIC_EOS_RESULTS", ROOT / "target/python/fixture_results.tsv")
    )
    rows, seen = [], {}
    for line in path.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, number, label, args, result, status, _ = line.split("\t")
        number = int(number)
        if number < 19 or status != "0":
            continue
        name = list(FUNCTIONS)[number]
        inputs = seen.setdefault((precision, name), set())
        if args not in inputs and len(inputs) < 2:
            rows.append((precision, name, label, _unpack(args), _unpack(result)))
        inputs.add(args)
    assert len(seen) == 36
    assert min(map(len, seen.values())) >= 2
    return rows


def _arguments(name: str, values: list[float]) -> list[object]:
    remaining = iter(values)
    args: list[object] = []
    n = 0
    if name in {"wilson_k", "wilson_ln_k", "wilson_pressure"}:
        args = [eos.Component(*(next(remaining) for _ in range(3)))]
    elif name.startswith("saturation_"):
        args = [int(next(remaining)), eos.Component(*(next(remaining) for _ in range(3)))]
    else:
        family = None if name.startswith("wilson_") else int(next(remaining))
        n = int(next(remaining))
        comps = tuple(eos.Component(*(next(remaining) for _ in range(3))) for _ in range(n))
        if family is None:
            args = [comps]
        else:
            kij = tuple(next(remaining) for _ in range(int(next(remaining))))
            args = [eos.Mixture(family, comps, kij)]
        args.append([next(remaining) for _ in range(n)])
        if name == "tangent_plane_distance":
            args.append([next(remaining) for _ in range(n)])
    args.extend(remaining)
    # All trailing buffers follow the scalar inputs in the Rust signatures.
    for param in FUNCTIONS[name][len(args) :]:
        args.append([0.0] * (12 * n if param == "work" else n))
    return args


@pytest.mark.parametrize(("precision", "name", "label", "values", "want"), _rows())
def test_core_bits(precision: str, name: str, label: str, values: list, want: list) -> None:
    """Given two valid inputs, when called, then each precision returns the Rust core bits."""
    args = _arguments(name, values)
    result = getattr(eos, name + ("_f32" if precision == "f32" else ""))(*args)
    params = dict(zip(FUNCTIONS[name], args, strict=True))
    if name == "pt_flash":
        got = [result.phase, result.v, result.z_liquid, result.z_vapor, result.iterations]
    elif name == "ln_phi":
        got = []
    else:
        got = list(result) if isinstance(result, tuple) else [result]
    outputs = {
        "ln_phi": ("out",),
        "stability_test": ("out",),
        "bubble_pressure": ("y",),
        "dew_pressure": ("x",),
        "wilson_flash": ("x", "y"),
        "pt_flash": ("x", "y"),
    }
    for param in outputs.get(name, ()):
        output = params[param]
        assert isinstance(output, list)
        got.extend(output)
    fmt = "<f" if precision == "f32" else "<d"
    assert [struct.pack(fmt, v) for v in got] == [struct.pack(fmt, v) for v in want], label


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["wilson_k", "stability_test", "pt_flash"])
def test_call_error(suffix: str, name: str) -> None:
    """Given invalid temperature, when called, then the C error and untouched buffers survive."""
    comp = eos.Component(190.0, 4e6, 0.1)
    output, other = [9.0], [8.0]
    args = (
        [comp, -1.0, 1e5]
        if name == "wilson_k"
        else [
            eos.Mixture(2, (comp,)),
            [1.0],
            -1.0,
            1e5,
            [],
            output,
        ]
    )
    if name == "pt_flash":
        args.append(other)
    position = 1 if name == "wilson_k" else 3
    with pytest.raises(eos.InvalidInputError) as caught:
        getattr(eos, name + suffix)(*args)
    error = caught.value
    assert (error.status, error.name, error.position) == (1 + 256 * (position + 1), "t", position)
    assert error.reason == "must be finite and greater than 0"
    assert (output, other) == ([9.0], [8.0])


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["wilson_flash", "pt_flash"])
def test_short_output(suffix: str, name: str) -> None:
    """Given unequal buffers, when called, then C rejects safely without output writes."""
    comps = (eos.Component(190.0, 4e6, 0.1), eos.Component(425.0, 3.8e6, 0.2))
    x, y, k = [9.0, 9.0], [8.0], [7.0, 7.0]
    args = [comps if name == "wilson_flash" else eos.Mixture(2, comps), [0.4, 0.6], 250.0, 3e6]
    args += [k if name == "wilson_flash" else [], x, y]
    with pytest.raises(eos.InvalidInputError):
        getattr(eos, name + suffix)(*args)
    assert (x, y, k) == ([9.0, 9.0], [8.0], [7.0, 7.0])
