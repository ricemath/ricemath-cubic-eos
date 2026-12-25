"""Load the C library and mirror its structs and prototypes with ctypes."""

import ctypes
import importlib.util
import os
import sys
from pathlib import Path
from typing import Any, cast

ENV = "RICEMATH_CUBIC_EOS_LIB"
ROOT = Path(__file__).resolve().parents[2]

# Every C function in the export order of capi/src/lib.rs: the C argument kinds, outputs last.
# The detail pointer follows the last kind of each of these functions.
PROTOTYPES: dict[str, str] = {
    "ln_phi": "in_mixture in_real size real real real out_real size",
    "residual_enthalpy": "in_mixture in_real size real real real out_real",
    "residual_entropy": "in_mixture in_real size real real real out_real",
    "residual_gibbs": "in_mixture in_real size real real real out_real",
    "pressure": "in_mixture in_real size real real out_real",
    "phase_compositions": "in_real size in_real size real out_real out_real size",
    "tangent_plane_distance": "in_mixture in_real size in_real size real real out_real",
    "stability_test": "in_mixture in_real size real real out_real size out_real",
    "pt_flash": "in_mixture in_real size real real out_real out_real size out_flash",
    "mixture_check": "in_mixture",
    "mixture_params": "in_mixture in_real size real out_real size out_mix_params",
    "reduced": "in_mix_params real real out_reduced",
    "z_roots": "code real real out_roots",
    "z_phase": "code real real code out_real",
    "rachford_rice": "in_real size in_real size out_real",
    "omega_a": "code out_real",
    "omega_b": "code out_real",
    "m_factor": "code real out_real",
    "alpha": "code real real out_real",
    "pure_a": "code in_component real out_real",
    "pure_da_dt": "code in_component real out_real",
    "pure_b": "code in_component out_real",
    "wilson_k": "in_component real real out_real",
    "wilson_ln_k": "in_component real real out_real",
    "wilson_pressure": "in_component real out_real",
    "translated_volume": "in_real size in_real size real out_real",
    "ln_phi_shift": "real real real out_real",
    "mixture_d2a_dt2": "in_mixture in_real size real out_real size out_real",
}
# Functions with no detail argument: name -> (argument types, result type).
FIXED = {
    "rm_cubiceos_error_kind": ((ctypes.c_int32,), ctypes.c_int32),
    "rm_cubiceos_error_kind_name": ((ctypes.c_int32,), ctypes.c_char_p),
    "rm_cubiceos_version": ((), ctypes.c_char_p),
}


# The files that `load` opened (the C library or the pyo3 module file), the last one at the end.
LOADED_FROM: list[Path] = []


class LibraryNotFoundError(OSError):
    """The C library is at none of the four places that `load` looks."""


class ErrorDetail(ctypes.Structure):
    """Mirror of `rm_cubiceos_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _structs(real: type) -> dict[str, type]:
    """Make the result and input structs of one precision."""

    class Component(ctypes.Structure):
        _fields_ = (("tc", real), ("pc", real), ("omega", real))

    class Mixture(ctypes.Structure):
        _fields_ = (
            ("comps", ctypes.POINTER(Component)),
            ("comps_len", ctypes.c_size_t),
            ("kij", ctypes.POINTER(real)),
            ("kij_len", ctypes.c_size_t),
            ("family", ctypes.c_int32),
        )

    class MixParams(ctypes.Structure):
        _fields_ = (("a", real), ("b", real), ("da_dt", real))

    class Reduced(ctypes.Structure):
        _fields_ = (("a", real), ("b", real))

    class Roots(ctypes.Structure):
        _fields_ = (("count", ctypes.c_size_t), ("z", cast("Any", real) * 3))

    class Flash(ctypes.Structure):
        _fields_ = (
            ("v", real),
            ("z_liquid", real),
            ("z_vapor", real),
            ("phase", ctypes.c_int32),
            ("iterations", ctypes.c_uint32),
        )

    pointers = {
        "in_real": ctypes.POINTER(real),
        "out_real": ctypes.POINTER(real),
        "in_component": ctypes.POINTER(Component),
        "in_mixture": ctypes.POINTER(Mixture),
        "in_mix_params": ctypes.POINTER(MixParams),
        "out_mix_params": ctypes.POINTER(MixParams),
        "out_reduced": ctypes.POINTER(Reduced),
        "out_roots": ctypes.POINTER(Roots),
        "out_flash": ctypes.POINTER(Flash),
    }
    return {
        "real": real,
        "code": ctypes.c_int32,
        "size": ctypes.c_size_t,
        **pointers,
        "Component": Component,
        "Mixture": Mixture,
        "MixParams": MixParams,
        "Roots": Roots,
    }


STRUCTS = {"": _structs(ctypes.c_double), "_f32": _structs(ctypes.c_float)}


def _module_file() -> Path | None:
    """Give the file of the pyo3 module (it holds the C functions); no import of it."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or spec.origin is None:
        return None
    return Path(spec.origin)


def load() -> ctypes.CDLL:
    """Find, open and prototype the library."""
    suffix = {"win32": ".dll", "darwin": ".dylib"}.get(sys.platform, ".so")
    prefix = "" if sys.platform == "win32" else "lib"
    name = f"{prefix}ricemath_cubic_eos_capi{suffix}"
    bundled = Path(__file__).resolve().parent / "_lib" / name
    default = ROOT / "target" / "release" / name
    given = os.environ.get(ENV)
    path = Path(given) if given else bundled if bundled.is_file() else default
    module_file = _module_file()
    if not path.is_file() and module_file is not None:
        path = module_file
    if not path.is_file():
        msg = (
            f"C library not found: {ENV}={given!r}, wheel {bundled}, default {default}, "
            f"pyo3 module file {module_file}"
        )
        raise LibraryNotFoundError(msg)
    lib = ctypes.CDLL(str(path.resolve()))
    LOADED_FROM.append(path.resolve())
    detail = ctypes.POINTER(ErrorDetail)
    for name, kinds in PROTOTYPES.items():
        for suffix_, types in STRUCTS.items():
            function = getattr(lib, f"rm_cubiceos_{name}{suffix_}")
            function.argtypes = [types[kind] for kind in kinds.split()] + [detail]
            function.restype = ctypes.c_int32
    for name, (argtypes, restype) in FIXED.items():
        function = getattr(lib, name)
        function.argtypes = list(argtypes)
        function.restype = restype
    return lib
