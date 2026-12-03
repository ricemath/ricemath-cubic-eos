"""Write the fixtures of ricemath-cubic-eos and the MANIFEST.

Run from the repository root with the Python of the oracle packages (mpmath, numpy, scipy):

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv (f64), tests/fixtures/values_f32.tsv (f32),
tests/fixtures/cases.tsv (the mixtures and vectors that rows name by a case code) and
tests/fixtures/MANIFEST. Stops (exit 1) when routes O and S differ, when the float mirror and
the oracle differ on whether a value exists, when a mirror value of 0 is not exact, or when the
rows of a function do not reject a plain form.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import itertools
import math
import platform
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath
import numpy as np
import scipy

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

VERSION = "1.0"
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mpmath.mpf(10) ** -40
K_FLOOR = 16
X_DROP = 1e-9
COLUMNS = ["function", "a1", "a2", "a3", "a4", "a5", "a6", "a7"]
COLUMNS += ["error", "o", "scale", "k", "x", "mono", "group"]
SOURCES = ["formulas.py", "mirror.py", "routex.py", "gen_fixtures.py"]


class GeneratorError(RuntimeError):
    """A check of the generator failed."""


def load(name: str) -> ModuleType:
    """Import a module of this folder (python -I does not put the folder on the path)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise GeneratorError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")
X = load("routex")
CASES = F.CASES

# ---------------------------------------------------------------------------- grids

FAMS = [0, 1, 2, 3]
OMEGAS = [-0.3, 0.0, 0.01142, 0.2, 0.4884, 0.491, 0.4911, 0.717, 1.0, 1.5]
TRS = [0.3, 0.7, 0.99, 1.0, 1.01, 2.0, 5.0, 20.0]
COMPS = list(F.COMP.values())
# (case, T, p) states for ln_phi, the residual properties and the pressure.
STATES = [
    (1, 150.0, 1e6),
    (1, 300.0, 1e5),
    (1, 300.0, 1e3),
    (2, 300.0, 5e6),
    (2, 300.0, 1e3),
    (3, 300.0, 5e6),
    (3, 350.0, 3e6),
    (4, 220.0, 3e6),
    (5, 400.0, 5e6),
    (6, 450.0, 1e6),
    (7, 280.0, 5e6),
    (8, 250.0, 2e6),
]
# (family, case, T, p) of the flash: two-phase states and single-phase states (Wilson).
FLASH = [
    *((f, 2, 300.0, 5e6) for f in (1, 2, 3)),
    *((f, 2, 250.0, 3e6) for f in FAMS),
    *((f, 3, 300.0, 5e6) for f in FAMS),
    *((f, 3, 350.0, 3e6) for f in (1, 2, 3)),
    *((f, 4, 220.0, 3e6) for f in FAMS),
    *((f, 5, 400.0, 5e6) for f in (1, 2, 3)),
    *((f, 8, 250.0, 2e6) for f in FAMS),
    (2, 2, 450.0, 1e5),
    (2, 3, 200.0, 5e7),
]
AB = [
    (a, b)
    for b in [1e-6, 1e-3, 0.01, 0.05, 0.1]
    for a in [0.0, 1e-5, 0.01, 0.05, 0.1, 0.3, 0.5, 1.0, 2.0]
]


def f32(v: float) -> float:
    """Return the float32 value nearest to v (exact in both types)."""
    return F.f32(v)


def n_of(cid: int) -> int:
    """Return the number of components of a case."""
    return len(CASES[cid].get("tc", CASES[cid]["x"]))


def feed_roots(fam: int, cid: int, t: float, p: float) -> list[float]:
    """Return the feed roots of a state at 60 digits, as floats (two-root states only once)."""
    with mpmath.mp.workdps(F.DPS_O):
        aa, bb = F.reduced_o(fam, CASES[cid], t, p)
        zs = F.roots_o(fam, aa, bb)
    out = [float(zs[0]), float(zs[-1])]
    return sorted(set(out))


def grid_eos() -> dict[str, list[tuple[float, ...]]]:
    """Return the grids of the seed modules eos and mixing."""
    comp_t = [(tc, pc, w, f * tc) for tc, pc, w in COMPS for f in (0.5, 1.0, 1.5)]
    mixtures = [
        (fam, cid, t, code)
        for cid in range(1, 9)
        for fam in FAMS
        for t in (200.0, 300.0, 500.0)
        for code in range(3 + n_of(cid))
    ]
    return {
        "omega_a": [(f,) for f in FAMS],
        "omega_b": [(f,) for f in FAMS],
        "m_factor": [(f, w) for f in FAMS for w in OMEGAS],
        "alpha": [(f, w, tr) for f in FAMS for w in (0.01142, 0.2, 0.717) for tr in TRS],
        "pure_a": [(f, *c) for f in FAMS for c in comp_t],
        "pure_da_dt": [(f, *c) for f in FAMS for c in comp_t],
        "pure_b": [(f, tc, pc, w) for f in FAMS for tc, pc, w in COMPS],
        "mixture_params": mixtures,
    }


def grid_rows() -> dict[str, list[tuple[float, ...]]]:
    """Return the grids of the row modules."""
    states = [
        (fam, cid, t, p, z)
        for cid, t, p in STATES
        for fam in FAMS
        for z in feed_roots(fam, cid, t, p)
    ]
    volumes = []
    for fam, cid, t, p, z in states:
        b = float(F.mix_o(fam, CASES[cid], t)[1])
        volumes += [(fam, cid, t, z * float(F.gas()) * t / p)]
        volumes += [(fam, cid, t, b * r) for r in (1.0001, 2.0, 100.0)]
    rr = [(cid,) for cid in range(20, 27)]
    with mpmath.mp.workdps(F.DPS_O):
        comps_v = []
        for cid in range(20, 27):
            z = F.fractions(CASES[cid]["x"])
            k = [F.m(v) for v in CASES[cid]["k"]]
            root = float(F.rr_o(z, k))
            n = len(z)
            comps_v += [(cid, v, code) for v in (root, 0.0, 0.5) for code in range(2 * n)]
    wilson = [
        (tc, pc, w, f * tc, p)
        for tc, pc, w in COMPS
        for f in (0.6, 1.0, 2.0)
        for p in (1e3, 1e5, 5e6)
    ]
    return {
        "z_roots": [(f, a, b, code) for f in FAMS for a, b in AB for code in range(4)],
        "z_phase": [(f, a, b, ph) for f in FAMS for a, b in AB for ph in range(3)],
        "ln_phi": [(*s, i) for s in states for i in range(n_of(int(s[1])))],
        "residual_enthalpy": states,
        "residual_entropy": states,
        "residual_gibbs": states,
        "pressure": volumes,
        "translated_volume": [(cid, v) for cid in (2, 3) for v in (5e-5, 1e-4, 1e-3, 0.024)],
        "ln_phi_shift": [
            (c, t, p) for c in (-5e-6, 0.0, 1e-5) for t in (200.0, 300.0) for p in (1e5, 5e6)
        ],
        "wilson_k": wilson,
        "wilson_ln_k": wilson,
        "wilson_pressure": [
            (tc, pc, w, f * tc) for tc, pc, w in COMPS for f in (0.5, 0.7, 1.0, 1.3)
        ],
        "rachford_rice": rr,
        "phase_compositions": comps_v,
        "pt_flash": [(*s, code) for s in FLASH for code in range(4 + 2 * n_of(int(s[1])))],
    }


GRIDS = grid_eos() | grid_rows()
# Arguments that are codes (family, case, output index): no error rows from them.
CODE_ARGS = {
    "omega_a": {0}, "omega_b": {0}, "m_factor": {0}, "alpha": {0}, "pure_a": {0},
    "pure_da_dt": {0}, "pure_b": {0}, "mixture_params": {0, 1, 3}, "z_roots": {0, 3},
    "z_phase": {0, 3}, "ln_phi": {0, 1, 5}, "residual_enthalpy": {0, 1},
    "residual_entropy": {0, 1}, "residual_gibbs": {0, 1}, "pressure": {0, 1},
    "translated_volume": {0}, "rachford_rice": {0}, "phase_compositions": {0, 2},
    "pt_flash": {0, 1, 4},
}  # fmt: skip
SWEEP = {"m_factor": 1, "alpha": 2, "wilson_pressure": 3}

BAD = [math.nan, math.inf, -math.inf, 0.0, -1.0]
ERROR_CASES = [(30, "kij"), (31, "x"), (32, "x"), (33, "pc"), (34, "kij")]
EXTRA_ERRORS: dict[str, list[tuple[float, ...]]] = {
    "mixture_params": [(2, c, 300.0, 0) for c, _ in ERROR_CASES] + [(2, 1, 1e5, 0)],
    "ln_phi": [(2, c, 300.0, 1e6, 0.9, 0) for c, _ in ERROR_CASES] + [(2, 2, 300.0, 5e6, 1e-9, 0)],
    "residual_enthalpy": [(2, 31, 300.0, 1e6, 0.9), (2, 2, 300.0, 5e6, 1e-9)],
    "residual_entropy": [(2, 30, 300.0, 1e6, 0.9), (2, 2, 300.0, 5e6, 1e-9)],
    "residual_gibbs": [(2, 33, 300.0, 1e6, 0.9), (2, 2, 300.0, 5e6, 1e-9)],
    "pressure": [(2, 32, 300.0, 1e-3), (2, 2, 300.0, 1e-6)],
    "translated_volume": [(35, 1e-4), (31, 1e-4)],
    "rachford_rice": [(27,), (28,), (29,)],
    "phase_compositions": [(29, 0.5, 0), (28, 0.5, 0), (20, -2.0, 0)],
    "pt_flash": [(2, 30, 300.0, 5e6, 0), (2, 31, 300.0, 5e6, 0), (2, 2, 1e5, 5e6, 0)],
    "z_roots": [(2, -1.0, 0.1, 0)],
    "alpha": [(2, 0.717, 20.0)],
}


def error_rows(name: str) -> list[tuple[float, ...]]:
    """Return argument tuples that break the input rules of a function."""
    rows = GRIDS[name]
    base = next(a for a in rows if F.check(name, a) is None)
    out = []
    for i in range(len(base)):
        if i in CODE_ARGS.get(name, set()):
            continue
        for v in BAD:
            a = (*base[:i], v, *base[i + 1 :])
            if F.check(name, a) is not None:
                out.append(a)
    return out + EXTRA_ERRORS.get(name, [])


# ---------------------------------------------------------------------------- rows


@dataclass
class Row:
    """One fixture row."""

    name: str
    args: tuple[float, ...]
    error: str | None = None
    o: float = 0.0
    k: int = 0
    x: float | None = None
    mirror_err: float = 0.0
    mono: str = "-"
    group: str = "-"


@dataclass
class Table:
    """The rows of one float type."""

    typ: type
    rows: list[Row] = field(default_factory=list)
    ks: dict[str, int] = field(default_factory=dict)
    naive: dict[str, int] = field(default_factory=dict)


def in_type(typ: type, a: tuple[float, ...]) -> tuple[float, ...]:
    """Return the arguments rounded to the type (exact values as Python floats)."""
    return tuple(float(typ(v)) for v in a)


def roots_decidable(fam: int, aa: mpmath.mpf, bb: mpmath.mpf, zs: list[mpmath.mpf]) -> bool:
    """Return False for near-double roots, close gaps and a root count near the boundary."""
    c2, c1, c0 = F.cubic(fam, aa, bb)
    every = mpmath.polyroots([1, c2, c1, c0], maxsteps=200, extraprec=200)
    real = [mpmath.re(r) for r in every if abs(mpmath.im(r)) < mpmath.mpf(10) ** -40]
    if any(abs(r - bb) <= mpmath.mpf(10) ** -3 * max(abs(r), bb) for r in real):
        return False
    gaps = [abs(q - p) / abs(q) for p, q in itertools.pairwise(zs)]
    if any(g < mpmath.mpf(10) ** -4 for g in gaps):
        return False
    # The decision one root or three roots must not be near the double-root boundary.
    return all_roots_clear(fam, aa, bb)


def keep(name: str, a: tuple[float, ...]) -> bool:
    """Return False for rows that the oracle cannot decide well (near-double roots, ties)."""
    if name not in {"z_roots", "z_phase"}:
        return True
    with mpmath.mp.workdps(F.DPS_O):
        fam, aa, bb = int(a[0]), F.m(a[1]), F.m(a[2])
        zs = F.roots_o(fam, aa, bb)
        if name == "z_roots" and int(a[3]) > len(zs):
            return False
        if not roots_decidable(fam, aa, bb, zs):
            return False
        if name == "z_phase" and int(a[3]) == 2 and len(zs) > 1:
            gs = sorted(F.gibbs_dep(fam, aa, bb, z) for z in zs)
            return gs[1] - gs[0] > mpmath.mpf(10) ** -4
    return True


def all_roots_clear(fam: int, aa: mpmath.mpf, bb: mpmath.mpf) -> bool:
    """Return True when the complex roots (if any) are far from the real axis."""
    c2, c1, c0 = F.cubic(fam, aa, bb)
    rs = mpmath.polyroots([1, c2, c1, c0], maxsteps=200, extraprec=200)
    return all(
        abs(mpmath.im(r)) == 0 or abs(mpmath.im(r)) > mpmath.mpf(10) ** -3 * abs(r) for r in rs
    )


def value_row(table: Table, name: str, a: tuple[float, ...]) -> Row:
    """Compute the oracle, route S, the mirror and route X of one value row."""
    big = float(np.finfo(table.typ).max)
    if name == "pt_flash":
        hint = M.flash(np.float64, int(a[0]), CASES[int(a[1])], np.float64(a[2]), np.float64(a[3]))
        if "lnk" in hint:
            F.HINTS[tuple(a[:4])] = [float(v) for v in hint["lnk"]]
    o = F.route_o(name, a)
    s = F.route_s(name, a)
    if abs(o - s) > S_TOL * abs(o) + mpmath.mpf(10) ** -70:
        msg = f"{name}{a}: routes O and S differ: {o} {s}"
        raise GeneratorError(msg)
    of = float(o)
    if abs(of) > big:
        return Row(name, a, error="NoValue")
    try:
        y = M.mirror(name, table.typ, a, CASES)
    except M.NoConvergenceError as e:
        msg = f"{name}{a}: the mirror did not converge"
        raise GeneratorError(msg) from e
    if not math.isfinite(y):
        msg = f"{name}{a}: the mirror gives {y}, the oracle {of}"
        raise GeneratorError(msg)
    eps = float(np.finfo(table.typ).eps)
    if of == 0.0:
        if y != 0.0:
            msg = f"{name}{a}: oracle 0, mirror {y}"
            raise GeneratorError(msg)
        err = 0.0
    else:
        err = float(abs(mpmath.mpf(y) - o) / (eps * abs(o)))
    x = X.x_value(name, a, CASES)
    if x is not None and not abs(x - of) <= X_DROP * abs(of):
        x = None
    return Row(name, a, o=of, x=x, mirror_err=err)


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two at least v (at least K_FLOOR)."""
    k = K_FLOOR
    while k < v:
        k *= 2
    return k


def naive_rejected(rows: list[Row], name: str, k: int) -> int:
    """Return the number of value rows on which the plain float64 form fails the bound."""
    eps = float(np.finfo(np.float64).eps)
    count = 0
    for r in rows:
        if r.error is None:
            y = M.NAIVE[name](r.args, CASES)
            if not abs(y - r.o) <= k * eps * abs(r.o):
                count += 1
    return count


def mark_mono(rows: list[Row], name: str) -> None:
    """Set the mono column of the groups whose oracle is monotonic along the sweep."""
    sweep = SWEEP.get(name, -1)
    if sweep < 0:
        return
    groups: dict[str, list[Row]] = {}
    for r in rows:
        if r.error is None:
            key = name + ":" + ",".join(repr(v) for j, v in enumerate(r.args) if j != sweep)
            groups.setdefault(key, []).append(r)
    for n, (_key, members) in enumerate(sorted(groups.items())):
        steps = [b.o - a.o for a, b in itertools.pairwise(members)]
        if len(members) < 3 or all(s == 0 for s in steps):
            continue
        direction = "up" if all(s >= 0 for s in steps) else None
        direction = "down" if all(s <= 0 for s in steps) else direction
        if direction is None:
            continue
        for r in members:
            r.mono, r.group = direction, f"{name}.{n}"


def build(typ: type, log: Callable[[str], None]) -> Table:
    """Compute every row of one float type."""
    table = Table(typ)
    for name, grid in GRIDS.items():
        seen: set[tuple[float, ...]] = set()
        rows: list[Row] = []
        for raw in grid + error_rows(name):
            a = in_type(typ, raw)
            if a in seen:
                continue
            seen.add(a)
            err = F.check(name, a)
            if err:
                rows.append(Row(name, a, error=err))
            elif keep(name, a):
                rows.append(value_row(table, name, a))
        worst = max((r.mirror_err for r in rows if r.error is None), default=0.0)
        k = pow2_at_least(4 * worst)
        table.ks[name] = k
        for r in rows:
            r.k = k
        if typ is np.float64 and name in M.NAIVE:
            table.naive[name] = naive_rejected(rows, name, k)
            if table.naive[name] == 0:
                msg = f"{name}: no row rejects the plain form"
                raise GeneratorError(msg)
        mark_mono(rows, name)
        table.rows += rows
        log(f"{typ.__name__} {name}: {len(rows)} rows, worst {worst:.2f}, k {k}")
    return table


# ---------------------------------------------------------------------------- output


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a number (`-` for none)."""
    if v is None:
        return "-"
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def header(table: Table, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    py = platform.python_version()
    lines = [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python {py}; "
            f"mpmath {mpmath.__version__}; numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        (
            f"# type: {table.typ.__name__}; arguments a1..a7 in the order of the fixture key "
            "(tests/common/mod.rs); codes: family 0 van der Waals, 1 SRK, 2 PR, 3 PR78; "
            "phase 0 liquid, 1 vapor, 2 stable; case = a row of tests/fixtures/cases.tsv; "
            "output codes as in the spec of the function"
        ),
        (
            "# route O: o = mpmath at 60 digits of the method form (tools/oracle/formulas.py), "
            "rounded to f64; route S: a second computation at 80 digits agrees within "
            "1e-40 * scale"
        ),
        (
            "# bound: |y - o| <= k * eps * scale with scale = |o| (a row with o = 0 must give "
            "exactly 0); eps = 2^-52 (f64) or 2^-23 (f32)"
        ),
        (
            "# k: the smallest power of two at least 4 times the largest error of a float mirror "
            "of the stated method (tools/oracle/mirror.py) in this type, at least 16"
        ),
        (
            "# route X: x = numpy/scipy plain forms in float64 (tools/oracle/routex.py) where "
            "within 1e-9 * |o| of o; check |y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# route P: mono up/down over the rows of one group in file order: no step against "
            "the direction larger than 2 * k * eps * scale"
        ),
        "# error: NoValue (result not finite in the type) or InvalidInput:<argument name>",
        "# k by function: " + ", ".join(f"{n} {k}" for n, k in table.ks.items()),
    ]
    if table.naive:
        lines.append(
            "# rows that reject the plain float64 form: "
            + ", ".join(f"{n} {c}" for n, c in table.naive.items())
        )
    return lines


def write(table: Table, path: Path, date: str) -> int:
    """Write one fixture file; return the number of data rows."""
    lines = [*header(table, date), "\t".join(COLUMNS)]
    for r in table.rows:
        args = [text(v) for v in r.args] + ["-"] * (7 - len(r.args))
        value = r.error is None
        fields = [r.name, *args, r.error or "-"]
        fields += [text(r.o) if value else "-", text(abs(r.o)) if value else "-"]
        fields += [str(r.k) if value else "-", text(r.x) if value else "-", r.mono, r.group]
        lines.append("\t".join(fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(table.rows)


def write_cases(date: str) -> int:
    """Write tests/fixtures/cases.tsv; return the number of data rows."""
    lines = [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; the cases of the rows",
        "# values are float32-exact (the same in both types); vectors are comma-separated;",
        "# kij is row-major n x n (empty: all 0); x is the feed (or z); k are K values;",
        "# c are volume shifts in m^3/mol; tc in K, pc in Pa. Test inputs, not property data.",
        "case\tfield\tvalues",
    ]
    count = 0
    for cid, case in CASES.items():
        for fname in ("tc", "pc", "omega", "kij", "x", "k", "c"):
            if fname in case:
                vals = ",".join(text(v) for v in case[fname])
                lines.append(f"{cid}\t{fname}\t{vals or '-'}")
                count += 1
    (FIX / "cases.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return count


def write_manifest(counts: dict[str, int]) -> None:
    """Write tests/fixtures/MANIFEST: sha256, data rows and path of each listed file."""
    files = [
        (f"tests/fixtures/{f}", counts[f]) for f in ("values.tsv", "values_f32.tsv", "cases.tsv")
    ]
    files += [(f"tools/oracle/{f}", 0) for f in SOURCES]
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for rel, rows in files:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        lines.append(f"{digest} {rows} {rel}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> int:
    """Generate the fixtures."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    counts = {"cases.tsv": write_cases(args.date)}
    for typ, file in [(np.float64, "values.tsv"), (np.float32, "values_f32.tsv")]:
        table = build(typ, print)
        counts[file] = write(table, FIX / file, args.date)
    write_manifest(counts)
    print("fixtures written:", counts)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
