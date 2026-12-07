"""Build the platform wheel `pyrmcubiceos`: compile the C library with cargo and bundle it.

The metadata is in `pyproject.toml`. This file adds two things: `build_py` runs
`cargo build --release --locked -p ricemath-cubic-eos-capi` in the repository root and copies the
shared library into `pyrmcubiceos/_lib/` of the build copy, and the distribution reports native
content, so the wheel is `py3-none-<platform>` and never `-any`.
"""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1 has it only in wheel
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-cubic-eos-capi"


def library_name() -> str:
    """Give the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_cubic_eos_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_cubic_eos_capi.dylib"
    return "libricemath_cubic_eos_capi.so"


class BuildWithLibrary(build_py):
    """Build the pure Python files, then the C library into `pyrmcubiceos/_lib/`."""

    def run(self) -> None:
        """Run cargo in the repository root and copy the library into the build copy."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH: it builds the C library of the wheel"
            raise RuntimeError(msg)
        subprocess.run([cargo, "build", "--release", "--locked", "-p", CRATE], cwd=ROOT, check=True)
        triple = os.environ.get("CARGO_BUILD_TARGET", "")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            msg = f"C library not built: {source}"
            raise FileNotFoundError(msg)
        folder = Path(self.build_lib) / "pyrmcubiceos" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: any Python 3, one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; the library is called by ctypes, so no ABI tag."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class NativeDistribution(Distribution):
    """A distribution with native content: the bundled C library."""

    def has_ext_modules(self) -> bool:
        """Say yes, so the wheel is a platform wheel."""
        return True


setup(
    distclass=NativeDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={
        "build": {"build_base": str(ROOT / "target" / "python-build")},
        "egg_info": {"egg_base": str(ROOT / "target" / "python-build")},
    },
)
