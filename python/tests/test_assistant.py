"""Given the installed package, the assistant data is there and equals the repository file."""

import json
from importlib import resources
from pathlib import Path


SOURCE = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_given_the_package_when_opened_then_assistant_json_has_the_functions() -> None:
    """Given the package, when assistant.json is opened, then it lists the public functions."""
    text = resources.files("pyrmathcubiceos").joinpath("assistant.json").read_text("utf-8")
    names = {e["function"] for e in json.loads(text)["functions"]}
    assert {"pt_flash", "rachford_rice", "saturation_pressure"} <= names


def test_given_the_repository_when_compared_then_the_copy_is_equal() -> None:
    """Given the repository, when the copy is compared, then it equals docs/assistant."""
    copy = resources.files("pyrmathcubiceos").joinpath("assistant.json").read_bytes()
    assert SOURCE.read_bytes() == copy
