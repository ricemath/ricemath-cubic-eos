"""The public functions: one table, one factory, a few value types."""

import collections.abc
import ctypes
import enum
import inspect
import typing
from dataclasses import dataclass

from pyrmathcubiceos import _uncertain
from pyrmathcubiceos._errors import check
from pyrmathcubiceos._native import PROTOTYPES, STRUCTS, ErrorDetail, load

LIB = load()


class Family(enum.IntEnum):
    """Cubic equation of state family codes of the C library."""

    VAN_DER_WAALS = 0
    SRK = 1
    PR = 2
    PR78 = 3


class Phase(enum.IntEnum):
    """Phase selection codes of the C library."""

    LIQUID = 0
    VAPOR = 1
    STABLE = 2


@dataclass(frozen=True)
class Component:
    """Critical temperature (K), critical pressure (Pa) and acentric factor."""

    tc: float
    pc: float
    omega: float


@dataclass(frozen=True)
class Mixture:
    """A family, its components and the row-major `kij` table (empty for all zeros)."""

    family: int
    comps: tuple[Component, ...]
    kij: tuple[float, ...] = ()


@dataclass(frozen=True)
class MixParams:
    """Mixture a, b and da/dT."""

    a: float
    b: float
    da_dt: float


@dataclass(frozen=True)
class Flash:
    """Vapor fraction, both compressibility factors, the flash code and the iteration count."""

    v: float
    z_liquid: float
    z_vapor: float
    phase: int
    iterations: int


@dataclass(frozen=True)
class Roots:
    """The real roots greater than B, in ascending order."""

    count: int
    z: tuple[float, ...]


# Public name -> Python parameter names, in C order (sizes and the last output are not listed).
FUNCTIONS: dict[str, tuple[str, ...]] = {
    "omega_a": ("family",),
    "omega_b": ("family",),
    "m_factor": ("family", "omega"),
    "alpha": ("family", "omega", "tr"),
    "pure_a": ("family", "comp", "t"),
    "pure_da_dt": ("family", "comp", "t"),
    "pure_b": ("family", "comp"),
    "mixture_params": ("mix", "x", "t", "work"),
    "mixture_d2a_dt2": ("mix", "x", "t", "work"),
    "rachford_rice": ("z", "k"),
    "phase_compositions": ("z", "k", "v", "x", "y"),
    "residual_enthalpy": ("mix", "x", "t", "p", "z", "work"),
    "residual_entropy": ("mix", "x", "t", "p", "z", "work"),
    "residual_gibbs": ("mix", "x", "t", "p", "z", "work"),
    "z_roots": ("family", "a", "b"),
    "z_phase": ("family", "a", "b", "phase"),
    "pressure": ("mix", "x", "t", "v", "work"),
    "translated_volume": ("x", "c", "v"),
    "ln_phi_shift": ("c", "t", "p"),
    "wilson_k": ("comp", "t", "p"),
    "wilson_ln_k": ("comp", "t", "p"),
    "wilson_pressure": ("comp", "t"),
    "wilson_bubble_pressure": ("comps", "x", "t"),
    "wilson_dew_pressure": ("comps", "y", "t"),
    "wilson_bubble_temperature": ("comps", "x", "p"),
    "wilson_dew_temperature": ("comps", "y", "p"),
    "wilson_vapor_fraction": ("comps", "z", "t", "p", "k"),
    "wilson_flash": ("comps", "z", "t", "p", "k", "x", "y"),
    "ln_phi": ("mix", "x", "t", "p", "z", "work", "out"),
    "tangent_plane_distance": ("mix", "z", "w", "t", "p", "work"),
    "stability_test": ("mix", "z", "t", "p", "work", "out"),
    "saturation_pressure": ("family", "comp", "t"),
    "saturation_z": ("family", "comp", "t"),
    "saturation_temperature": ("family", "comp", "p"),
    "bubble_pressure": ("mix", "x", "t", "work", "y"),
    "dew_pressure": ("mix", "y", "t", "work", "x"),
    "pt_flash": ("mix", "z", "t", "p", "work", "x", "y"),
    "alpha_derivs": ("form", "f1", "f2", "f3", "tc", "t"),
    "pure_a_derivs": ("family", "form", "f1", "f2", "f3", "comp", "t"),
    "pressure_alpha": ("family", "form", "f1", "f2", "f3", "comp", "t", "v"),
    "z_alpha": ("family", "form", "f1", "f2", "f3", "comp", "t", "p", "phase"),
    "ln_phi_alpha": ("family", "form", "f1", "f2", "f3", "comp", "t", "p", "phase"),
    "mixture_pressure_alpha": ("mix", "forms", "x", "t", "v"),
    "mixture_z_alpha": ("mix", "forms", "x", "t", "p", "phase"),
    "mixture_ln_phi_alpha": ("mix", "forms", "x", "t", "p", "phase"),
    "ge_params": (
        "method",
        "family",
        "comps",
        "ka",
        "kb",
        "kc",
        "x",
        "t",
        "ge",
        "ln_gamma",
    ),
    "ge_ln_phi": (
        "method",
        "family",
        "comps",
        "ka",
        "kb",
        "kc",
        "x",
        "t",
        "p",
        "phase",
        "ge",
        "ln_gamma",
    ),
    "kij_value": ("n", "ka", "kb", "kc", "i", "j", "t"),
    "pt_flash_stable": ("mix", "z", "t", "p", "work", "x", "y"),
}
# The C functions `residual_*`, `pressure` and the part 2 mixture functions keep their own
# scratch: their Python `work` argument is accepted for the Rust signature and not used.
UNUSED_WORK = frozenset(
    {
        "residual_enthalpy",
        "residual_entropy",
        "residual_gibbs",
        "pressure",
        "ln_phi",
        "tangent_plane_distance",
        "stability_test",
        "bubble_pressure",
        "dew_pressure",
        "pt_flash",
        "pt_flash_stable",
    },
)
# Arrays that share one C length argument: the C library takes the shortest of them.
SHARED_LENGTH = {
    "phase_compositions": ("x", "y"),
    "wilson_flash": ("k", "x", "y"),
    "pt_flash": ("x", "y"),
    "pt_flash_stable": ("x", "y"),
}
# The part 2 functions that `PROTOTYPES` of the loader does not list (kinds, outputs last).
EXTRA_PROTOTYPES: dict[str, str] = {
    "wilson_bubble_pressure": "in_components size in_real size real out_real",
    "wilson_dew_pressure": "in_components size in_real size real out_real",
    "wilson_bubble_temperature": "in_components size in_real size real out_real",
    "wilson_dew_temperature": "in_components size in_real size real out_real",
    "wilson_vapor_fraction": "in_components size in_real size real real out_real size out_real",
    "wilson_flash": (
        "in_components size in_real size real real out_real out_real out_real size out_real"
    ),
    "saturation_pressure": "code in_component real out_real",
    "saturation_z": "code in_component real out_pair",
    "saturation_temperature": "code in_component real out_real",
    "bubble_pressure": "in_mixture in_real size real out_real size out_real",
    "dew_pressure": "in_mixture in_real size real out_real size out_real",
    "alpha_derivs": "code real real real real real out_triple",
    "pure_a_derivs": "code code real real real in_component real out_triple",
    "pressure_alpha": "code code real real real in_component real real out_real",
    "z_alpha": "code code real real real in_component real real code out_real",
    "ln_phi_alpha": "code code real real real in_component real real code out_pair",
    "mixture_pressure_alpha": "in_mixture in_real size in_real size real real out_real",
    "mixture_z_alpha": "in_mixture in_real size in_real size real real code out_real",
    "mixture_ln_phi_alpha": "in_mixture in_real size in_real size real real code out_n1 size",
    "ge_params": (
        "code code in_components size in_real in_real in_real size in_real size"
        " real real in_real size out_pair"
    ),
    "ge_ln_phi": (
        "code code in_components size in_real in_real in_real size in_real size"
        " real real code real in_real size out_n size"
    ),
    "kij_value": "usize in_real in_real in_real size usize usize real out_real",
    "pt_flash_stable": "in_mixture in_real size real real out_real out_real size out_flash",
}
ALL_PROTOTYPES = PROTOTYPES | EXTRA_PROTOTYPES

# The per-precision types of the loader, plus the kinds of part 2.
TYPES: dict[str, dict[str, typing.Any]] = {
    suffix: types
    | {
        "Flash": types["out_flash"]._type_,
        "in_components": ctypes.POINTER(types["Component"]),
        "out_pair": ctypes.POINTER(types["real"]),
        "out_triple": ctypes.POINTER(types["real"]),
        "out_n": ctypes.POINTER(types["real"]),
        "out_n1": ctypes.POINTER(types["real"]),
        "usize": types["size"],
    }
    for suffix, types in STRUCTS.items()
}
_DETAIL = ctypes.POINTER(ErrorDetail)
for _suffix, _types in TYPES.items():
    for _name, _kinds in EXTRA_PROTOTYPES.items():
        _function = getattr(LIB, f"rm_cubiceos_{_name}{_suffix}")
        _function.argtypes = [_types[_kind] for _kind in _kinds.split()] + [_DETAIL]
        _function.restype = ctypes.c_int32

# Output arrays: kind -> (count, count is added to the last input length).
ARRAY_OUT = {
    "out_pair": (2, False),
    "out_triple": (3, False),
    "out_n": (0, True),
    "out_n1": (1, True),
}
_OUT_TYPES = {
    "out_real": "real",
    "out_mix_params": "MixParams",
    "out_roots": "Roots",
    "out_flash": "Flash",
}


def _component(comp: Component, types: dict[str, typing.Any]) -> ctypes.Structure:
    return types["Component"](comp.tc, comp.pc, comp.omega)


def _mixture(mix: Mixture, types: dict[str, typing.Any], keep: list[object]) -> ctypes.Structure:
    real = types["real"]
    comps = (types["Component"] * len(mix.comps))(*(_component(c, types) for c in mix.comps))
    kij = (real * len(mix.kij))(*mix.kij)
    keep += [comps, kij]
    return types["Mixture"](comps, len(comps), kij if mix.kij else None, len(kij), mix.family)


def _result(
    kind: str, out: ctypes.Structure | ctypes.Array | ctypes.c_double | ctypes.c_float
) -> object:
    if isinstance(out, (ctypes.c_double, ctypes.c_float)):
        return out.value
    if isinstance(out, ctypes.Array):
        return tuple(out)
    if kind == "out_flash":
        return Flash(out.v, out.z_liquid, out.z_vapor, out.phase, out.iterations)
    if kind == "out_mix_params":
        return MixParams(out.a, out.b, out.da_dt)
    return Roots(out.count, tuple(out.z[: out.count]))


def _argument(kind: str, value: object, types: dict[str, typing.Any], keep: list[object]) -> object:
    if kind in {"in_real", "out_real"}:
        values = typing.cast("collections.abc.Sequence[float]", value)
        return (types["real"] * len(values))(*values)
    if kind == "in_components":
        comps = typing.cast("collections.abc.Sequence[Component]", value)
        return (types["Component"] * len(comps))(*(_component(c, types) for c in comps))
    if kind == "in_component":
        return ctypes.byref(_component(typing.cast("Component", value), types))
    if kind == "in_mixture":
        return ctypes.byref(_mixture(typing.cast("Mixture", value), types, keep))
    return value if kind == "real" else int(typing.cast("typing.SupportsInt", value))


def _make(name: str, params: tuple[str, ...], suffix: str) -> collections.abc.Callable[..., object]:
    kinds = ALL_PROTOTYPES[name].split()
    types = TYPES[suffix]
    cfunction = getattr(LIB, f"rm_cubiceos_{name}{suffix}")
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )

    def plain(*args: object, **kwargs: object) -> object:
        arguments = signature.bind(*args, **kwargs).arguments
        values = iter([arguments[p] for p in params if p != "work" or name not in UNUSED_WORK])
        keep: list[object] = []
        buffers: list[tuple[list[float], ctypes.Array]] = []
        c_args: list[object] = []
        out, length = None, 0
        for position, kind in enumerate(kinds):
            if kind == "size":
                c_args.append(length)
            elif kind in ARRAY_OUT:
                out = (
                    types["real"]
                    * (length + ARRAY_OUT[kind][0] if ARRAY_OUT[kind][1] else ARRAY_OUT[kind][0])
                )()
                length = len(out)
                c_args.append(out)
            elif position == len(kinds) - 1 and kind.startswith("out"):
                out = types[_OUT_TYPES[kind]]()
                c_args.append(ctypes.byref(out))
            else:
                value = next(values)
                c_value = _argument(kind, value, types, keep)
                c_args.append(c_value)
                if kind in {"in_real", "out_real", "in_components"}:
                    length = (
                        min(len(arguments[p]) for p in SHARED_LENGTH[name])
                        if name in SHARED_LENGTH and kind == "out_real"
                        else len(value)
                    )
                if kind == "out_real":
                    buffers.append((value, typing.cast("ctypes.Array", c_value)))
        detail = ErrorDetail()
        check(cfunction(*c_args, ctypes.byref(detail)), detail)
        for target, array in buffers:
            target[:] = array
        last = next((k for k in kinds if k in ARRAY_OUT), kinds[-1])
        return None if out is None else _result(last, out)

    return _wrap(name, suffix, params, signature, plain)


def _wrap(
    name: str,
    suffix: str,
    params: tuple[str, ...],
    signature: inspect.Signature,
    plain: collections.abc.Callable[..., object],
) -> collections.abc.Callable[..., object]:
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except (TypeError, ctypes.ArgumentError) as error:
            # Only a rejected numeric argument reaches the measured path.
            try:
                arguments = signature.bind(*args, **kwargs).arguments.copy()
            except TypeError:
                raise error from None
            _uncertain.guard_arrays(arguments)
            if name not in _uncertain.SCOPE or not _uncertain.has_measured(params, arguments):
                raise
            return _uncertain.propagate(
                _uncertain.Call(name, suffix, LIB, params, arguments, plain)
            )

    # Introspection metadata for inspect and help(); one update keeps names out of the body.
    metadata = {
        "__name__": name + suffix,
        "__qualname__": name + suffix,
        "__doc__": f"Call `rm_cubiceos_{name}{suffix}`; raise `CubicEosError` on a C error.",
        "__signature__": signature,
    }
    for attribute, value in metadata.items():
        setattr(call, attribute, value)
    return call


PUBLIC: dict[str, collections.abc.Callable[..., object]] = {
    name + suffix: _make(name, params, suffix)
    for name, params in FUNCTIONS.items()
    for suffix in ("", "_f32")
}

# The energy flash, critical point and envelope functions have their own module; it needs the
# names above, so it is imported last.
from pyrmathcubiceos import _energy  # noqa: E402

PUBLIC.update(_energy.build())
