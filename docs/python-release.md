# Python release: pyrmathcubiceos on PyPI

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to PyPI when a
`py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## One-time setup: the trusted publisher

The PyPI project `pyrmathcubiceos` must have a trusted publisher with these fields:

- PyPI project: `pyrmathcubiceos`
- owner: `ricemath`
- repository: `ricemath-cubic-eos`
- workflow: `wheels.yml`
- environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.
4. The `publish` job checks that the version equals the tag, then uploads the wheels to PyPI.

The tag `v*` starts only the Rust release, not this workflow. Nothing is uploaded unless a `py-v*` tag is pushed
(or the workflow is started by hand, which does not publish).
