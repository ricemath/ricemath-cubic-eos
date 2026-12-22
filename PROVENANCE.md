# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods (tolerance factors) and route X (`numpy.roots`, matrix products) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X (`optimize.brentq`, `optimize.root`), called only |
| thermo (Caleb Bell) | - | MIT | not read | named by the plan row as the source; not installed in the oracle environment, so not called and not read (route X uses numpy and scipy instead) |
| feos, Clapeyron.jl | - | - | not read | named only in the overlap check of `PLAN.md`; not read, not called |
| Michelsen, M. L. and Mollerup, J. M., Thermodynamic Models: Fundamentals and Computational Aspects | any edition | copyright | not read | named by the plan row; the flash and Rachford-Rice methods as recalled (`read: none`) |
| Soave (1972); Peng and Robinson (1976); Robinson and Peng (1978, GPA RR-28); Peneloux, Rauzy and Freze (1982); Wilson (1968); Rachford and Rice (1952) | as published | copyright | not read | the forms and constants as the seed author recalls them (`read: none`) |

Values: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4) were installed in the oracle environment
of the owner. The generator calls these packages for values. Their source code was not read.

The Rust code is written new from the formulas in the stub docs and the specs. No upstream code is ported.
The test components of `tests/fixtures/cases.tsv` (values near methane, ethane, propane, n-butane, n-decane,
n-hexadecane, CO2, N2 and water) are recalled test inputs, not property data, and no table was copied.

Statement: the authors did not read, translate or run the source or tests of thermo, feos, Clapeyron.jl or
of any GPL or LGPL library while writing this repository, and did not read the books and papers above.
Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Citations

The specifications in `spec/` record each source below with `read: none`. No source text was read.

| Source | Locator | Read |
|---|---|---|
| Soave (1972), *Equilibrium constants from a modified Redlich-Kwong equation of state* | missing | none |
| Peng and Robinson (1976), *A new two-constant equation of state* | missing | none |
| Robinson and Peng (1978), GPA research report RR-28 (PR78) | missing | none |
| Peneloux, Rauzy and Freze (1982), *A consistent correction for Redlich-Kwong-Soave volumes* | missing | none |
| Wilson (1968), K-value correlation | missing | none |
| Rachford and Rice (1952), *Procedure for use of electronic digital computers in calculating flash vaporization hydrocarbon equilibrium* | missing | none |
| Michelsen and Mollerup, *Thermodynamic Models: Fundamentals and Computational Aspects* | missing | none |
| Textbook cubic-root (Cardano) methods, van der Waals one-fluid mixing and residual Helmholtz departure formulas | missing | none |
| mpmath, numpy and scipy reference values | route O, S and X values only | none |

PH/PS caloric inversion uses polynomial integration, ideal-mixture entropy and a
pure saturation lever rule derived in `src/flash_energy.rs`; no external source
text was read (`read: none`, `locator: missing`). Reference quadrature uses the
already listed mpmath/scipy packages, without reading their source.

The stable PT flash derives geometric-tail dominant-eigenvalue acceleration and finite-difference
Newton equations in `src/flash_stable.rs`. No source text was read (`read: none`, locator `missing`).
Its new references use the existing mpmath and scipy backends, never the Rust implementation.

Phase-envelope regular continuation equations are derived in `src/envelope.rs`.
No source text was read (`read: none`, locator `missing`); references use only
the existing independent mpmath and scipy equation backends.
