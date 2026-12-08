# pyrmathcubiceos wheels

The workflow [wheels.yml](../.github/workflows/wheels.yml) builds the wheels with `cibuildwheel`.

## Wheel list

| Operating system | CPU | Wheel platform tag | Python and ABI tags |
|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux` x86_64 | `py3-none` |
| Linux (musl) | x86_64 | `musllinux` x86_64 | `py3-none` |
| Linux (glibc) | aarch64 | `manylinux` aarch64 | `py3-none` |
| Linux (musl) | aarch64 | `musllinux` aarch64 | `py3-none` |
| macOS | x86_64 | `macosx` x86_64 | `py3-none` |
| macOS | arm64 | `macosx` arm64 | `py3-none` |
| Windows | AMD64 | `win_amd64` | `py3-none` |

One CPython 3.12 builds the wheel for each platform.
The wheel works with Python 3.10 or later, because it has no CPython ABI tag.

The workflow and `pyproject.toml` set no minimum glibc version.
They also set no minimum macOS version.
The file name of each wheel shows its full platform tag.

The workflow tests each wheel with the replay test `python/tests/test_replay.py`.

## Contents of a wheel

- The Python files of the package. They call the C library through `ctypes`.
- The C library of the Rust core, in `pyrmathcubiceos/_lib/`.
- The `py.typed` marker.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

A wheel has no compiled `pyo3` module.
The stub `_native_pyo3.pyi` describes a module that is not in the wheel.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow builds no source distribution.
See [Install pyrmathcubiceos](python-install.md) for a build from the repository.

## How a release is made

1. A tag `py-v<version>` starts the workflow.
2. The workflow builds and tests the wheels.
3. The `publish` job checks that the tag version equals the version in `pyproject.toml`.
4. The job uploads the wheels to PyPI with trusted publishing. It uses no token and no secret.

A manual start of the workflow builds the wheels, but it does not publish them.
See [Python release](python-release.md) for the full steps.
