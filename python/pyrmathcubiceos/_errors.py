"""Errors that mirror the status code and the detail struct of the C library."""

from pyrmathcubiceos._native import ErrorDetail

KIND_NAMES = {
    1: "invalid_input",
    2: "no_value",
    3: "no_convergence",
    4: "null_pointer",
    5: "panic",
    6: "unknown_error",
    7: "bad_std_dev",
    8: "bad_correlation",
    9: "unavailable",
}
_MASK = {1: "expected", 2: "found", 4: "index", 8: "expected_value", 16: "found_value"}


class CubicEosError(Exception):
    """A C call returned a status other than 0."""

    status: int
    kind: int = 0
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Keep the status and the fields of `detail` that the call set."""
        self.status = status
        self.kind = status & 255
        self.kind_name = KIND_NAMES.get(self.kind, "unknown")
        self.name = detail.field.decode("utf-8", "replace")
        self.reason = detail.reason.decode("utf-8", "replace")
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in _MASK.items():
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(CubicEosError, ValueError):
    """An argument is not valid (kind 1)."""


class NoValueError(CubicEosError, ArithmeticError):
    """The inputs have no result (kind 2)."""


class NoConvergenceError(CubicEosError, ArithmeticError):
    """An iteration did not converge (kind 3)."""


class NullPointerError(CubicEosError, ValueError):
    """A pointer argument was null (kind 4)."""


class PanicError(CubicEosError, RuntimeError):
    """The library had an internal error (kind 5)."""


class UnknownError(CubicEosError, RuntimeError):
    """The library reported an unknown error (kind 6)."""


_CLASSES = {
    1: InvalidInputError,
    2: NoValueError,
    3: NoConvergenceError,
    4: NullPointerError,
    5: PanicError,
    6: UnknownError,
    7: InvalidInputError,
    8: InvalidInputError,
    9: NoValueError,
}


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the error class of a non-zero status."""
    if code:
        raise _CLASSES.get(code & 255, CubicEosError)(code, detail)
