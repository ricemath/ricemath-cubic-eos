"""One-off: add the 12 rows to the API table of docs/python.md."""

from pathlib import Path

p = Path(__file__).resolve().parents[2] / "docs/python.md"
s = p.read_text()
rows = [
    ("alpha_derivs", "tuple of three floats"),
    ("pure_a_derivs", "tuple of three floats"),
    ("pressure_alpha", "float"),
    ("z_alpha", "float"),
    ("ln_phi_alpha", "tuple of two floats"),
    ("mixture_pressure_alpha", "float"),
    ("mixture_z_alpha", "float"),
    ("mixture_ln_phi_alpha", "tuple of floats (n values, then Z)"),
    ("ge_params", "tuple of two floats"),
    ("ge_ln_phi", "tuple of floats (n values)"),
    ("kij_value", "float"),
    ("pt_flash_stable", "`Flash` (fills `x`, `y`)"),
]
new = "".join(f"| `{n}`, `{n}_f32` | `rm_cubiceos_{n}` | {r} |\n" for n, r in rows)
k = "| `pt_flash`, `pt_flash_f32` | `rm_cubiceos_pt_flash` | `Flash` (fills `x`, `y`) |\n"
assert k in s
p.write_text(s.replace(k, k + new, 1))
