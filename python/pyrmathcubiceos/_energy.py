"""The PH and PS flash, the critical point and the phase envelope over the C library (ctypes)."""

import collections.abc
import ctypes
import inspect
import typing
from dataclasses import dataclass

from pyrmathcubiceos import _functions
from pyrmathcubiceos._errors import check
from pyrmathcubiceos._native import ErrorDetail

_DETAIL = ctypes.POINTER(ErrorDetail)
_SIZE_P = ctypes.POINTER(ctypes.c_size_t)
Function = collections.abc.Callable[..., int]
MixtureLike = _functions.Mixture
Reals = collections.abc.Sequence[float]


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


def _prototype(name: str, suffix: str, shape: str) -> Function:
    """Set the argument types of one export; `shape` has one letter per argument before detail."""
    t = _functions.TYPES[suffix]
    letters = {
        "M": t["in_mixture"],
        "R": t["in_real"],
        "F": t["real"],
        "N": ctypes.c_size_t,
        "I": ctypes.c_int32,
        "S": _SIZE_P,
        "L": t["out_flash"],
    }
    function = getattr(_functions.LIB, f"rm_cubiceos_{name}{suffix}")
    function.argtypes = [letters[k] for k in shape] + [_DETAIL]
    function.restype = ctypes.c_int32
    return function


def _call(function: Function, args: list[object]) -> None:
    detail = ErrorDetail()
    check(function(*args, ctypes.byref(detail)), detail)


def _mixture(mix: MixtureLike, types: dict[str, Function], keep: list[object]) -> object:
    return ctypes.byref(_functions.to_c_mixture(mix, types, keep))


def _make_flash(name: str, suffix: str) -> collections.abc.Callable[..., EnergyFlash]:
    function = _prototype(name, suffix, "MRNRNRNFFFFRRNRL")
    types = _functions.TYPES[suffix]

    def flash(
        mix: MixtureLike,
        z: Reals,
        coefficients: Reals,
        reference: Reals,
        *scalars: float,
    ) -> EnergyFlash:
        p, target, t_min, t_max = scalars
        keep: list[object] = []
        x, y, t = _array(types, [0.0] * len(z)), _array(types, [0.0] * len(z)), _array(types, [0.0])
        out = types["Flash"]()
        args = [_mixture(mix, types, keep), _array(types, z), len(z)]
        args += [_array(types, coefficients), len(coefficients), _array(types, reference)]
        args += [len(reference), p, target, t_min, t_max, x, y, len(z), t, ctypes.byref(out)]
        _call(function, args)
        result = _functions.Flash(out.v, out.z_liquid, out.z_vapor, out.phase, out.iterations)
        return EnergyFlash(t[0], result, tuple(x), tuple(y))

    return flash


def _make_critical(name: str, suffix: str) -> collections.abc.Callable[..., CriticalPoint]:
    guess = name == "critical_point_from"
    function = _prototype(name, suffix, "MRNFFR" if guess else "MRNR")
    types = _functions.TYPES[suffix]

    def critical(mix: MixtureLike, z: Reals, *guesses: float) -> CriticalPoint:
        keep: list[object] = []
        out = _array(types, [0.0] * 3)
        _call(function, [_mixture(mix, types, keep), _array(types, z), len(z), *guesses, out])
        return CriticalPoint(*out)

    return critical


def _run_envelope(
    function: Function,
    types: dict[str, typing.Any],
    arguments: tuple[MixtureLike, Reals, list[object], int, int],
) -> tuple[ctypes.Array, ctypes.Array, ctypes.Array, ctypes.Array]:
    """Call an envelope export with room for `total` points; `middle` goes after z."""
    mix, z, middle, total, extra = arguments
    keep: list[object] = []
    raw = _array(types, [0.0] * (4 * total))
    inc = _array(types, [0.0] * (len(z) * total))
    sizes = (ctypes.c_size_t * (3 - extra))()
    values = _array(types, [0.0] * 11)
    args = [_mixture(mix, types, keep), _array(types, z), len(z), *middle]
    args += [raw, len(raw), inc, len(inc), sizes]
    if extra:
        args.append(values)
    _call(function, args)
    return raw, inc, sizes, values


def _make_phase_envelope(name: str, suffix: str) -> collections.abc.Callable[..., PhaseEnvelope]:
    types = _functions.TYPES[suffix]
    options = name == "phase_envelope_with_options"
    function = _prototype(name, suffix, "MRNFIFNRNRNS" if options else "MRNFRNRNS")

    def envelope(mix: MixtureLike, z: Reals, t: float, *rest: float) -> PhaseEnvelope:
        points = int(rest[-1])
        middle: list[object] = [t, int(rest[0]), rest[1], points] if options else [t]
        raw, inc, sizes, _ = _run_envelope(function, types, (mix, z, middle, points, 0))
        written = sizes[0]
        return PhaseEnvelope(
            _points(raw, written), tuple(inc[: len(z) * written]), sizes[1], sizes[2]
        )

    return envelope


def _make_full(name: str, suffix: str) -> collections.abc.Callable[..., FullPhaseEnvelope]:
    types = _functions.TYPES[suffix]
    function = _prototype(name, suffix, "MRNFFNRNRNSR")

    def envelope(
        mix: MixtureLike, z: Reals, t: float, step: float, npoints: int
    ) -> FullPhaseEnvelope:
        total = 2 * npoints + 1
        middle: list[object] = [t, step, npoints]
        raw, inc, sizes, v = _run_envelope(function, types, (mix, z, middle, total, 1))
        written = sizes[0]
        return FullPhaseEnvelope(
            _points(raw, written),
            tuple(inc[: len(z) * written]),
            sizes[1],
            CriticalPoint(v[0], v[1], v[2]),
            EnvelopePoint(*v[3:7]),
            EnvelopePoint(*v[7:11]),
        )

    return envelope


NAMES: dict[str, tuple[str, ...]] = {
    "ph_flash": ("mix", "z", "coefficients", "reference", "p", "target", "t_min", "t_max"),
    "ps_flash": ("mix", "z", "coefficients", "reference", "p", "target", "t_min", "t_max"),
    "critical_point": ("mix", "z"),
    "critical_point_from": ("mix", "z", "t_guess", "v_guess"),
    "phase_envelope": ("mix", "z", "t", "points"),
    "phase_envelope_with_options": ("mix", "z", "t", "branch", "step", "points"),
    "full_phase_envelope": ("mix", "z", "t", "step", "npoints"),
}


def _named(
    name: str, suffix: str, implementation: collections.abc.Callable[..., object]
) -> collections.abc.Callable[..., object]:
    """Give the function its parameter names, so that keyword calls and `inspect` work."""
    signature = inspect.Signature(
        [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in NAMES[name]]
    )

    def call(*args: object, **kwargs: object) -> object:
        return implementation(*signature.bind(*args, **kwargs).arguments.values())

    metadata = {
        "__name__": name + suffix,
        "__qualname__": name + suffix,
        "__doc__": f"Call `rm_cubiceos_{name}{suffix}`; raise `CubicEosError` on a C error.",
        "__signature__": signature,
    }
    for attribute, value in metadata.items():
        setattr(call, attribute, value)
    return call


def build() -> dict[str, collections.abc.Callable[..., object]]:
    """Make the public functions of both precisions, by name."""
    makers = {
        "ph_flash": _make_flash,
        "ps_flash": _make_flash,
        "critical_point": _make_critical,
        "critical_point_from": _make_critical,
        "phase_envelope": _make_phase_envelope,
        "phase_envelope_with_options": _make_phase_envelope,
        "full_phase_envelope": _make_full,
    }
    return {
        name + suffix: _named(name, suffix, make(name, suffix))
        for suffix in ("", "_f32")
        for name, make in makers.items()
    }
