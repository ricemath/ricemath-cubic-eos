"""The public functions: one table, one factory, a few value types."""

import ctypes
import enum
import inspect
from collections.abc import Callable
from dataclasses import dataclass
from typing import Any

from ricemath_cubic_eos._errors import check
from ricemath_cubic_eos._native import PROTOTYPES, STRUCTS, ErrorDetail, load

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
}
# The C functions `residual_*` and `pressure` keep their own scratch: their Python `work`
# argument is accepted for the Rust signature and not used.


_OUT_TYPES = {"out_real": "real", "out_mix_params": "MixParams", "out_roots": "Roots"}


def _component(comp: Component, types: dict[str, Any]) -> ctypes.Structure:
    return types["Component"](comp.tc, comp.pc, comp.omega)


def _mixture(mix: Mixture, types: dict[str, Any], keep: list[object]) -> ctypes.Structure:
    real = types["real"]
    comps = (types["Component"] * len(mix.comps))(*(_component(c, types) for c in mix.comps))
    kij = (real * len(mix.kij))(*mix.kij)
    keep += [comps, kij]
    return types["Mixture"](comps, len(comps), kij if mix.kij else None, len(kij), int(mix.family))


def _result(kind: str, out: ctypes.Structure | ctypes.c_double | ctypes.c_float) -> object:
    if kind == "out_real":
        return out.value
    if kind == "out_mix_params":
        return MixParams(out.a, out.b, out.da_dt)
    return Roots(out.count, tuple(out.z[: out.count]))


def _make(name: str, params: tuple[str, ...], suffix: str) -> Callable[..., object]:
    kinds = PROTOTYPES[name].split()
    types = STRUCTS[suffix]
    cfunction = getattr(LIB, f"rm_cubiceos_{name}{suffix}")
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )

    def call(*args: object, **kwargs: object) -> object:
        arguments = signature.bind(*args, **kwargs).arguments
        values = iter([arguments[p] for p in params])
        keep: list[object] = []
        buffers: list[tuple[list[float], object]] = []
        c_args: list[object] = []
        out, length = None, 0
        for position, kind in enumerate(kinds):
            if kind == "size":
                c_args.append(length)
            elif position == len(kinds) - 1 and kind.startswith("out"):
                out = types[_OUT_TYPES[kind]]()
                c_args.append(ctypes.byref(out))
            else:
                value = next(values)
                if kind in {"in_real", "out_real"}:
                    length = (
                        min(len(arguments["x"]), len(arguments["y"]))
                        if name == "phase_compositions" and kind == "out_real"
                        else len(value)
                    )
                    array = (types["real"] * len(value))(*value)
                    buffers += [(value, array)] if kind == "out_real" else []
                    c_args.append(array)
                elif kind == "in_component":
                    c_args.append(ctypes.byref(_component(value, types)))
                elif kind == "in_mixture":
                    c_args.append(ctypes.byref(_mixture(value, types, keep)))
                else:
                    c_args.append(value if kind == "real" else int(value))
        detail = ErrorDetail()
        check(cfunction(*c_args, ctypes.byref(detail)), detail)
        for target, array in buffers:
            target[:] = array
        return None if out is None else _result(kinds[-1], out)

    call.__name__ = call.__qualname__ = name + suffix
    call.__doc__ = f"Call `rm_cubiceos_{name}{suffix}`; raise `CubicEosError` on a C error."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


PUBLIC: dict[str, Callable[..., object]] = {
    name + suffix: _make(name, params, suffix)
    for name, params in FUNCTIONS.items()
    for suffix in ("", "_f32")
}
