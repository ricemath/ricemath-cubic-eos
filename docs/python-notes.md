# pyrmathcubiceos: notes for Python users

## Number types

You can give numbers as `int` or `float`.
A function without a suffix calculates in 64-bit floating point.
A function with the suffix `_f32` calculates in 32-bit floating point and returns a Python `float`.
A string or `None` in place of a number raises `ctypes.ArgumentError`.

```python
import pyrmathcubiceos as eos

methane = eos.Component(190.564, 4.5992e6, 0.01142)
print(eos.wilson_k(methane, 200, 1e5))
print(eos.wilson_k_f32(methane, 200, 1e5))
```

## Input sequences

An input array can be a `list`, a `tuple`, an `array.array` or a `memoryview`.
The package takes the length from the object, so you give no size argument.
A generator has no length, so the call raises `TypeError`.
The package copies the values for each call.

## Output buffers

Some functions write results into arguments such as `x`, `y`, `k` or `out`.
Give a `list` for each argument that receives results.
A `tuple`, an `array.array` or a `memoryview` raises an error there.
A call that raises `CubicEosError` does not change your lists.

```python
import pyrmathcubiceos as eos

x, y = [0.0, 0.0], [0.0, 0.0]
eos.phase_compositions((0.5, 0.5), (2.0, 0.5), 0.5, x, y)
print(x, y)
```

## The work argument

Each function that has a `work` argument needs it.
`mixture_params` and `mixture_d2a_dt2` write into this list.
The other functions accept `work` to match the Rust signature, and they do not use it.
A list with 12 items for each component is long enough.

## NaN and infinity

The functions reject a NaN or infinite input with `InvalidInputError`.
A result can be NaN: `Flash.v` is NaN when `pt_flash` finds only the trivial solution.

```python
import math

import pyrmathcubiceos as eos

methane = eos.Component(190.564, 4.5992e6, 0.01142)
try:
    eos.wilson_k(methane, math.nan, 1e5)
except eos.InvalidInputError as error:
    print(error.name, error.reason)
```

## Errors

A failed call raises a subclass of `CubicEosError`.
The C library returns a status code, and the low 8 bits of this code give the kind.

| Exception | Kind | Source | Also a subclass of |
|---|---|---|---|
| `InvalidInputError` | 1 | Rust `Error::InvalidInput` | `ValueError` |
| `NoValueError` | 2 | Rust `Error::NoValue` | `ArithmeticError` |
| `NoConvergenceError` | 3 | Rust `Error::NoConvergence` | `ArithmeticError` |
| `NullPointerError` | 4 | C library | `ValueError` |
| `PanicError` | 5 | C library | `RuntimeError` |
| `UnknownError` | 6 | C library | `RuntimeError` |

The error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`.
The last five fields are `None` when the library gives no value.
A missing library raises `LibraryNotFoundError`, which is not a subclass of `CubicEosError`.

## Keyword arguments and defaults

You can give each function argument by position or by name.
The functions have no default values.
`Mixture.kij` has a default: an empty tuple, which means that all values are zero.

```python
import pyrmathcubiceos as eos

methane = eos.Component(tc=190.564, pc=4.5992e6, omega=0.01142)
print(eos.wilson_k(comp=methane, t=200, p=1e5))
```

## Threads and the GIL

`ctypes` releases the global interpreter lock (GIL) during each call of the C library.
Thus calls from several threads can run at the same time.
The C library has no state.
Give each thread its own output lists.

## Backend in use

The package uses the `ctypes` layer or a `pyo3` module.
It uses the `pyo3` module only when that module has each public function and error class.
The wheels have no `pyo3` module, so they use `ctypes`.
`pyrmathcubiceos.BACKEND` shows the layer in use.

```python
import pyrmathcubiceos as eos

print(eos.BACKEND)
```

## Differences from the Rust API

- A Rust function returns `Result`. A Python function returns the value or raises an error.
- Rust uses one generic function for both float types. Python uses two names, such as `alpha` and `alpha_f32`.
- `Family` and `Phase` are integer enums. Their names are in capitals, such as `Family.PR`.
- `Flash.phase` is an integer: 0 liquid, 1 vapor, 2 two phases, 3 single (trivial solution).
- `Roots.z` is a tuple with `count` items. The Rust array always has 3 items.
- `Mixture` does no check when you make it. The function call checks the values.

The units are the same as in Rust: SI units, such as K and Pa.

## Same results as Rust

A Python function gives the same bits as the Rust function.
`pyrmathcubiceos.__version__` is the version that the C library reports.

```python
import pyrmathcubiceos as eos

print(eos.__version__)
```

## Source package and free-threaded Python

The source package is made by `maturin sdist` from `python/pyo3/Cargo.toml`; it holds the Rust sources and no built C library, because the pyo3 module file keeps every C function (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`) and the ctypes layer loads them from that file as its last place to look.
The free-threaded wheel is built with `--no-default-features --features free-threaded`, which drops the abi3 limit and declares the module with `gil_used = false`; free-threaded Python needs 3.14t because PyO3 does not support the free-threaded build below 3.14.
The jobs `sdist` and `freethreaded` of `.github/workflows/wheels.yml` upload artifacts named `extra-*`, so the job `publish` does not take them.
