"""Malformed shapes and an end-to-end NoConvergence detail through the Python binding."""

import ctypes
from pathlib import Path

import pytest
import ricemath_cubic_eos as eos

CASES = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "cases.tsv"


def case(code: int) -> dict[str, list[float]]:
    """Return one generated case of tests/fixtures/cases.tsv."""
    out: dict[str, list[float]] = {}
    lines = [line for line in CASES.read_text().splitlines() if not line.startswith("#")]
    for line in lines[1:]:
        number, field, values = line.split("\t")
        if number == str(code):
            out[field] = [] if values == "-" else [float(v) for v in values.split(",")]
    return out


def mixture(code: int) -> tuple[eos.Mixture, list[float]]:
    """Return the PR mixture and the feed of a case."""
    c = case(code)
    comps = tuple(eos.Component(*v) for v in zip(c["tc"], c["pc"], c["omega"], strict=True))
    return eos.Mixture(2, comps), c["x"]


def test_no_convergence_detail() -> None:
    """Given the oscillating f32 trial of tests/stability.rs, when called, then NoConvergence."""
    mix, z = mixture(3)
    n = len(z)
    out = [7.0] * n
    with pytest.raises(eos.NoConvergenceError) as caught:
        eos.stability_test_f32(mix, z, 120.0, 9e6, [0.0] * (6 * n), out)
    error = caught.value
    assert (error.status, error.position, error.name) == (3, None, "")
    assert error.reason == "stability trial exceeded 500 steps"
    assert error.kind_name == "no_convergence"
    assert out == [7.0] * n


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_wrong_lengths(suffix: str) -> None:
    """Given a short feed or a short trial, when called, then invalid_input names the argument."""
    mix, z = mixture(3)
    n = len(z)
    with pytest.raises(eos.InvalidInputError) as caught:
        getattr(eos, "stability_test" + suffix)(mix, z[:-1], 300.0, 1e6, [0.0] * (6 * n), [7.0] * n)
    assert (caught.value.kind_name, caught.value.name) == ("invalid_input", "z")
    with pytest.raises(eos.InvalidInputError) as caught:
        getattr(eos, "tangent_plane_distance" + suffix)(mix, z, z[:-1], 300.0, 1e6, [0.0] * (6 * n))
    assert (caught.value.kind_name, caught.value.name) == ("invalid_input", "w")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("bad", ["300", None, [300.0]])
def test_wrong_type(suffix: str, bad: object) -> None:
    """Given a scalar of the wrong type, when called, then ctypes rejects the argument."""
    with pytest.raises(ctypes.ArgumentError):
        getattr(eos, "wilson_k" + suffix)(eos.Component(190.0, 4e6, 0.1), bad, 1e6)
