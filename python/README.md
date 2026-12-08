# pyrmathcubiceos

Python package of the Rust crate `ricemath-cubic-eos`: cubic equations of state (SRK and
Peng-Robinson), fugacity and flash. The wheel holds the C library of the crate and calls it through
`ctypes`; the package has no runtime dependency.

```sh
pip install pyrmathcubiceos
```

```python
import pyrmathcubiceos
```

The API and an example are in `docs/python.md` of the repository
<https://github.com/ricemath/ricemath-cubic-eos-rust>. Licence: MIT OR Apache-2.0.
