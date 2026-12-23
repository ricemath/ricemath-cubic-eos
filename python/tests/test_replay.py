"""Replay of every fixture row of the Rust results file through the Python package.

The pytest step writes the `R` lines with `wasm/examples/fixture_results.rs` and passes the file
in `RICEMATH_CUBIC_EOS_RESULTS`. Each line has eight tab-separated fields: `R`, the type (`f64`
or `f32`), the function number, the row, the arguments and the results (16 hex digits of the
bits, comma-separated, `-` when empty), the status and the name of the argument of an error.
The helpers below are the line decoding and the compare of one call; other tests import them.
"""

import os
import struct
from dataclasses import dataclass
from pathlib import Path

import pyrmathcubiceos as eos
import pytest
from pyrmathcubiceos._functions import FUNCTIONS as ALL_FUNCTIONS

VARIABLE = "RICEMATH_CUBIC_EOS_RESULTS"
MAX_REPORTED = 10

# Functions that tests/test_alpha_ge.py replays from the files of tests/data;
# the results file has none.
OWN_TESTS = frozenset(
    {
        "alpha_derivs",
        "pure_a_derivs",
        "pressure_alpha",
        "z_alpha",
        "ln_phi_alpha",
        "mixture_pressure_alpha",
        "mixture_z_alpha",
        "mixture_ln_phi_alpha",
        "ge_params",
        "ge_ln_phi",
        "kij_value",
        "pt_flash_stable",
    },
)
FUNCTIONS = {k: v for k, v in ALL_FUNCTIONS.items() if k not in OWN_TESTS}

# Argument tokens, in the order of the Python parameters (the order of `FUNCTIONS`):
# F family code, I other code, R real, C component, S count then components, M mixture,
# L count only (sets the length), V vector of the length, W work buffer, Z output buffer.
# The result items: "r" the returned value (flattened), a number the buffer at that position.
SPEC: dict[str, tuple[str, tuple[str | int, ...]]] = {
    "omega_a": ("F", ("r",)),
    "omega_b": ("F", ("r",)),
    "m_factor": ("F R", ("r",)),
    "alpha": ("F R R", ("r",)),
    "pure_a": ("F C R", ("r",)),
    "pure_da_dt": ("F C R", ("r",)),
    "pure_b": ("F C", ("r",)),
    "mixture_params": ("M V R W", ("r",)),
    "mixture_d2a_dt2": ("M V R W", ("r",)),
    "rachford_rice": ("L V V", ("r",)),
    "phase_compositions": ("L V V R Z Z", (3, 4)),
    "residual_enthalpy": ("M V R R R W", ("r",)),
    "residual_entropy": ("M V R R R W", ("r",)),
    "residual_gibbs": ("M V R R R W", ("r",)),
    "z_roots": ("F R R", ("r",)),
    "z_phase": ("F R R I", ("r",)),
    "pressure": ("M V R R W", ("r",)),
    "translated_volume": ("L V V R", ("r",)),
    "ln_phi_shift": ("R R R", ("r",)),
    "wilson_k": ("C R R", ("r",)),
    "wilson_ln_k": ("C R R", ("r",)),
    "wilson_pressure": ("C R", ("r",)),
    "wilson_bubble_pressure": ("S V R", ("r",)),
    "wilson_dew_pressure": ("S V R", ("r",)),
    "wilson_bubble_temperature": ("S V R", ("r",)),
    "wilson_dew_temperature": ("S V R", ("r",)),
    "wilson_vapor_fraction": ("S V R R Z", ("r",)),
    "wilson_flash": ("S V R R Z Z Z", ("r", 5, 6)),
    "ln_phi": ("M V R R R W Z", (6,)),
    "tangent_plane_distance": ("M V V R R W", ("r",)),
    "stability_test": ("M V R R W Z", ("r", 5)),
    "saturation_pressure": ("F C R", ("r",)),
    "saturation_z": ("F C R", ("r",)),
    "saturation_temperature": ("F C R", ("r",)),
    "bubble_pressure": ("M V R W Z", ("r", 4)),
    "dew_pressure": ("M V R W Z", ("r", 4)),
    "pt_flash": ("M V R R W Z Z", ("r", 5, 6)),
}
# The Rust module lists every root slot; the package lists the roots found. The rest is zero.
ZERO_TAIL = frozenset({"z_roots"})


@dataclass(frozen=True)
class Line:
    """One decoded `R` line."""

    precision: str
    number: int
    name: str
    label: str
    args: list[float]
    want: list[int]
    status: int
    field: str


def results_path() -> Path:
    """Give the results file; fail (not skip) when the variable is unset."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"{VARIABLE} is not set: it names the fixture_results.tsv file", pytrace=False)
    return Path(value)


def decode_line(line: str) -> Line:
    """Decode one `R` line of the results file."""
    fields = line.split("\t")
    if len(fields) != 8 or fields[0] != "R" or fields[1] not in {"f64", "f32"}:
        message = f"not an R line: {line[:80]!r}"
        raise ValueError(message)
    _, precision, number, label, args, want, status, field = fields
    name = list(FUNCTIONS)[int(number)]
    got, bits = ([] if t == "-" else [int(v, 16) for v in t.split(",")] for t in (args, want))
    return Line(
        precision,
        int(number),
        name,
        label,
        [struct.unpack(">d", struct.pack(">Q", b))[0] for b in got],
        bits,
        int(status),
        field,
    )


def load_lines(path: Path | None = None) -> tuple[list[Line], int]:
    """All `R` lines of the file and the count of its `END` line."""
    lines: list[Line] = []
    end: int | None = None
    for text in (path or results_path()).read_text().splitlines():
        if text.startswith("END "):
            assert end is None, "two END lines"
            end = int(text[4:])
        elif text:
            assert end is None, "a line after END"
            lines.append(decode_line(text))
    assert end is not None, "no END line"
    return lines, end


def build_arguments(name: str, values: list[float]) -> list[object]:
    """Give the Python arguments of a function from the flat value list of the line."""
    remaining = iter(values)

    def take() -> float:
        try:
            return next(remaining)
        except StopIteration:
            message = f"{name}: too few values"
            raise ValueError(message) from None

    size = [0]

    def code() -> int:
        return int(take())

    def comps() -> tuple[eos.Component, ...]:
        size[0] = code()
        return tuple(eos.Component(take(), take(), take()) for _ in range(size[0]))

    readers = {
        "F": code,
        "I": code,
        "L": lambda: size.__setitem__(0, code()),
        "R": take,
        "C": lambda: eos.Component(take(), take(), take()),
        "S": comps,
        "M": lambda: eos.Mixture(code(), comps(), tuple(take() for _ in range(code()))),
        "V": lambda: [take() for _ in range(size[0])],
        "W": lambda: [0.0] * (12 * size[0]),
        "Z": lambda: [0.0] * size[0],
    }
    kinds = SPEC[name][0].split()
    read = [(kind, readers[kind]()) for kind in kinds]
    args: list[object] = [value for kind, value in read if kind != "L"]
    if next(remaining, None) is not None:
        message = f"{name}: too many values"
        raise ValueError(message)
    assert len(args) == len(FUNCTIONS[name]), name
    return args


def replay_line(line: Line) -> tuple[int, list[int], str]:
    """Call the package: the status, the result bits and the name of the error argument."""
    args = build_arguments(line.name, line.args)
    function = getattr(eos, line.name + ("_f32" if line.precision == "f32" else ""))
    try:
        returned = function(*args)
    except eos.CubicEosError as error:
        return error.status, [], error.name or "-"
    flat = {
        type(None): lambda _: [],
        eos.MixParams: lambda r: [r.a, r.b, r.da_dt],
        eos.Roots: lambda r: [float(r.count), *r.z],
        eos.Flash: lambda r: [r.phase, r.v, r.z_liquid, r.z_vapor, r.iterations],
        tuple: list,
    }
    got: list[float] = []
    for item in SPEC[line.name][1]:
        if item != "r":
            got.extend(args[item])  # type: ignore[arg-type,index]
        else:
            got.extend(flat.get(type(returned), lambda r: [r])(returned))
    got = [float(v) for v in got]
    return 0, [struct.unpack(">Q", struct.pack(">d", v))[0] for v in got], "-"


def compare_line(line: Line) -> str | None:
    """`None` when the package gives the bits, status and field of the line, else a message."""
    try:
        status, got, field = replay_line(line)
    except (ValueError, TypeError, OverflowError, eos.LibraryNotFoundError) as error:
        return f"{line.label} {line.name} {line.precision}: {error!r}"
    want = line.want
    if line.name in ZERO_TAIL and len(want) > len(got) and not any(want[len(got) :]):
        want = want[: len(got)]
    # The module and the C library count an argument position over different parameter lists,
    # so only the error kind and whether a position is set are compared, plus the name.
    shape = (status & 255, status >= 256)
    if (shape, got, field) == ((line.status & 255, line.status >= 256), want, line.field):
        return None
    hexed = ",".join(f"{b:016x}" for b in got) or "-"
    wanted = ",".join(f"{b:016x}" for b in line.want) or "-"
    return (
        f"{line.label} {line.precision} {line.name}: expected {line.status}/{wanted}/{line.field},"
        f" got {status}/{hexed}/{field}"
    )


def test_fixture_rows_replay() -> None:
    """Given the results file, when every line is replayed, then status, bits and field agree."""
    lines, _ = load_lines()
    differences = [m for m in map(compare_line, lines) if m is not None]
    shown = "\n".join(differences[:MAX_REPORTED])
    assert not differences, f"{len(differences)} of {len(lines)} lines differ; first:\n{shown}"


def test_every_function_covered() -> None:
    """Given the results file, when read, then each function has an entry and R equals END."""
    assert set(SPEC) == set(FUNCTIONS), "the table and the package functions differ"
    assert list(SPEC) == list(FUNCTIONS), "the table is not in the function number order"
    lines, end = load_lines()
    assert len(lines) == end, f"{len(lines)} R lines, END says {end}"
    seen = {(line.precision, line.name) for line in lines}
    missing = [(p, n) for p in ("f64", "f32") for n in SPEC if (p, n) not in seen]
    assert not missing, f"no line for {missing[:MAX_REPORTED]}"
