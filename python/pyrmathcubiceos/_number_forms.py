"""Select native precision and checked rational inputs without importing numpy."""

import ctypes
import dataclasses
import functools
import inspect
import math
import sys
import types
from collections.abc import Callable
from fractions import Fraction
from typing import Any

from pyrmathcubiceos._errors import CubicEosError, check
from pyrmathcubiceos._functions import LIB, Roots
from pyrmathcubiceos._native import STRUCTS, ErrorDetail
from pyrmathcubiceos._number_forms_data import SPECS


class _Ratio(ctypes.Structure):
    """The signed 64-bit numerator and denominator of the C ABI."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> bool:
    """Recognize the actual loaded numpy type without importing that package."""
    module = sys.modules.get("numpy")
    return module is not None and isinstance(value, module.float32)


def _leaves(value: object) -> list[object]:
    """Inspect numeric inputs, including existing component and mixture records."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return [
            x
            for f in dataclasses.fields(value)
            if f.name != "family"
            for x in _leaves(getattr(value, f.name))
        ]
    if isinstance(value, (tuple, list)):
        return [x for v in value for x in _leaves(v)]
    return [value]


def _checked_float(value: int | Fraction) -> float:
    """Refuse an integer whose value would change during binary64 conversion."""
    result = float(value)
    if not math.isfinite(result) or (
        (value.denominator == 1 if isinstance(value, Fraction) else True) and int(result) != value
    ):
        message = "the integer cannot be represented exactly as float"
        raise ValueError(message)
    return result


def _ratio_arg(value: int | Fraction, *, exact: bool) -> _Ratio:
    """Check C storage limits before constructing a rational argument."""
    fraction = Fraction(value)
    if not exact:
        _checked_float(fraction)
    if not -(2**63) <= fraction.numerator < 2**63 or not 0 < fraction.denominator < 2**63:
        message = "the ratio does not fit in the C int64 representation"
        raise OverflowError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


def _ratio_call(
    name: str,
    params: tuple[str, ...],
    real: tuple[str, ...],
    values: dict[str, Any],
    *,
    exact: bool,
) -> object:
    """Call the generated C ratio entry point, preserving exact output when available."""
    args = [_ratio_arg(values[p], exact=exact) if p in real else values[p] for p in params]
    types = [_Ratio if p in real else ctypes.c_int32 for p in params]
    if exact:
        output = _Ratio()
    elif name == "z_roots":
        output = STRUCTS[""]["Roots"]()
    elif name == "alpha_derivs":
        output = (ctypes.c_double * 3)()
    else:
        output = ctypes.c_double()
    function = getattr(LIB, f"rm_cubiceos_{name}_ratio")
    pointer = (
        ctypes.cast(ctypes.pointer(output), ctypes.POINTER(ctypes.c_double))
        if name == "alpha_derivs"
        else ctypes.pointer(output)
    )
    function.argtypes = [*types, type(pointer), ctypes.POINTER(ErrorDetail)]
    function.restype = ctypes.c_int32
    detail = ErrorDetail()
    check(function(*args, pointer, ctypes.byref(detail)), detail)
    if isinstance(output, _Ratio):
        return Fraction(output.num, output.den)
    if isinstance(output, ctypes.c_double):
        return output.value
    if isinstance(output, ctypes.Array):
        return tuple(output)
    return Roots(output.count, tuple(output.z)[: output.count])


def _wrap(
    name: str, implementations: dict[str, Any], layer: types.ModuleType, *, suffix: str = ""
) -> Callable[..., object]:
    """Build one dispatcher while keeping the original signature and numeric backend."""
    plain = implementations[name + suffix]
    _, real, has_f32, ratio = SPECS[name]
    has_f32, ratio = (False, "-") if suffix else (has_f32, ratio)
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        leaves = [x for p in real if p not in {"work", "out"} for x in _leaves(bound.arguments[p])]
        if any(isinstance(x, bool) for x in leaves):
            message = "bool is not a real numeric input"
            raise TypeError(message)
        if leaves and has_f32 and all(_is_float32(x) for x in leaves):
            return implementations[name + "_f32"](*args, **kwargs)
        exact_inputs = [x for x in leaves if isinstance(x, (int, Fraction))]
        if not exact_inputs:
            return plain(*args, **kwargs)
        scalar = all(
            not isinstance(bound.arguments[p], (list, tuple))
            and not dataclasses.is_dataclass(bound.arguments[p])
            for p in real
        )
        if scalar and ratio != "-" and all(isinstance(x, (int, Fraction)) for x in leaves):
            return _call_ratio(name, bound.arguments, layer, exact=ratio == "exact")
        for value in exact_inputs:
            _checked_float(value)
        if scalar:
            for p in real:
                value = bound.arguments[p]
                if isinstance(value, (int, Fraction)):
                    bound.arguments[p] = _checked_float(value)
        return plain(*bound.args, **bound.kwargs)

    return dispatch


def _call_ratio(
    name: str,
    values: dict[str, Any],
    layer: types.ModuleType,
    *,
    exact: bool,
) -> object:
    """Keep error classes and detail fields consistent with the selected backend."""
    params, real, _, _ = SPECS[name]
    try:
        return _ratio_call(name, params, real, values, exact=exact)
    except CubicEosError as error:
        kind = getattr(layer, type(error).__name__)
        if kind is type(error):
            raise
        converted = kind(str(error))
        converted.__dict__.update(error.__dict__)
        raise converted from error


def _install(implementations: dict[str, Any], layer: types.ModuleType) -> dict[str, Any]:
    """Wrap indexed names only; existing explicit f32 names keep their bindings."""
    return {
        name + suffix: _wrap(name, implementations, layer, suffix=suffix)
        for name in SPECS
        for suffix in ("", "_f32")
        if name + suffix in implementations
    }
