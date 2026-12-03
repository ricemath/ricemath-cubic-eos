"""Cubic equations of state through the C library, in SI units."""

from ricemath_cubic_eos._errors import (
    CubicEosError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ricemath_cubic_eos._functions import (
    LIB,
    PUBLIC,
    Component,
    Family,
    MixParams,
    Mixture,
    Phase,
    Roots,
)
from ricemath_cubic_eos._native import LibraryNotFoundError

globals().update(PUBLIC)
__version__ = LIB.rm_cubiceos_version().decode("ascii")
__all__ = [
    "Component",
    "CubicEosError",
    "Family",
    "InvalidInputError",
    "LibraryNotFoundError",
    "MixParams",
    "Mixture",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Phase",
    "Roots",
    "UnknownError",
]
__all__ += list(PUBLIC)
