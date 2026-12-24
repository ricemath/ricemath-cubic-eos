"""Plain and measured scalar coverage of the four functions that the reference table lacks.

Argument: the repository root. Prints `OK <function>` for `m_factor`, `alpha`, `pure_a` and
`pure_da_dt`: the nominal result has the plain bits and the slope matches a central difference.
"""

import importlib
import sys
from typing import Any, cast

sys.path.insert(0, sys.argv[1] + "/python")
eos = importlib.import_module("pyrmathcubiceos")


class Reading:
    """A linear measured number: a value and its slope to the one measured input."""

    def __init__(self, value: float, slope: float, std_dev: float | None = None) -> None:
        """Store the value, the slope and the optional measured attributes."""
        self.value, self.slope = value, slope
        if std_dev is not None:
            self.nominal, self.std_dev = value, std_dev

    def __add__(self, other: "Reading | float") -> "Reading":
        """Add a reading or a plain number."""
        if isinstance(other, Reading):
            return Reading(self.value + other.value, self.slope + other.slope)
        return Reading(self.value + other, self.slope)

    __radd__ = __add__

    def __sub__(self, other: float) -> "Reading":
        """Subtract a plain number: the slope stays."""
        return Reading(self.value - other, self.slope)

    def __rmul__(self, g: float) -> "Reading":
        """Scale the value and the slope."""
        return Reading(g * self.value, g * self.slope)


COMP = eos.Component(190.564, 4599200.0, 0.01142)
CASES = {
    "m_factor": (lambda x: (2, x), 0.2),
    "alpha": (lambda x: (2, 0.2, x), 0.7),
    "pure_a": (lambda x: (2, COMP, x), 250.0),
    "pure_da_dt": (lambda x: (2, COMP, x), 250.0),
}


def main() -> None:
    """Check each case and print its OK line."""
    for name, (args, x0) in CASES.items():
        function = getattr(eos, name)
        plain = function(*args(x0))
        reading = Reading(x0, 1.0, std_dev=0.01 * x0)
        measured = function(*args(cast("Any", reading)))
        assert measured.value == plain, name
        assert reading.nominal == x0, name
        h = 1e-6 * x0
        diff = (function(*args(x0 + h)) - function(*args(x0 - h))) / (2 * h)
        assert abs(measured.slope - diff) <= 1e-5 * abs(diff) + 1e-14, (
            name,
            measured.slope,
            diff,
        )
        print(f"OK {name}")


main()
