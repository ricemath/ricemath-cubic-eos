# Python package

## Status

The package is in `python/`. The PyPI name and the import name are `pyrmathcubiceos`.
Each platform wheel (`py3-none-<platform>`) holds the C library of [docs/c-api.md](c-api.md).
The library is in `pyrmathcubiceos/_lib/`.

## Install

```sh
pip install pyrmathcubiceos
```

```python
import pyrmathcubiceos
```

You need Python 3.10 or later. A wheel has no runtime dependency.
`.github/workflows/wheels.yml` builds wheels for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64.
- Windows AMD64.

To build from source, you need cargo, setuptools and wheel.
Run this command in the root folder of the repository:

```sh
python3 -m pip wheel --no-deps --no-build-isolation -w target/wheels ./python
```

Then use `pip install` to install the wheel file from `target/wheels`.

## Why ctypes

`ctypes` is in the Python standard library, so the package has no dependency and needs no compiler
or build backend. The C library already has stable names, error codes and caller-owned storage, and
each Python function is a thin call of one C function. The package does no numerical work.

## Setup

Build the C library, then put `python/` on the module path:

```sh
cargo build --release -p ricemath-cubic-eos-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package looks for `libricemath_cubic_eos_capi.so` (or the `.dylib` or `.dll` of the system) in
this order: the full path in `RICEMATH_CUBIC_EOS_LIB`, then `_lib/` next to `_native.py` (the installed
wheel), then `target/release` of the checkout. If no library is found, the import raises
`LibraryNotFoundError` and names all three places.

## API

Every function has an f64 version and an `_f32` version. Arguments are in SI units. The C function
of `name` is `rm_cubiceos_name`; of `name_f32` it is `rm_cubiceos_name_f32`. Lengths come from the
Python objects. Buffers (`work`, `out`, `x`, `y` and so on) are lists that the call fills.
A list for `work` has 12 times the component count items.

| Python functions | C function | Result |
|---|---|---|
| `omega_a`, `omega_a_f32` | `rm_cubiceos_omega_a` | float |
| `omega_b`, `omega_b_f32` | `rm_cubiceos_omega_b` | float |
| `m_factor`, `m_factor_f32` | `rm_cubiceos_m_factor` | float |
| `alpha`, `alpha_f32` | `rm_cubiceos_alpha` | float |
| `pure_a`, `pure_a_f32` | `rm_cubiceos_pure_a` | float |
| `pure_da_dt`, `pure_da_dt_f32` | `rm_cubiceos_pure_da_dt` | float |
| `pure_b`, `pure_b_f32` | `rm_cubiceos_pure_b` | float |
| `mixture_params`, `mixture_params_f32` | `rm_cubiceos_mixture_params` | `MixParams` |
| `mixture_d2a_dt2`, `mixture_d2a_dt2_f32` | `rm_cubiceos_mixture_d2a_dt2` | float |
| `rachford_rice`, `rachford_rice_f32` | `rm_cubiceos_rachford_rice` | float |
| `phase_compositions`, `phase_compositions_f32` | `rm_cubiceos_phase_compositions` | `None` (fills `x`, `y`) |
| `residual_enthalpy`, `residual_enthalpy_f32` | `rm_cubiceos_residual_enthalpy` | float |
| `residual_entropy`, `residual_entropy_f32` | `rm_cubiceos_residual_entropy` | float |
| `residual_gibbs`, `residual_gibbs_f32` | `rm_cubiceos_residual_gibbs` | float |
| `z_roots`, `z_roots_f32` | `rm_cubiceos_z_roots` | `Roots` |
| `z_phase`, `z_phase_f32` | `rm_cubiceos_z_phase` | float |
| `pressure`, `pressure_f32` | `rm_cubiceos_pressure` | float |
| `translated_volume`, `translated_volume_f32` | `rm_cubiceos_translated_volume` | float |
| `ln_phi_shift`, `ln_phi_shift_f32` | `rm_cubiceos_ln_phi_shift` | float |
| `wilson_k`, `wilson_k_f32` | `rm_cubiceos_wilson_k` | float |
| `wilson_ln_k`, `wilson_ln_k_f32` | `rm_cubiceos_wilson_ln_k` | float |
| `wilson_pressure`, `wilson_pressure_f32` | `rm_cubiceos_wilson_pressure` | float |
| `wilson_bubble_pressure`, `wilson_bubble_pressure_f32` | `rm_cubiceos_wilson_bubble_pressure` | float |
| `wilson_dew_pressure`, `wilson_dew_pressure_f32` | `rm_cubiceos_wilson_dew_pressure` | float |
| `wilson_bubble_temperature`, `wilson_bubble_temperature_f32` | `rm_cubiceos_wilson_bubble_temperature` | float |
| `wilson_dew_temperature`, `wilson_dew_temperature_f32` | `rm_cubiceos_wilson_dew_temperature` | float |
| `wilson_vapor_fraction`, `wilson_vapor_fraction_f32` | `rm_cubiceos_wilson_vapor_fraction` | float |
| `wilson_flash`, `wilson_flash_f32` | `rm_cubiceos_wilson_flash` | float (fills `x`, `y`) |
| `ln_phi`, `ln_phi_f32` | `rm_cubiceos_ln_phi` | `None` (fills `out`) |
| `tangent_plane_distance`, `tangent_plane_distance_f32` | `rm_cubiceos_tangent_plane_distance` | float |
| `stability_test`, `stability_test_f32` | `rm_cubiceos_stability_test` | float (fills `out`) |
| `saturation_pressure`, `saturation_pressure_f32` | `rm_cubiceos_saturation_pressure` | float |
| `saturation_z`, `saturation_z_f32` | `rm_cubiceos_saturation_z` | tuple of two floats |
| `saturation_temperature`, `saturation_temperature_f32` | `rm_cubiceos_saturation_temperature` | float |
| `bubble_pressure`, `bubble_pressure_f32` | `rm_cubiceos_bubble_pressure` | float (fills `y`) |
| `dew_pressure`, `dew_pressure_f32` | `rm_cubiceos_dew_pressure` | float (fills `x`) |
| `pt_flash`, `pt_flash_f32` | `rm_cubiceos_pt_flash` | `Flash` (fills `x`, `y`) |
| `alpha_derivs`, `alpha_derivs_f32` | `rm_cubiceos_alpha_derivs` | tuple of three floats |
| `pure_a_derivs`, `pure_a_derivs_f32` | `rm_cubiceos_pure_a_derivs` | tuple of three floats |
| `pressure_alpha`, `pressure_alpha_f32` | `rm_cubiceos_pressure_alpha` | float |
| `z_alpha`, `z_alpha_f32` | `rm_cubiceos_z_alpha` | float |
| `ln_phi_alpha`, `ln_phi_alpha_f32` | `rm_cubiceos_ln_phi_alpha` | tuple of two floats |
| `mixture_pressure_alpha`, `mixture_pressure_alpha_f32` | `rm_cubiceos_mixture_pressure_alpha` | float |
| `mixture_z_alpha`, `mixture_z_alpha_f32` | `rm_cubiceos_mixture_z_alpha` | float |
| `mixture_ln_phi_alpha`, `mixture_ln_phi_alpha_f32` | `rm_cubiceos_mixture_ln_phi_alpha` | tuple of floats |
| `ge_params`, `ge_params_f32` | `rm_cubiceos_ge_params` | tuple of two floats |
| `ge_ln_phi`, `ge_ln_phi_f32` | `rm_cubiceos_ge_ln_phi` | tuple of floats |
| `kij_value`, `kij_value_f32` | `rm_cubiceos_kij_value` | float |
| `pt_flash_stable`, `pt_flash_stable_f32` | `rm_cubiceos_pt_flash_stable` | `Flash` (fills `x`, `y`) |
| `ph_flash`, `ph_flash_f32` | `rm_cubiceos_ph_flash` | `EnergyFlash` |
| `ps_flash`, `ps_flash_f32` | `rm_cubiceos_ps_flash` | `EnergyFlash` |
| `critical_point`, `critical_point_f32` | `rm_cubiceos_critical_point` | `CriticalPoint` |
| `critical_point_from`, `critical_point_from_f32` | `rm_cubiceos_critical_point_from` | `CriticalPoint` |
| `phase_envelope`, `phase_envelope_f32` | `rm_cubiceos_phase_envelope` | `PhaseEnvelope` (its points are `EnvelopePoint`) |
| `phase_envelope_with_options`, `phase_envelope_with_options_f32` | `rm_cubiceos_phase_envelope_with_options` | `PhaseEnvelope` |
| `full_phase_envelope`, `full_phase_envelope_f32` | `rm_cubiceos_full_phase_envelope` | `FullPhaseEnvelope` |

Input and result types: `Component` (`tc`, `pc`, `omega`), `Mixture` (`family`, `comps`, `kij`),
`Family` and `Phase` (integer enums), `MixParams` (`a`, `b`, `da_dt`), `Roots` (`count`, `z`) and
`Flash` (`v`, `z_liquid`, `z_vapor`, `phase`, `iterations`). The module also has `__version__`.

Errors: a C status other than 0 raises a subclass of `CubicEosError`: `InvalidInputError` (kind 1),
`NoValueError` (2), `NoConvergenceError` (3), `NullPointerError` (4), `PanicError` (5) and
`UnknownError` (6). The error has the fields `status`, `kind`, `kind_name`, `name` (the argument),
`reason`, `position` (the argument position or `None`) and, when the C library sets them, `expected`,
`found`, `index`, `expected_value` and `found_value` (else `None`). `LibraryNotFoundError` is raised
at import when the library is missing. A failed call leaves the output buffers as they were.

## Measured scalar inputs

The 19 functions that have a C `_propagate` form (`m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`,
`wilson_k`, `wilson_ln_k`, `wilson_pressure`, `ln_phi_shift`, `z_roots`, `z_phase`, `alpha_derivs`,
`pure_a_derivs`, `pressure_alpha`, `z_alpha`, `ln_phi_alpha`, `saturation_pressure`, `saturation_z` and
`saturation_temperature`, each with an `_f32` form) accept an object with numeric `nominal` and `std_dev`
attributes in any scalar position, also in the fields of a `Component`. The package imports no uncertainty
package. The plain path is unchanged: the attributes are read only after the numeric call rejects an
argument. The covariance of two measured inputs comes from `a.covariance(b)` when the object has it; without
it the inputs are independent. Each result is `value + sum(g[i] * (x[i] - x[i].nominal))` in the operators of
the caller. A near limit or corner emits `NearLimitWarning` (a `UserWarning`). An output that has no value is
`None`, and `unavailable` of `UncertainTuple` and `UncertainRoots` maps its name to the reason. A measured
element inside an array argument raises `TypeError`.

## Threads

The C library has no state, and each Python call makes its own error detail struct. `ctypes` releases
the global interpreter lock during a foreign call, so calls from several threads run at the same time.
Give each thread its own buffers. `python/tests/test_threads.py` runs every fixture line 4 times on a
pool of 8 threads.

## Equal bits

Each function returns the same bits as the Rust core, because it calls the same code through the
C library. `python/tests/test_replay.py` replays every fixture line and compares the result bits,
the status and the argument name; `test_threads.py` shows that threads give the serial bits.

## Plain and measured calls side by side

Use plain numbers first. A measured call uses the same function name and argument order; each measured input has a `nominal` and a `std_dev`. Plain calls do not change.

| Plain call | Measured call |
| --- | --- |
| `eos.pure_a(eos.Family.PR, methane, 250)` | `eos.pure_a(eos.Family.PR, methane, t)` with `t.nominal == 250` and `t.std_dev == 0.5` |

[python/examples/uncertain_example.py](../python/examples/uncertain_example.py) runs both calls. The nominal result of the measured call has the plain result bits.

## Uncertain result types

`NearLimitWarning`, `UncertainTuple` and `UncertainRoots` are the types of the measured path.

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup above. It makes the
calls of the C example and prints the same lines. The pytest step compares its output with this
block, and this block with the block of [docs/c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
pure_a 0.221928064710088
wilson_k 5.5803778528541
mixture_params 1.08182423974054 5.41847727488763e-05 -0.00195562777348593
pt_flash 2 0.216015949467019 14 0.241156093641489 0.976490251838746
pt_flash_f32 0.216029
pure_a(t=-1) 769 1 invalid_input 2 t
```

## pyo3 module (in progress)

`python/pyo3` builds `pyrmathcubiceos._native_pyo3`. It has the functions of the source modules `eos`,
`wilson` (one component), `volume` (`translated_volume`, `ln_phi_shift`), `roots` and `rachford_rice`
(`rachford_rice`), each in the f64 and the `_f32` form, with the names and parameters of the ctypes
package. Slice inputs come through the buffer protocol (an item type of `d` or `f`), else item by item as
the ctypes layer reads them. The core call runs with the GIL released. `python/pyrmathcubiceos/_native_pyo3.pyi`
describes the module; `python/pyo3/tests/pyo3_functions.rs` compares it with the ctypes layer.
The functions with a mixture, a component list or an output list come in a later row.

### Layer switch

`import pyrmathcubiceos` imports `pyrmathcubiceos._native_pyo3` and uses it only when the module has every
public function name and every error class. Otherwise it uses the ctypes layer. `pyrmathcubiceos.BACKEND`
names the layer in use: `"pyrmathcubiceos._native_pyo3"` or `"ctypes"`. The package does not mix a partial
pyo3 module with the ctypes layer, because each layer has its own error classes, and one
`except CubicEosError` must catch the errors of all functions. The pyo3 module is not complete yet, so the
package and the wheel still use the ctypes layer. `python/tests/test_backend.py` tests the switch and the
fallback.
