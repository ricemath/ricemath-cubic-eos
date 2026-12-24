"""Call `pure_a` with a plain temperature and with a measured one, and compare the results."""

from typing import Any, cast

import pyrmathcubiceos as eos


class Reading:
    """A measured number: a value and its slope to each measured input."""

    def __init__(
        self, value: float, slopes: dict[str, float], std_dev: float | None = None
    ) -> None:
        """Store the value and the slopes; give `nominal` and `std_dev` to a measured input."""
        self.value, self.slopes = value, slopes
        if std_dev is not None:
            self.nominal, self.std_dev = value, std_dev

    def _mix(self, other: "Reading | float", sign: float) -> "Reading":
        """Add or subtract a reading or a plain number."""
        other = other if isinstance(other, Reading) else Reading(other, {})
        keys = {*self.slopes, *other.slopes}
        slopes = {k: self.slopes.get(k, 0.0) + sign * other.slopes.get(k, 0.0) for k in keys}
        return Reading(self.value + sign * other.value, slopes)

    def __add__(self, other: "Reading | float") -> "Reading":
        """Add a reading or a plain number."""
        return self._mix(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Reading | float") -> "Reading":
        """Subtract a reading or a plain number."""
        return self._mix(other, -1.0)

    def __rmul__(self, g: float) -> "Reading":
        """Scale the value and the slopes."""
        return Reading(g * self.value, {k: g * v for k, v in self.slopes.items()})


methane = eos.Component(190.564, 4.5992e6, 0.01142)
plain = eos.pure_a(eos.Family.PR, methane, 250)
t = Reading(250.0, {"t": 1.0}, std_dev=0.5)  # 250 K, standard deviation 0.5 K
measured: Any = eos.pure_a(eos.Family.PR, methane, cast(Any, t))

print(f"plain    {plain:.6g}")
print(f"nominal  {t.nominal:.6g}")
print(f"measured {measured.value:.6g}")
print(f"same bits {measured.value == plain}")
print(f"std_dev {abs(measured.slopes['t']) * t.std_dev:.6g}")
