"""The PyPI page: python/README.md and the package metadata."""

import re
import runpy
import textwrap
from pathlib import Path

import pyrmathcubiceos as eos
import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
PYPROJECT = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
FUNCTIONS = [name for name in eos.__all__ if name.islower() and not name.endswith("_f32")]
PAIR = re.compile(
    r"^( *)```python\n(.*?)^\1```\n.*?^\1```text\n(.*?)^\1```$", re.DOTALL | re.MULTILINE
)


def test_every_page_example_prints_the_output_block(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given the README, when each Python block runs, then it prints the text block after it."""
    found = PAIR.findall(README)
    assert len(found) >= len(FUNCTIONS) + 3, len(found)
    for number, (_indent, code, expected) in enumerate(found):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(textwrap.dedent(code), encoding="utf-8")
        runpy.run_path(str(script))
        assert expected.strip(), number
        assert capsys.readouterr().out == textwrap.dedent(expected), code


def test_readme_sections_in_order() -> None:
    """Given the README, when read, then it has the sections in the planned order."""
    assert README.startswith("# pyrmathcubiceos\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Measured inputs",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathcubiceos\n" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_each_function_has_its_own_complete_section() -> None:
    """Given the public functions, when the README is read, then each has all parts."""
    headings = re.findall(r"^### `(\w+)`$", README, re.MULTILINE)
    assert sorted(headings) == sorted(FUNCTIONS)
    parts = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
    bodies = re.split(r"^### `\w+`$", README, flags=re.MULTILINE)[1:]
    for name, raw in zip(headings, bodies, strict=True):
        body = raw.split("\n## ")[0]
        for part in parts:
            assert f"- **{part}:**" in body, (name, part)
        assert f"`{name}_f32`" in body, name
        assert f"def {name}(" in body, name
        assert f"[`{name}`](#{name})" in README, name


def test_readme_links_are_absolute_and_text_is_public() -> None:
    """Given the README, when read, then each link is absolute or in-page, with no internal text."""
    links = re.findall(
        r"\]\(([^)]*)\)|<([^<>\s]+[/.][^<>\s]*)>|^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE
    )
    targets = ["".join(groups) for groups in links]
    assert targets
    assert all(t.startswith(("https://", "#")) for t in targets), targets
    for text in ("factory-progress", "dev-0", "path/to/", "ctypes", "pyo3"):
        assert text not in README, text


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names README.md, the project URLs and keywords."""
    assert '\nreadme = "README.md"\n' in PYPROJECT
    urls = PYPROJECT.split("[project.urls]\n")[1].split("\n[")[0]
    assert re.findall(r'^(\w+) = "https://', urls, re.MULTILINE) == [
        "Homepage",
        "Documentation",
        "Repository",
        "Issues",
        "Install",
        "Wheels",
        "Changelog",
    ]
    base = "https://github.com/ricemath/ricemath-cubic-eos"
    assert f'Repository = "{base}"' in urls
    assert f'Issues = "{base}/issues"' in urls
    description = re.search(r'^description = "(.*)"$', PYPROJECT, re.MULTILINE)
    assert description
    assert len(description.group(1)) <= 120
    assert "\nkeywords = [" in PYPROJECT
    assert "License ::" not in PYPROJECT


def test_python_document_install_section() -> None:
    """Given docs/python.md, when read, then it tells how to install and build from source."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    install = text.split("\n## Install\n")[1].split("\n## ")[0]
    assert "pip install pyrmathcubiceos\n" in install
    assert "pip wheel" in install
    assert "not published" not in text
