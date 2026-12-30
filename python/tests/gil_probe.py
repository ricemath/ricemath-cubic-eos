"""Print the state of the global interpreter lock before and after the import of the package.

Run it in a fresh process: `python gil_probe.py`. It prints one JSON line {"before": B, "after": A}.
A Python without the function `sys._is_gil_enabled` always has the lock.
"""

import importlib
import json
import sys


def enabled() -> bool:
    """Tell whether the global interpreter lock is on now."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def agrees(seen: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Tell whether the import left the lock as it was; a free-threaded Python has none at all."""
    before, after = seen
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again, print both."""
    before = enabled()
    importlib.import_module("pyrmathcubiceos")
    print(json.dumps({"before": before, "after": enabled()}))


if __name__ == "__main__":
    main()
