# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the test components and the cases, the input rules of each function, route O (mpmath at 60 digits of the method form) and route S (an independent form: critical conditions, `mpmath.diff` of the residual Helmholtz energy, `findroot`, at 80 digits). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the methods of the crate and of the stub module docs, and the plain forms that the fixtures must reject. It sets the tolerance factor `k` of each function. It is not code under test. |
| `routex.py` | Route X: plain forms in numpy and scipy float64 (`numpy.roots`, `brentq`, `optimize.root`). |
| `gen_fixtures.py` | Writes `values.tsv`, `values_f32.tsv`, `cases.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror does not give a finite value where the oracle does, or when no row rejects a plain form. It leaves out rows near a double root, a root near `B` or a Gibbs tie. |

Run from the repository root (about 2 minutes):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py`, `routex.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`,
so the gate fails until the generator is run again. Function rows do not run it and do not edit this
directory.
