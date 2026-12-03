"""Calls from eight threads equal the serial calls bit for bit.

The C library has no state, each call makes its own detail struct, and ctypes releases the
global interpreter lock during a foreign call, so the calls really overlap.
"""

from concurrent.futures import ThreadPoolExecutor

import ricemath_cubic_eos as eos
from test_replay import Line, build_arguments, load_lines

REPEATS = 4
WORKERS = 8


def run(line: Line) -> tuple[object, ...]:
    """Call the function of a line on fresh buffers; give the value or the error identity."""
    args = build_arguments(line.name, line.args)
    function = getattr(eos, line.name + ("_f32" if line.precision == "f32" else ""))
    try:
        value = function(*args)
    except eos.CubicEosError as error:
        return ("error", type(error), error.status, error.name)
    buffers = [list(a) for a in args if isinstance(a, list)]
    return ("ok", repr(value), repr(buffers))


def test_threads_equal_serial() -> None:
    """Given 8 threads running every line 4 times, then each result equals the serial run."""
    lines, _ = load_lines()
    serial = [run(line) for line in lines]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        batches = [pool.map(run, lines) for _ in range(REPEATS)]
        results = [list(batch) for batch in batches]
    for result in results:
        assert len(result) == len(serial)
        mismatches = [
            line.label for line, a, b in zip(lines, result, serial, strict=True) if a != b
        ]
        assert not mismatches, f"{len(mismatches)} differ; first: {mismatches[:5]}"
