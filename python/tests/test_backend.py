"""The layer switch of `pyrmathcubiceos/__init__.py`: pyo3 when complete, else the ctypes layer."""

import importlib
import inspect
import sys
import types

import pyrmathcubiceos as eos
import pytest
from pyrmathcubiceos import _backend, _errors
from pyrmathcubiceos._functions import PUBLIC
from pyrmathcubiceos._number_forms import _install

NAMES = tuple(PUBLIC)


def fake_module(names: tuple[str, ...]) -> types.ModuleType:
    """Make a module object that holds the given names and the error classes."""
    module = types.ModuleType("fake_native_pyo3")
    for name in (*names, *_backend.ERROR_NAMES):
        setattr(module, name, object())
    return module


def test_complete_module_is_chosen() -> None:
    """Given a module with every public name, when chosen, then that module is used."""
    module = fake_module(NAMES)
    assert _backend.choose(module, NAMES) is module


def test_partial_module_is_not_chosen() -> None:
    """Given a module without one public name, when chosen, then the ctypes layer is used."""
    assert _backend.choose(fake_module(NAMES[1:]), NAMES) is None


def test_missing_module_is_not_chosen() -> None:
    """Given no module, when chosen, then the ctypes layer is used."""
    assert _backend.choose(None, NAMES) is None
    assert _backend.load_pyo3("pyrmathcubiceos._no_such_module") is None


def test_fallback_to_ctypes_has_same_public_names(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given `_native_pyo3` cannot be imported, when the package is imported, then ctypes is used.

    The public names are the same as those of the package imported normally.
    """
    before = sorted(eos.__all__)
    monkeypatch.setitem(sys.modules, _backend.PYO3_MODULE, None)
    reloaded = importlib.reload(eos)
    try:
        assert reloaded.BACKEND == "ctypes"
        assert sorted(reloaded.__all__) == before
        assert reloaded.CubicEosError is _errors.CubicEosError
        for name in NAMES:
            assert inspect.unwrap(getattr(reloaded, name)) is PUBLIC[name], name
    finally:
        monkeypatch.undo()
        importlib.reload(eos)


def test_every_public_name_is_bound() -> None:
    """Given the package, when its `__all__` is read, then each name is bound."""
    missing = [name for name in eos.__all__ if not hasattr(eos, name)]
    assert not missing, missing
    assert eos.BACKEND in {"ctypes", _backend.PYO3_MODULE}


def test_number_dispatch_preserves_selected_backend() -> None:
    """Given a selected backend, when float inputs run, then that backend does the work."""
    calls = []

    def backend(family: int, omega: float, tr: float) -> float:
        """Record invocation of a distinct backend implementation."""
        calls.append((family, omega, tr))
        return 1.25

    selected = _install({"alpha": backend, "alpha_f32": backend}, _errors)
    assert inspect.unwrap(selected["alpha"]) is backend
    assert selected["alpha"](2, 0.2, 0.9) == 1.25
    assert calls == [(2, 0.2, 0.9)]
