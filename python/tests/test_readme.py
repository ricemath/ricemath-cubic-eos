"""The PyPI page: python/README.md and the package metadata."""

import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathcubiceos as eos

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
PYPROJECT = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")


def test_readme_example_prints_the_output_block() -> None:
    """Given the README, when its first Python block runs, then it prints the next text block."""
    found = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    assert found
    code, expected = found.groups()
    env = os.environ | {"PYTHONPATH": str(ROOT / "python"), "PYTHONDONTWRITEBYTECODE": "1"}
    done = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=True,
        env=env,
        timeout=30,
    )
    assert expected.strip()
    assert done.stdout == expected


def test_readme_sections_and_names() -> None:
    """Given the README, when read, then it has the sections in order and every public name."""
    assert README.startswith("# pyrmathcubiceos\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathcubiceos\n" in README
    names = [name for name in eos.__all__ if not name.endswith("_f32")]
    missing = [name for name in names if f"`{name}`" not in README]
    assert not missing, missing


def test_readme_links_are_absolute_and_text_is_public() -> None:
    """Given the README, when read, then each link is https and no internal text occurs."""
    links = re.findall(r"\]\(([^)]*)\)|<([^<>\s]+[/.][^<>\s]*)>|^\[[^\]]+\]:\s*(\S+)", README, re.M)
    targets = ["".join(groups) for groups in links]
    assert targets
    assert all(target.startswith("https://") for target in targets), targets
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README, text


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names README.md and the four project URLs."""
    assert '\nreadme = "README.md"\n' in PYPROJECT
    urls = PYPROJECT.split("[project.urls]\n")[1].split("\n[")[0]
    assert re.findall(r'^(\w+) = "https://', urls, re.MULTILINE) == [
        "Homepage",
        "Documentation",
        "Repository",
        "Issues",
    ]
    description = re.search(r'^description = "(.*)"$', PYPROJECT, re.MULTILINE)
    assert description
    assert len(description.group(1)) <= 120


def test_python_document_install_section() -> None:
    """Given docs/python.md, when read, then it tells how to install and build from source."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    install = text.split("\n## Install\n")[1].split("\n## ")[0]
    assert "pip install pyrmathcubiceos\n" in install
    assert "pip wheel" in install
    assert "not published" not in text
