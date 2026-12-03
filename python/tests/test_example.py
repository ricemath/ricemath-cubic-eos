"""The Python example, its document block and the C example block agree."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_cubic_eos as eos

ROOT = Path(__file__).resolve().parents[2]
BLOCK = r"<!-- expected output of {} -->\n```text\n(.*?)```"


def block(document: str, example: str) -> str:
    """Give the text block after the marker of an example in a document."""
    found = re.search(BLOCK.format(re.escape(example)), (ROOT / document).read_text(), re.DOTALL)
    assert found, f"no block for {example} in {document}"
    return found.group(1)


def test_example_output_equals_document_and_c_block() -> None:
    """Given the example, when run, then its output equals both blocks."""
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")} | {"PYTHONDONTWRITEBYTECODE": "1"}
    done = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        env=env,
        timeout=30,
    )
    expected = block("docs/python.md", "python/examples/example.py")
    assert expected.strip()
    assert done.stdout == expected
    assert expected == block("docs/c-api.md", "capi/examples/example.c")


def test_api_table_names_every_public_name() -> None:
    """Given docs/python.md, when read, then the API section names every name of `__all__`."""
    text = (ROOT / "docs/python.md").read_text()
    missing = [name for name in eos.__all__ if f"`{name}`" not in text]
    assert not missing, missing
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"\n## {section}\n" in text, section
