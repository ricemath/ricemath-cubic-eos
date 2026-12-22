"""The documents that the PyPI sidebar links: install, wheels and notes."""

import re
import runpy
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-cubic-eos/blob/main/"


def read(name: str) -> str:
    """Give the text of one document in docs/."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


def python_blocks(name: str) -> list[str]:
    """Give the python blocks of a document, without those marked `# not run`."""
    blocks = re.findall(r"^```python\n(.*?)^```", read(name), re.MULTILINE | re.DOTALL)
    return [block for block in blocks if block.split("\n")[0] != "# not run"]


@pytest.mark.parametrize("name", NAMES)
def test_document_has_title_links_and_public_text(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no internal text."""
    text = read(name)
    assert text.startswith("# ")
    for target in re.findall(r"\]\(([^)#]+)(?:#[^)]*)?\)", text):
        if not target.startswith("https://"):
            assert (ROOT / "docs" / target).is_file(), target
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text, word


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a document, when each of its python blocks runs, then no block raises an error."""
    blocks = python_blocks(name)
    assert blocks
    for number, block in enumerate(blocks):
        script = tmp_path / f"block_{number}.py"
        script.write_text(block, encoding="utf-8")
        runpy.run_path(str(script))


def test_install_document_content() -> None:
    """Given the install guide, when read, then it has the commands and the library variable."""
    text = read("python-install.md")
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    build = re.search(r"^ *(python3 -m pip wheel .*)$", gate, re.MULTILINE)
    assert build
    for part in (
        "pip install pyrmathcubiceos\n",
        "Python 3.10 or later",
        ". .venv/bin/activate",
        ".venv\\Scripts\\Activate.ps1",
        build.group(1),
        "RICEMATH_CUBIC_EOS_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathcubiceos",
    ):
        assert part in text, part


def test_wheel_table_matches_the_workflow() -> None:
    """Given the build matrix of the wheel job, when the table is read, then each row has a build."""
    workflow = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    names = re.findall(r"^\s+- \{ name: ([\w-]+),", workflow, re.MULTILINE)
    assert names
    # Matrix name to the wheel platform tag of the table; the table does not list every build.
    fragments = {
        "linux": "manylinux",
        "musllinux": "musllinux",
        "macos": "macosx",
        "windows": "win_",
    }
    tags = {f"{fragments[name.split('-')[0]]}" for name in names}
    rows = [line for line in read("python-wheels.md").split("\n") if line.startswith("| ")]
    for tag in tags:
        assert any(f"`{tag}" in row for row in rows), tag
    for row in rows[1:]:
        assert any(f"`{tag}" in row for tag in tags), row


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the README, when read, then they link the three documents."""
    pyproject = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    urls = pyproject.split("[project.urls]\n")[1].split("\n[")[0]
    found = dict(re.findall(r'^"?([\w ]+?)"? = "(https://[^"]+)"$', urls, re.MULTILINE))
    wanted = {
        "Install": BASE + "docs/python-install.md",
        "Wheels": BASE + "docs/python-wheels.md",
        "Python notes": BASE + "docs/python-notes.md",
        "Changelog": BASE + "CHANGELOG.md",
    }
    assert wanted.items() <= found.items(), found
    readme = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    install = readme.split("\n## Install\n")[1].split("\n## ")[0]
    for name in NAMES:
        assert f"({BASE}docs/{name})" in install, name
