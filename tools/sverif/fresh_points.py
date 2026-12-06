"""Generate fresh SVERIF references; never calls the Rust library."""
from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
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
        row = list(raw)
        row[positions[name]] = row[positions[name]] * 1.00037 + 0.0000001
        if g.F.check(name, row) is None and g.keep(name, tuple(row)):
            selected.append(tuple(row))
        if len(selected) == 6:
            break
    return selected


def generate(g: ModuleType, date: str) -> None:
    """Round inputs per type, reject fixture duplicates, and enforce independent O/S agreement."""
    lines = [(f"# generator: tools/sverif/fresh_points.py {date} "
             f"mpmath {g.mpmath.__version__} upstream none"),
             "# X is repository numpy/scipy, not an external EOS implementation.",
             "type\tfunction\targs\to\tk\tx"]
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
                                         "-" if row.x is None else f"{row.x:.17g}")))
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n")
    print(f"Generated {len(lines) - 3} fresh scalar points")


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
