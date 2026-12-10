"""A clean checkout of `python/` can ask setuptools for build requirements.

The wheel workflow calls the build backend hook `get_requires_for_build_wheel` with no
`target/` folder present. `python/setup.py` must create `target/python-build` first.
"""

import shutil
from pathlib import Path

import pytest


def test_build_hook_runs_on_clean_copy(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a copy of python/ with no target folder, the build hook returns a list and makes the build folder."""
    build_meta = pytest.importorskip("setuptools.build_meta")
    source = Path(__file__).resolve().parents[1]
    repo = tmp_path / "repo"
    repo.mkdir()
    shutil.copytree(
        source,
        repo / "python",
        ignore=shutil.ignore_patterns("__pycache__", "*.egg-info"),
    )
    assert not (repo / "target").exists()
    monkeypatch.chdir(repo / "python")
    try:
        result = build_meta.get_requires_for_build_wheel()
    except SystemExit as exc:
        pytest.fail(f"build hook exited: {exc}")
    assert isinstance(result, list)
    assert (repo / "target" / "python-build").is_dir()
