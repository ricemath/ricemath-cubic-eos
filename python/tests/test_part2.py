"""Part 2 bindings preserve the Rust core results and C errors."""

import pytest
import ricemath_cubic_eos as eos


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_part2_exports(suffix: str) -> None:
    """Given the package, when loaded, then part 2 is public."""
    assert callable(getattr(eos, "wilson_flash" + suffix))
