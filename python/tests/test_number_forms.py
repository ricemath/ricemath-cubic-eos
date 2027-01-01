"""Type-directed scalar forms and preservation of the selected numeric backend."""

import csv
import dataclasses
import inspect
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path

import pyrmathcubiceos as eos
import pytest
from pyrmathcubiceos._number_forms_data import SPECS
from test_replay import SPEC, build_arguments, load_lines


def test_rounded_integer_rejects_loss() -> None:
    """Given 2^53+1, when a rounded form receives it, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        eos.alpha(eos.Family.PR, 0.0, 2**53 + 1)


def test_exact_result() -> None:
    """Given rational inputs, when an exact form runs, then it returns a Fraction."""
    result = eos.ln_phi_shift(Fraction(3, 100000), 300, 100000)
    assert isinstance(result, Fraction)
    assert result == -Fraction(3, 1) / (Fraction("8.31446261815324") * 300)


def test_bool_rejected() -> None:
    """Given a boolean real input, when called, then the binding refuses it."""
    with pytest.raises(TypeError):
        eos.alpha(eos.Family.PR, omega=False, tr=1.0)


def test_fraction_zero_denominator() -> None:
    """Given a zero denominator, when constructing an input, then Python refuses it."""
    with pytest.raises(ZeroDivisionError):
        eos.ln_phi_shift(Fraction(1, 0), 300, 100000)


def test_float32_dispatch() -> None:
    """Given only float32 real inputs, when called, then native f32 bits are returned."""
    np = pytest.importorskip("numpy")
    assert eos.alpha(eos.Family.PR, np.float32(0.2), np.float32(0.9)) == eos.alpha_f32(
        eos.Family.PR, np.float32(0.2), np.float32(0.9)
    )


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("m_factor", (eos.Family.PR, Fraction(0))),
        ("alpha", (eos.Family.PR, Fraction(1, 5), Fraction(1))),
        ("alpha_derivs", (0, Fraction(0), Fraction(0), Fraction(0), Fraction(190), Fraction(190))),
        ("z_roots", (eos.Family.PR, Fraction(0), Fraction(1, 8))),
        ("ln_phi_shift", (Fraction(3, 100000), Fraction(300), Fraction(100000))),
    ],
)
def test_indexed_scalar_examples(name: str, args: tuple) -> None:
    """Given each scalar example, when each supported form runs, then results agree."""
    params, real, _, ratio = SPECS[name]
    plain = tuple(float(x) if p in real else x for p, x in zip(params, args, strict=True))
    got = getattr(eos, name)(*args)
    want = inspect.unwrap(getattr(eos, name))(*plain)
    if ratio == "exact":
        assert isinstance(got, Fraction)
        assert float(got) == pytest.approx(want, rel=1e-15)
    else:
        assert got == want
    integer_args = tuple(
        int(x) if isinstance(x, Fraction) and x.denominator == 1 else x for x in args
    )
    assert getattr(eos, name)(*integer_args) == got
    np = pytest.importorskip("numpy")
    f32_args = tuple(np.float32(x) if p in real else x for p, x in zip(params, plain, strict=True))
    assert getattr(eos, name)(*f32_args) == getattr(eos, name + "_f32")(*f32_args)


def test_index_coverage() -> None:
    """Given every index form, when audited, then a binding or a specific reason exists."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "docs/python-number-form-coverage.md").read_text()
    with (root / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    for row in rows:
        name = row["function"]
        if name not in SPECS:
            assert f"| `{name}` | all |" in page
            continue
        assert callable(getattr(eos, name))
        if row["f32"] != "-":
            assert callable(getattr(eos, name + "_f32"))
        if row["ratio"] != "-" and SPECS[name][3] == "-":
            assert f"| `{name}` | ratio, integer |" in page


def test_mixed_float_uses_plain_backend() -> None:
    """Given mixed inputs, when called, then checked inputs use the original plain backend."""
    assert eos.alpha(eos.Family.PR, 0, 1.0) == 1.0
    assert isinstance(eos.ln_phi_shift(Fraction(0), 300.0, 100000), float)
    with pytest.raises(ValueError, match="represented exactly"):
        eos.alpha(eos.Family.PR, 0.2, Fraction(2**53 + 1))


def test_float32_range_rejected() -> None:
    """Given a finite input above f32 range, when an f32 call runs, then it fails."""
    with pytest.raises((eos.CubicEosError, OverflowError)):
        eos.alpha_f32(eos.Family.PR, 0.2, 1e40)


def test_no_numpy_import(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given numpy is not loaded, when plain inputs run, then numpy remains unloaded."""
    monkeypatch.delitem(sys.modules, "numpy", raising=False)
    assert eos.alpha(eos.Family.PR, 0.2, 1.0) == 1.0
    assert "numpy" not in sys.modules


def test_all_native_forms_dispatch_from_fixture_examples() -> None:
    """Given native fixture examples, when inputs are float32, then each plain name uses f32."""
    np = pytest.importorskip("numpy")
    lines, _ = load_lines()
    seen = set()
    for line in lines:
        if line.precision != "f32" or line.status or line.name in seen:
            continue
        seen.add(line.name)
        original = build_arguments(line.name, line.args)
        narrowed = [_narrow(value, np.float32) for value in original]
        got = getattr(eos, line.name)(*narrowed)
        expected = getattr(eos, line.name + "_f32")(*original)
        assert got == expected, line.name
        for field in SPEC[line.name][1]:
            if isinstance(field, int):
                assert narrowed[field] == original[field], (line.name, field)
    assert seen == set(SPEC)


def _narrow(value: object, convert: Callable) -> object:
    """Preserve records and codes while narrowing every real fixture input."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return dataclasses.replace(
            value,
            **{
                field.name: _narrow(getattr(value, field.name), convert)
                for field in dataclasses.fields(value)
            },
        )
    if isinstance(value, list):
        return [_narrow(item, convert) for item in value]
    if isinstance(value, tuple):
        return tuple(_narrow(item, convert) for item in value)
    return convert(value) if isinstance(value, float) else value
