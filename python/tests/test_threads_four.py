"""Four threads equal one thread bit for bit, and the import keeps the GIL off when it is off.

Both tests run on the ordinary build and on the free-threaded build.
"""

import subprocess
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
    if not hasattr(sys, "_is_gil_enabled"):
        pytest.skip("this Python has no sys._is_gil_enabled")
    code = (
        "import sys\n"
        "if sys._is_gil_enabled():\n"
        "    raise SystemExit(3)\n"
        "import pyrmathcubiceos\n"
        "raise SystemExit(4 if sys._is_gil_enabled() else 0)\n"
    )
    result = subprocess.run([sys.executable, "-X", "gil=0", "-c", code], check=False)
    if result.returncode == 3:
        pytest.skip("this Python build cannot turn the GIL off")
    assert result.returncode == 0, "the import turned the GIL on"
