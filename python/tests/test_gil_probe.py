"""The import of the package does not switch the global interpreter lock on or off."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import agrees

PROBE = Path(__file__).resolve().with_name("gil_probe.py")


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, the lock is the same before and after the import."""
    done = subprocess.run(
        [sys.executable, "gil_probe.py"],
        cwd=PROBE.parent,
        env=os.environ | {"PYTHONPATH": str(PROBE.parents[1])},
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    seen = json.loads(done.stdout.strip().splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert agrees((seen["before"], seen["after"]), free_threaded=free)
    if free:
        assert seen == {"before": False, "after": False}


def test_agrees_with_a_wrong_pair() -> None:
    """Given a pair that changed, or a lock on a free-threaded Python, the compare says no."""
    assert agrees((True, True), free_threaded=False)
    assert agrees((False, False), free_threaded=False)
    assert not agrees((False, True), free_threaded=False)
    assert not agrees((True, False), free_threaded=False)
    assert agrees((False, False), free_threaded=True)
    assert not agrees((True, True), free_threaded=True)
    assert not agrees((False, True), free_threaded=True)
