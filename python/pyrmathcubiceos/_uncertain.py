"""Measured scalar inputs: the fallback of a failed numeric call, through the C `_propagate` form.

A measured object has numeric `nominal` and `std_dev` attributes (no import of any package). The
module is reached only after the numeric path rejects an argument.
"""

import ctypes
import dataclasses
import math
import typing
import warnings

from pyrmathcubiceos._errors import _CLASSES, CubicEosError
from pyrmathcubiceos._native import ErrorDetail

EXACT = frozenset({"family", "form", "f1", "f2", "f3", "phase"})
COMPONENT_FIELDS = ("tc", "pc", "omega")
# Output names of the functions that have more than one output (the others have one).
OUTPUTS: dict[str, tuple[str, ...]] = {
    "z_roots": ("z[0]", "z[1]", "z[2]"),
    "alpha_derivs": ("value", "d1", "d2"),
    "pure_a_derivs": ("value", "d1", "d2"),
    "ln_phi_alpha": ("ln_phi", "z"),
    "saturation_z": ("liquid", "vapor"),
}
# The in-scope functions: those with a C `_propagate` form.
SCOPE = frozenset(
    {
        "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b", "wilson_k", "wilson_ln_k",
        "wilson_pressure", "ln_phi_shift", "z_roots", "z_phase", "alpha_derivs",
        "pure_a_derivs", "pressure_alpha", "z_alpha", "ln_phi_alpha", "saturation_pressure",
        "saturation_z", "saturation_temperature",
    },
)  # fmt: skip


class NearLimitWarning(UserWarning):
    """An input is near a limit or a formula corner (note kind near_limit)."""


class UncertainTuple(tuple):
    """A tuple of uncertain results; `unavailable` maps an output name to its reason."""

    __slots__ = ()

    unavailable: typing.ClassVar[dict[str, str]]


def _uncertain_tuple(items: list[object], unavailable: dict[str, str]) -> UncertainTuple:
    """Return the items as an `UncertainTuple` whose `unavailable` mapping is `unavailable`."""
    kind = type("UncertainTuple", (UncertainTuple,), {"__slots__": (), "unavailable": unavailable})
    return kind(items)


class UncertainRoots(typing.NamedTuple):
    """The roots of `z_roots` with measured inputs; a missing root is None."""

    count: int  # pyright: ignore[reportIncompatibleMethodOverride]
    z: tuple[object, ...]
    unavailable: dict[str, str]


def is_measured(value: object) -> bool:
    """Tell whether an object has the `nominal` and `std_dev` attributes."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def has_measured(params: tuple[str, ...], arguments: dict[str, object]) -> bool:
    """Tell whether a scalar position (a component field too) holds a measured object."""
    return any(is_measured(obj) for _, obj in _flatten(params, arguments))


def _number(value: object, name: str, what: str) -> float:
    try:
        return float(typing.cast("typing.SupportsFloat", value))
    except (TypeError, ValueError):
        msg = f"{name}: {what} is not a number"
        raise TypeError(msg) from None


def _flatten(params: tuple[str, ...], arguments: dict[str, object]) -> list[tuple[str, object]]:
    """Return the measured positions in C order: (input name, caller's object)."""
    flat: list[tuple[str, object]] = []
    for param in params:
        if param in EXACT:
            continue
        if param == "comp":
            comp = arguments[param]
            flat += [(f, getattr(comp, f)) for f in COMPONENT_FIELDS]
        else:
            flat.append((param, arguments[param]))
    return flat


def _correlation(flat: list[tuple[str, object]], std: list[float]) -> list[float] | None:
    """Return the row-major matrix from the caller's `covariance` method, or None without one."""
    n = len(flat)
    if not any(callable(getattr(v, "covariance", None)) for _, v in flat):
        return None
    corr = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    for i in range(n):
        for j in range(n):
            vi, vj = flat[i][1], flat[j][1]
            cov = getattr(vi, "covariance", None)
            if i == j or not (is_measured(vi) and is_measured(vj)) or not callable(cov):
                continue
            if std[i] > 0.0 and std[j] > 0.0:
                corr[i * n + j] = _number(cov(vj), flat[i][0], "covariance") / (std[i] * std[j])
    return corr


def _invoke(cfunction: typing.Callable[..., int], c_args: list[object]) -> int:
    """Call the C function; one place for a test double to observe the arguments."""
    return cfunction(*c_args)


def guard_arrays(arguments: dict[str, object]) -> None:
    for name, value in arguments.items():
        if isinstance(value, (list, tuple)) and any(is_measured(v) for v in value):
            msg = f"{name}: a measured value is not accepted as an array element"
            raise TypeError(msg)


@dataclasses.dataclass(frozen=True)
class Call:
    """One call of a scoped function with measured arguments."""

    name: str
    suffix: str
    lib: ctypes.CDLL
    params: tuple[str, ...]
    arguments: dict[str, object]
    plain: typing.Callable[..., object]


def propagate(call: Call) -> object:
    """Run the function of `call` with measured arguments."""
    name, suffix, lib = call.name, call.suffix, call.lib
    params, arguments = call.params, call.arguments
    real = ctypes.c_float if suffix else ctypes.c_double
    flat = _flatten(params, arguments)
    n = len(flat)
    nominal: list[float] = []
    std: list[float] = []
    for field, obj in flat:
        if is_measured(obj):
            nominal.append(_number(obj.nominal, field, "nominal"))  # type: ignore[attr-defined]
            std.append(_number(obj.std_dev, field, "std_dev"))  # type: ignore[attr-defined]
        else:
            nominal.append(_number(obj, field, "value"))
            std.append(0.0)
    for (field, _), s in zip(flat, std, strict=True):
        if not math.isfinite(s) or s < 0.0:
            msg = f"{field}: std_dev must be finite and not negative"
            raise ValueError(msg)
    names = OUTPUTS.get(name, (name,))
    m = len(names)
    corr = _correlation(flat, std)
    out_value, out_std = (real * m)(), (real * m)()
    out_grad, out_note = (real * (m * n))(), (ctypes.c_int32 * m)()
    exact_args = [
        _number(arguments[p], p, "value") if p in {"f1", "f2", "f3"} else int(arguments[p])  # type: ignore[call-overload]
        for p in params
        if p in EXACT
    ]
    c_args: list[object] = [
        *exact_args,
        (real * n)(*nominal),
        (real * n)(*std),
        None if corr is None else (real * (n * n))(*corr),
        out_value,
        out_std,
        out_grad,
        out_note,
    ]
    detail = ErrorDetail()
    cfunction = getattr(lib, f"rm_cubiceos_{name}_propagate{suffix}")
    pointer = ctypes.POINTER(real)
    cfunction.argtypes = [
        *(real if p in {"f1", "f2", "f3"} else ctypes.c_int32 for p in params if p in EXACT),
        *(pointer,) * 3,
        *(pointer,) * 3,
        ctypes.POINTER(ctypes.c_int32),
        ctypes.POINTER(ErrorDetail),
    ]
    cfunction.restype = ctypes.c_int32
    code = _invoke(cfunction, [*c_args, ctypes.byref(detail)])
    if code:
        error = _CLASSES.get(code & 255, CubicEosError)(code, detail)
        if not error.name:
            error.name = ", ".join(names)
            error.args = (f"{error.kind_name}: {error.name}: {error.reason}",)
        raise error
    return _build(call, names, flat, nominal, (out_value, out_grad, out_note))


def _build(
    call: Call,
    names: tuple[str, ...],
    flat: list[tuple[str, object]],
    nominal: list[float],
    outputs: tuple[ctypes.Array, ctypes.Array, ctypes.Array],
) -> object:
    name, plain, arguments, params, lib = (
        call.name,
        call.plain,
        call.arguments,
        call.params,
        call.lib,
    )
    value, grad, note = outputs
    n, m = len(flat), len(names)
    count = m
    if name == "z_roots":
        exact = {p: arguments[p] for p in params if p in EXACT}
        count = typing.cast("typing.Any", plain(exact["family"], nominal[0], nominal[1])).count
    results: list[object] = []
    unavailable: dict[str, str] = {}
    text = lib.rm_cubiceos_note_text
    text.restype = ctypes.c_char_p
    for k in range(m):
        kind, position = note[k] & 255, (note[k] >> 8) - 1
        if kind == 2 or k >= count:
            if k < count:
                unavailable[names[k]] = (text(note[k]) or b"unavailable").decode()
                results.append(None)
            continue
        if kind == 1:
            field = flat[position][0] if 0 <= position < n else "input"
            warnings.warn(
                NearLimitWarning(f"near_limit: {name}: input {field} is near a limit or corner"),
                stacklevel=4,
            )
        terms = (
            grad[k * n + i] * (obj - obj.nominal)  # type: ignore[attr-defined]
            for i, (_, obj) in enumerate(flat)
            if is_measured(obj)
        )
        results.append(value[k] + sum(terms))
    if name == "z_roots":
        return UncertainRoots(count, tuple(results), unavailable)
    if m == 1:
        return results[0]
    return _uncertain_tuple(results, unavailable)
