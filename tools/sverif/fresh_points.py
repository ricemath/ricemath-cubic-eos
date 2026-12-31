"""Generate fresh SVERIF references; never calls the Rust library."""
from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import runpy
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> ModuleType:
    """Load an authorized repository oracle module."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools/oracle" / f"{name}.py")
    if spec is None or spec.loader is None:
        raise ImportError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def candidates(g: ModuleType, name: str) -> list:
    """Select inputs without consulting library results; constants have no fresh inputs."""
    if name in {"omega_a", "omega_b", "rachford_rice"}:
        return []
    positions = {"m_factor": 1, "alpha": 2, "pure_a": 4, "pure_da_dt": 4,
                 "pure_b": 1, "mixture_params": 2, "z_roots": 1, "z_phase": 1,
                 "ln_phi": 2, "residual_enthalpy": 2, "residual_entropy": 2,
                 "residual_gibbs": 2, "pressure": 2, "translated_volume": 1,
                 "ln_phi_shift": 1, "phase_compositions": 1, "pt_flash": 2,
                 "wilson_k": 3, "wilson_ln_k": 3, "wilson_pressure": 3}
    selected = []
    grid = g.GRIDS[name]
    for raw in (grid[i * (len(grid) - 1) // 5] for i in range(6)):
        row = [*raw[:3], 1] if name == "z_roots" else list(raw)
        row[positions[name]] = row[positions[name]] * 1.00037 + 0.0000001
        if g.F.check(name, row) is None and g.keep(name, tuple(row)):
            counts = {"mixture_params": lambda row=row: 3 + len(g.CASES[int(row[1])]["x"]),
                      "ln_phi": lambda row=row: len(g.CASES[int(row[1])]["x"]),
                      "phase_compositions": lambda row=row: 2 * len(g.CASES[int(row[0])]["x"]),
                      "pt_flash": lambda row=row: 4 + 2 * len(g.CASES[int(row[1])]["x"])}
            count = counts[name]() if name in counts else 1
            if name == "z_roots":
                with g.mpmath.workdps(80):
                    count = 1 + len(g.F.roots_o(int(row[0]), g.F.m(row[1]), g.F.m(row[2])))
            for i in range(count):
                item = row.copy()
                if name in counts or name == "z_roots":
                    item[-1] = i
                selected.append(tuple(item))
    return selected


def generate(g: ModuleType, date: str) -> None:
    """Round inputs per type, reject fixture duplicates, and enforce independent O/S agreement."""
    lines = [(f"# generator: tools/sverif/fresh_points.py {date} "
             f"mpmath {g.mpmath.__version__} upstream none"),
             "# X is repository numpy/scipy, not an external EOS implementation.",
             "type\tfunction\targs\to\tk\tx\tscale"]
    for typ, label, fixture in ((g.np.float64, "f64", "values.tsv"),
                                (g.np.float32, "f32", "values_f32.tsv")):
        original, bounds = set(), {}
        for line in (ROOT / "tests/fixtures" / fixture).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            cells = line.split("\t")
            original.add((cells[0], tuple(float(v) for v in cells[1:8] if v != "-")))
            if cells[8] == "-":
                bounds[cells[0]] = max(bounds.get(cells[0], 0), float(cells[11]))
        table = g.Table(typ)
        for name in g.GRIDS:
            for raw in candidates(g, name):
                args = g.in_type(typ, raw)
                assert (name, args) not in original
                if name == "ln_phi":
                    f, cid, t, p, z, i = args
                    with g.mpmath.workdps(80):
                        o, other = (fn(int(f), g.CASES[int(cid)], (t, p), g.F.m(z))[int(i)]
                                    for fn in (g.F.ln_phi_o, g.F.ln_phi_s))
                        assert abs(o - other) <= g.mpmath.mpf("1e-40") * abs(o)
                    row = g.Row(name, args, o=float(o))
                else:
                    row = g.value_row(table, name, args)
                assert row.error is None
                lines.append("\t".join((label, name, ",".join(f"{v:.17g}" for v in args),
                                         f"{row.o:.17g}", f"{bounds[name]:.0f}",
                                         "-" if row.x is None else f"{row.x:.17g}", "-")))
        lines.extend(wilson_flash_rows(g, typ, label))
        lines.extend(wilson_saturation_rows(g, typ, label))
        lines.extend(d2a_rows(g, typ, label))
        extended = runpy.run_path(str(Path(__file__).with_name("extended_points.py")))
        lines.extend(extended["generate"](g, typ, label))
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(lines) + "\n")


WILSON_FLASH_TP = ((150.0, 2e5), (180.0, 1e5), (250.0, 1e6), (320.0, 8e5),
                   (400.0, 3e6), (600.0, 1e7))


def mixture_cases(typ: type) -> list[tuple[int, dict]]:
    """Return the first four multi-component cases with every value rounded to the type."""
    cases: dict[int, dict] = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        key, field, values = line.split("\t")
        if values != "-":
            cases.setdefault(int(key), {})[field] = [float(typ(float(v)))
                                                     for v in values.split(",")]
    return [(k, c) for k, c in cases.items() if len(c.get("tc", [])) >= 2][:4]


def wilson_flash_rows(g: ModuleType, typ: type, label: str) -> list[str]:
    """Emit every element of the Wilson flash outputs (v, K, x, y) at fresh (T, P) inputs.

    Index 0 is the vapor fraction; 1..n are K; n+1..2n are x; 2n+1..3n are y. Route O works at
    50 digits and route S at 90 digits; a row is written only when they agree to 1e-40.
    Route X is the float64 brentq form. The bound column k scales eps*max(|o|, 1), as in the
    Wilson flash fixture. Only two-phase points are kept (the Rust function contract).
    """
    w = sys.modules["gen_wilson_flash"]
    out = []
    for key, case in mixture_cases(typ):
        for t0, p0 in WILSON_FLASH_TP:
            t, p = (float(typ(v * 1.00037)) for v in (t0, p0))
            with g.mpmath.workdps(50):
                o = w.evaluate(case, g.mpmath.mpf(t), g.mpmath.mpf(p), mp_mode=True)
                o_mp = [o[0], *o[1], *o[2], *o[3]]
            with g.mpmath.workdps(90):
                s = w.evaluate(case, g.mpmath.mpf(t), g.mpmath.mpf(p), mp_mode=True)
                s_mp = [s[0], *s[1], *s[2], *s[3]]
            if min(o[1]) >= 1 or max(o[1]) <= 1:
                continue
            with g.mpmath.workdps(90):
                # the generator returns the vapor fraction as a float: compare it at 1e-15
                for i, (a, b) in enumerate(zip(o_mp, s_mp, strict=True)):
                    tol = g.mpmath.mpf("1e-15" if i == 0 else "1e-40")
                    assert abs(g.mpmath.mpf(a) - b) <= tol * max(abs(b), 1)
            try:
                xr = w.evaluate(case, t, p)
                x_vals = [xr[0], *xr[1], *xr[2], *xr[3]]
            except ZeroDivisionError:  # the float bracket end is a pole: no route X here
                x_vals = [float("nan")] * len(s_mp)
            for i, (ov, xv) in enumerate(zip(s_mp, x_vals, strict=True)):
                of = float(ov)
                xs = f"{float(xv):.17g}" if abs(float(xv) - of) <= 1e-9 * max(abs(of), 1) else "-"
                out.append(f"{label}\twilson_flash\t{key},{t:.17g},{p:.17g},{i}\t"
                           f"{of:.17g}\t{32 if i == 0 else 64}\t{xs}\t-")
    vapor = []
    for text in out:
        cells = text.split("\t")
        args = cells[2].split(",")
        if int(args[3]) <= len(dict(mixture_cases(typ))[int(args[0])]["tc"]):
            cells[1] = "wilson_vapor_fraction"
            if int(args[3]) == 0:
                cells[4] = "32"
            vapor.append("\t".join(cells))
    return out + vapor


def fixture_k(name: str, label: str) -> int:
    """Return the largest bound k of one function in its tests/data fixture (unchanged bound)."""
    stem = "mixing_d2a" if name == "mixture_d2a_dt2" else "wilson_saturation"
    suffix = "" if label == "f64" else "_f32"
    text = (ROOT / "tests/data" / f"{stem}{suffix}.tsv").read_text()
    return max(int(cells[6]) for cells in (line.split("\t") for line in text.splitlines())
               if cells[0] == name and len(cells) > 6 and cells[6] != "-")


WILSON_SAT_ARGS = {"pressure": (150.0, 300.0, 600.0), "temperature": (1e4, 1e6, 1e7)}


def wilson_saturation_rows(g: ModuleType, typ: type, label: str) -> list[str]:
    """Emit the four Wilson saturation functions at fresh arguments.

    Route O runs at 50 digits and route S at 90 digits; a row is written only when they agree
    to 1e-40. The bound k is the fixture bound of the function; the scale is |o|.
    """
    w = sys.modules["gen_wilson_saturation"]
    out = []
    for name in w.FUNCTIONS:
        dew, temperature = "dew" in name, "temperature" in name
        k = fixture_k(name, label)
        for key, case in mixture_cases(typ):
            for a0 in WILSON_SAT_ARGS["temperature" if temperature else "pressure"]:
                arg = float(typ(a0 * 1.00037))
                with g.mpmath.workdps(50):
                    o = w.oracle(case, arg, dew=dew, temperature=temperature)
                with g.mpmath.workdps(90):
                    s = w.oracle(case, arg, dew=dew, temperature=temperature)
                    assert abs(o - s) <= g.mpmath.mpf("1e-40") * abs(s)
                x = w.reference_x(case, arg, dew=dew, temperature=temperature)
                of = float(s)
                xs = f"{x:.17g}" if abs(x - of) <= 1e-9 * abs(of) else "-"
                out.append(f"{label}\t{name}\t{key},{arg:.17g}\t{of:.17g}\t{k}\t{xs}\t-")
    return out


def rounded_case(value: object, typ: type) -> object:
    """Round every number of a case to the type, keeping its structure."""
    if isinstance(value, dict):
        return {k: rounded_case(v, typ) for k, v in value.items()}
    if isinstance(value, list | tuple):
        return [rounded_case(v, typ) for v in value]
    if isinstance(value, float):
        return float(typ(value))
    return value


def d2a_scale(f: ModuleType, fam: int, case: dict, temp: float) -> float:
    """Return the sum of |terms| of the d2a/dT2 double sum (the fixture scale without |o|)."""
    mp = sys.modules["gen_fixtures"].mpmath
    with mp.workdps(60):
        xs = f.fractions(case["x"])
        tt = f.m(temp)
        oa, _ = f.omegas_o(fam)
        sq, one, two = [], [], []
        for tc, pc, om in f.comps(case):
            root = mp.sqrt(oa * (f.gas() * tc) ** 2 / pc)
            mm = f.m_o(fam, om)
            st = mp.sqrt(tt / tc)
            sq.append(root * (1 + mm * (1 - st)))
            one.append(-root * mm / (2 * tc * st))
            two.append(root * mm / (4 * tt * tc * st))
        n = len(xs)
        return float(mp.fsum(
            abs(xs[i] * xs[j] * (1 - f.kij_of(case, i, j))
                * (two[i] * sq[j] + 2 * one[i] * one[j] + sq[i] * two[j]))
            for i in range(n) for j in range(n)))


def d2a_rows(g: ModuleType, typ: type, label: str) -> list[str]:
    """Emit mixture_d2a_dt2 at fresh temperatures for every family and cases 1 to 8.

    Route O runs at 60 digits and route S at 90 digits; a row is written only when they agree
    to 1e-40. Case values are rounded to the type. The bound is the fixture k times eps times
    the fixture scale |o| + sum |terms|, written in the scale column.
    """
    d = sys.modules["gen_mixing_d2a"]
    k = fixture_k("mixture_d2a_dt2", label)
    out = []
    for fam in range(4):
        for cid in range(1, 9):
            case = rounded_case(g.CASES[cid], typ)
            assert isinstance(case, dict)
            for t0 in (100.0, 300.0, 800.0):
                t = float(typ(t0 * 1.00037))
                o = d.d2_o(fam, case, t)
                scale = abs(float(o)) + d2a_scale(g.F, fam, case, t)
                with g.mpmath.workdps(90):
                    # route S: the second derivative of the route S mixture a(T) (double sum)
                    s = g.mpmath.diff(lambda tt, c=case, f=fam: g.F.mix_s(f, c, tt)[0],
                                      g.mpmath.mpf(t), 2)
                    assert abs(o - s) <= g.mpmath.mpf("1e-40") * max(abs(o), scale)
                x = d.route_x(fam, case, t)
                of = float(o)
                xs = f"{x:.17g}" if abs(x - of) <= 1e-6 * abs(of) else "-"
                out.append(f"{label}\tmixture_d2a_dt2\t{fam},{cid},{t:.17g}\t{of:.17g}\t{k}"
                           f"\t{xs}\t{scale:.17g}")
    return out


def main() -> None:
    """Use installed reference packages and report unavailable upstream sources explicitly."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error("SKIPPED: PROVENANCE.md authorizes no external EOS source code")
    g = load("gen_fixtures")
    for name in ("gen_mix_saturation", "gen_mixing_d2a", "gen_pure_saturation",
                 "gen_stability", "gen_wilson_flash", "gen_wilson_saturation"):
        load(name)
    generate(g, str(dt.datetime.now(dt.UTC).date()))


if __name__ == "__main__":
    main()
