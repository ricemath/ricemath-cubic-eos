"""Four threads equal one thread bit for bit, and the import keeps the GIL off when it is off.

Both tests run on the ordinary build and on the free-threaded build.
"""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import load_lines
from test_threads import run

WORKERS = 4


def test_four_threads_equal_serial() -> None:
    """Given 4 threads running the replay rows, then each result has the bits of one thread."""
    lines, _ = load_lines()
    serial = [run(line) for line in lines]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        chunks = [lines[i::WORKERS] for i in range(WORKERS)]
        parts = list(pool.map(lambda chunk: [run(line) for line in chunk], chunks))
    for index, part in enumerate(parts):
        assert part == serial[index::WORKERS], f"thread {index} differs from the serial run"


def test_import_keeps_gil_off() -> None:
    """Given the GIL is off before the import, then it is still off after it."""
    gil_enabled = getattr(sys, "_is_gil_enabled", None)
    if gil_enabled is None:
        pytest.skip("this Python has no sys._is_gil_enabled")
    if gil_enabled():
        pytest.skip("the GIL is on before the import")
    sys.modules.pop("pyrmathcubiceos._native_pyo3", None)
    importlib.import_module("pyrmathcubiceos._native_pyo3")
    assert not gil_enabled(), "the import turned the GIL on"
