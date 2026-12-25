"""The PH and PS flash, the critical point and the phase envelope over the C library (ctypes)."""

import collections.abc
import ctypes
import typing
from dataclasses import dataclass

from pyrmathcubiceos import _functions
from pyrmathcubiceos._errors import check
from pyrmathcubiceos._native import ErrorDetail

_DETAIL = ctypes.POINTER(ErrorDetail)
_SIZE_P = ctypes.POINTER(ctypes.c_size_t)


@dataclass(frozen=True)
class EnergyFlash:
    """The temperature found, the flash and the liquid and vapor compositions."""

    t: float
    flash: _functions.Flash
    x: tuple[float, ...]
    y: tuple[float, ...]


@dataclass(frozen=True)
class CriticalPoint:
    """Critical temperature (K), pressure (Pa) and volume of one mole of feed (m^3/mol)."""

    t: float
    p: float
    v: float


@dataclass(frozen=True)
class EnvelopePoint:
    """Temperature, pressure, liquid Z and vapor Z of one point of an envelope."""

    t: float
    p: float
    z_liquid: float
    z_vapor: float


@dataclass(frozen=True)
class PhaseEnvelope:
    """The points, n incipient fractions per point (flat) and the indices of the maxima."""

    points: tuple[EnvelopePoint, ...]
    incipient: tuple[float, ...]
    max_temperature_index: int
    max_pressure_index: int


@dataclass(frozen=True)
class FullPhaseEnvelope:
    """A joined envelope: the points, the incipient fractions, the critical point and the maxima."""

    points: tuple[EnvelopePoint, ...]
    incipient: tuple[float, ...]
    critical_index: int
    critical: CriticalPoint
    max_temperature: EnvelopePoint
    max_pressure: EnvelopePoint


def _array(types: dict[str, typing.Any], values: collections.abc.Sequence[float]) -> ctypes.Array:
    return (types["real"] * len(values))(*values)


def _points(raw: ctypes.Array, count: int) -> tuple[EnvelopePoint, ...]:
    return tuple(EnvelopePoint(*raw[4 * i : 4 * i + 4]) for i in range(count))


def _prototype(name: str, suffix: str, kinds: str) -> typing.Any:  # noqa: ANN401
    types = _functions.TYPES[suffix]
    table = {
        "m": types["in_mixture"],
        "r": types["in_real"],
        "o": types["out_real"],
        "n": types["size"],
        "f": types["real"],
        "i": ctypes.c_int32,
        "s": _SIZE_P,
        "F": types["out_flash"],
    }
    function = getattr(_functions.LIB, f"rm_cubiceos_{name}{suffix}")
    function.argtypes = [table[k] for k in kinds] + [_DETAIL]
    function.restype = ctypes.c_int32
    return function


def _call(function: typing.Any, args: list[object]) -> None:  # noqa: ANN401
    detail = ErrorDetail()
    check(function(*args, ctypes.byref(detail)), detail)


def _make_flash(name: str, suffix: str) -> collections.abc.Callable[..., EnergyFlash]:
    function = _prototype(name, suffix, "mrnrnrnffffoonoFo"[:0] + "mrnrnrnffffoonooF")
    types = _functions.TYPES[suffix]

    def flash(
        mix: _functions.Mixture,
        z: collections.abc.Sequence[float],
        coefficients: collections.abc.Sequence[float],
        reference: collections.abc.Sequence[float],
        p: float,
        target: float,
        t_min: float,
        t_max: float,
    ) -> EnergyFlash:
        keep: list[object] = []
        x, y, t = _array(types, [0.0] * len(z)), _array(types, [0.0] * len(z)), types["real"]()
        out = types["Flash"]()
        _call(
            function,
            [
                ctypes.byref(_functions._mixture(mix, types, keep)),  # noqa: SLF001
                _array(types, z),
                len(z),
                _array(types, coefficients),
                len(coefficients),
                _array(types, reference),
                len(reference),
                p,
                target,
                t_min,
                t_max,
                x,
                y,
                len(z),
                ctypes.byref(t),
                ctypes.byref(out),
            ],
        )
        result = _functions.Flash(out.v, out.z_liquid, out.z_vapor, out.phase, out.iterations)
        return EnergyFlash(t.value, result, tuple(x), tuple(y))

    return flash


def _make_critical(name: str, suffix: str, guess: bool) -> collections.abc.Callable[..., CriticalPoint]:
    function = _prototype(name, suffix, "mrnffo" if guess else "mrno")
    types = _functions.TYPES[suffix]

    def critical(mix: _functions.Mixture, z: collections.abc.Sequence[float], *guesses: float) -> CriticalPoint:
        keep: list[object] = []
        out = _array(types, [0.0] * 3)
        mixture = ctypes.byref(_functions._mixture(mix, types, keep))  # noqa: SLF001
        _call(function, [mixture, _array(types, z), len(z), *guesses, out])
        return CriticalPoint(*out)

    return critical


def _envelope(
    function: typing.Any,  # noqa: ANN401
    types: dict[str, typing.Any],
    mix: _functions.Mixture,
    z: collections.abc.Sequence[float],
    before: list[object],
    total: int,
    extra: int,
) -> tuple[ctypes.Array, ctypes.Array, ctypes.Array, ctypes.Array | None]:
    """Run an envelope export; `before` is the list of arguments between z and the buffers."""
    keep: list[object] = []
    raw = _array(types, [0.0] * (4 * total))
    inc = _array(types, [0.0] * (len(z) * total))
    sizes = (ctypes.c_size_t * (2 + extra))()
    values = _array(types, [0.0] * 11) if extra == 0 else None
    args = [ctypes.byref(_functions._mixture(mix, types, keep)), _array(types, z), len(z), *before]  # noqa: SLF001
    args += [raw, len(raw), inc, len(inc), sizes]
    if extra == 0:
        args.append(values)
    _call(function, args)
    return raw, inc, sizes, values


def _make_envelope(name: str, suffix: str) -> collections.abc.Callable[..., object]:
    types = _functions.TYPES[suffix]
    with_options = name == "phase_envelope_with_options"
    full = name == "full_phase_envelope"
    kinds = {
        "phase_envelope": "mrnforonos",
        "phase_envelope_with_options": "mrnfifnoronos",
        "full_phase_envelope": "mrnffnoronosfo"[:-2] + "ors",
    }
    kind = {"phase_envelope": "mrnforonos", "phase_envelope_with_options": "mrnfiffnorons"}
    del kinds, kind
    shape = {
        "phase_envelope": "mrnfnrnrns"[:0] + "mrnfororns",
        "phase_envelope_with_options": "mrnfiffnnorons"[:0] + "mrnfiffnorons"[:0] + "mrnfiffnoronos"[:0],
    }
    del shape
    return _make_envelope_impl(name, suffix, types, with_options, full)


def _make_envelope_impl(
    name: str,
    suffix: str,
    types: dict[str, typing.Any],
    with_options: bool,
    full: bool,
) -> collections.abc.Callable[..., object]:
    raise NotImplementedError
