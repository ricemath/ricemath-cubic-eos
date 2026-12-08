# Install pyrmathcubiceos

## Python versions

The package needs Python 3.10 or later (`requires-python = ">=3.10"`).
The wheel tag is `py3-none-<platform>`.
Thus one wheel for your platform serves each supported Python 3 version.
The wheel is not an `abi3` wheel.
See [the wheel list](python-wheels.md) for the platforms.

## Make a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
```

On Windows (PowerShell):

```powershell
python -m venv .venv
.venv\Scripts\Activate.ps1
```

## Install the package

```sh
pip install pyrmathcubiceos
```

The package has no runtime dependency.

## Check the installation

Run this Python code.
It makes a flash calculation for methane and butane.
The component constants are example inputs.

```python
import pyrmathcubiceos as eos

methane = eos.Component(190.564, 4.5992e6, 0.01142)
butane = eos.Component(425.125, 3.796e6, 0.201)
mix = eos.Mixture(eos.Family.PR, (methane, butane))

x, y = [0.0, 0.0], [0.0, 0.0]
flash = eos.pt_flash(mix, [0.4, 0.6], 250, 3e6, [0.0] * 24, x, y)
print(f"vapor fraction {flash.v:.4f}")
```

The code prints `vapor fraction 0.2160`.

## Build from source

Do these steps when no wheel matches your platform.
The release has no source distribution, so you need a copy of the
[repository](https://github.com/ricemath/ricemath-cubic-eos).

1. Install Rust with `cargo`. The file `rust-toolchain.toml` selects the `stable` channel.
2. Install the Python packages `setuptools` (68 or later) and `wheel`.
3. Go to the root folder of the repository.
4. Build the wheel.

```sh
python3 -m pip wheel --quiet --no-deps --no-build-isolation --no-index -w target/wheels ./python
```

The build runs `cargo` and puts the C library into the wheel.
Then install the wheel file that is in `target/wheels`:

```sh
pip install target/wheels/pyrmathcubiceos-*.whl
```

In PowerShell, type the full file name of the wheel instead of the `*` pattern.

The repository tests this source build on Linux.

## Use a C library that you built

The environment variable `RICEMATH_CUBIC_EOS_LIB` gives the full path of the C library file.
First build the library in the root folder of the repository:

```sh
cargo build --release --locked -p ricemath-cubic-eos-capi
```

Then set the variable. This example is for Linux:

```sh
export RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so"
```

The file name is `libricemath_cubic_eos_capi.dylib` on macOS.
The file name is `ricemath_cubic_eos_capi.dll` on Windows.

The package looks for the library in this order:

1. The path in `RICEMATH_CUBIC_EOS_LIB`, if you set the variable.
2. The `_lib` folder of the installed package.
3. The `target/release` folder of the repository copy.

If you set the variable to a wrong path, the package does not try the other places.

## Library not found

If the package finds no library, the import raises `LibraryNotFoundError`.
This class is a subclass of `OSError`.
The message has this form:

```text
C library not found: RICEMATH_CUBIC_EOS_LIB=None, wheel <bundled file>, default <build file>
```

## Uninstall

```sh
pip uninstall pyrmathcubiceos
```
