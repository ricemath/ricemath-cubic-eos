# Milestone CUBICEOS-MS-RELEASE-dfabab98: Release: the next version

- CUBICEOS-PYTHON-PYO3-PYRMATHCUBICEOS | Python pyrmathcubiceos by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - CUBICEOS-PYTHON-PYO3-PYRMATHCUBICEOS-1 | pyo3 package python/pyo3 with module pyrmathcubiceos._native_pyo3 and the exception classes of _errors.py | 140a9617dd1b944fdcd9012862935a755f1875f4
  - CUBICEOS-PYTHON-PYO3-PYRMATHCUBICEOS-2 | pyo3 functions with the names, parameters and defaults of the ctypes package, plus name and signature parity test and .pyi stubs | 6992c5ce63df81385ec59323ca809fcfad4f97b1
  - CUBICEOS-PYTHON-PYO3-PYRMATHCUBICEOS-3 | pyo3 replay with equal bits, __init__ switch, maturin wheel, wheels workflow, gate wheel step and docs/python.md | 56162ade8bd260f112f2ef349e19fbbc517e56c4
  - CUBICEOS-PYTHON-WHEEL-PYRMATHCUBICEOS | Python wheel pyrmathcubiceos: the Rust C library inside a platform wheel, import package pyrmathcubiceos, gate step, wheel workflow | 38d97da0dab8f0b6aa8805e5843bb92b73077858
- CUBICEOS-SVERIF-4-RECHECK-2 | Cubiceos SVERIF recheck 2: check the open findings again after the fix rows, write the new grade and the next follow-ups | 0ac3757e5cda06449bec64455c4a34d489e2e940
  - CUBICEOS-SVERIF-FIX-R2-1-FRESH-EXTENDED-FUNCTIONS | Fresh oracle points for the extended functions and vector outputs | 1284c99b06ea93e9842ab84694ea1d909e96eade
  - CUBICEOS-SVERIF-FIX-R2-2-EXTENDED-ERROR-MATRIX | Special-value and error-order matrix for flash, saturation and stability | f0618838c803cf23e0161692729862c70b6caab7
  - CUBICEOS-SVERIF-FIX-R2-3-BINDING-WITNESSES | Named binding witnesses for errors and direct methods | abdec573a9982f3f7093bfafc718b9f7854a20d7
  - CUBICEOS-SVERIF-FIX-R2-4-RELEASE-SCOPE-DOCS | Classify release scope and align root docs with module exports | eb153c03282ec2ef5835a2261eccf657eb31f86e
