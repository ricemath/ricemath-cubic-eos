"""Choose the layer behind the public names: the pyo3 module when it is complete, else ctypes."""

import importlib
import types

PYO3_MODULE = "pyrmathcubiceos._native_pyo3"
ERROR_NAMES = (
    "CubicEosError",
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)


def load_pyo3(name: str = PYO3_MODULE) -> types.ModuleType | None:
    """Import the compiled module; `None` when it cannot be imported."""
    try:
        return importlib.import_module(name)
    except ImportError:
        return None


def complete(module: object, names: tuple[str, ...]) -> bool:
    """Say whether the module has every public function name and every error class."""
    return all(hasattr(module, name) for name in (*names, *ERROR_NAMES))


def choose(
    module: types.ModuleType | None, names: tuple[str, ...]
) -> types.ModuleType | None:
    """Give the pyo3 module when it holds all names, else `None` (the ctypes layer is used).

    A partial module is not mixed with the ctypes layer: the two layers have their own error
    classes, so one `except CubicEosError` must catch the errors of every public function.
    """
    if module is not None and complete(module, names):
        return module
    return None
