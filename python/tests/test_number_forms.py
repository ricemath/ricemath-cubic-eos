"""Type-directed scalar forms and preservation of the selected numeric backend."""

from fractions import Fraction

import pyrmathcubiceos as eos
import pytest


def test_rounded_integer_rejects_loss() -> None:
    """Given 2^53+1, when a rounded form receives it, then conversion fails."""
    with pytest.raises((ValueError, OverflowError)):
        eos.alpha(eos.Family.PR, 0.0, 2**53 + 1)


def test_exact_result() -> None:
    """Given rational inputs, when an exact form runs, then it returns a Fraction."""
    result = eos.ln_phi_shift(Fraction(3, 100000), 300, 100000)
    assert isinstance(result, Fraction)
    assert result == -Fraction(3, 1) / (Fraction("8.31446261815324") * 300)


def test_bool_rejected() -> None:
    """Given a boolean real input, when called, then the binding refuses it."""
    with pytest.raises(TypeError):
        eos.alpha(eos.Family.PR, omega=False, tr=1.0)


def test_fraction_zero_denominator() -> None:
    """Given a zero denominator, when constructing an input, then Python refuses it."""
    with pytest.raises(ZeroDivisionError):
        eos.ln_phi_shift(Fraction(1, 0), 300, 100000)


def test_float32_dispatch() -> None:
    """Given only float32 real inputs, when called, then native f32 bits are returned."""
    np = pytest.importorskip("numpy")
    assert eos.alpha(eos.Family.PR, np.float32(0.2), np.float32(0.9)) == eos.alpha_f32(
        eos.Family.PR, np.float32(0.2), np.float32(0.9)
    )
