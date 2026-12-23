#!/usr/bin/env python3
"""Writes the sections of docs/c-api.md for the alpha and excess-Gibbs exports.

It reads the prototypes from the C header, builds each example on the static
library, runs it, and puts the printed output under the example. Run it from the
repository root after `cargo build -p ricemath-cubic-eos-capi`.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = (ROOT / "capi/include/ricemath_cubiceos.h").read_text()
PAGE = ROOT / "docs/c-api.md"
LIB = ROOT / "target/debug/libricemath_cubic_eos_capi.a"
WORK = ROOT / "target/alpha-pages"

P = {
    "form": ("int32_t", "code", "Alpha form: 0 Redlich-Kwong 1949, 1 Twu, 2 Mathias-Copeman.", "0, 1 or 2."),
    "family": ("int32_t", "code", "Equation family.", "A family code of the header."),
    "method": ("int32_t", "code", "Mixing rule: 0 asymmetric van der Waals, 1 Huron-Vidal, 2 Wong-Sandler.", "0, 1 or 2."),
    "f1": ("double", "no unit", "First form constant (Twu L, Mathias-Copeman c1).", "Finite. Not used by form 0."),
    "f2": ("double", "no unit", "Second form constant (Twu M, Mathias-Copeman c2).", "Finite. Not used by form 0."),
    "f3": ("double", "no unit", "Third form constant (Twu N, Mathias-Copeman c3).", "Finite. Not used by form 0."),
    "tc": ("double", "K", "Critical temperature.", "Finite and greater than 0."),
    "t": ("double", "K", "Temperature.", "Finite and greater than 0."),
    "p": ("double", "Pa", "Pressure.", "Finite and greater than 0."),
    "v": ("double", "m3/mol", "Molar volume.", "Finite and greater than 0."),
    "phase": ("int32_t", "code", "Phase choice: 0 liquid, 1 vapor, 2 stable.", "0, 1 or 2."),
    "comp": ("const rm_cubiceos_component *", "see fields", "One component: tc, pc and omega.", "Not null."),
    "comps": ("const rm_cubiceos_component *", "see fields", "Components.", "Not null. At most 64."),
    "comps_len": ("size_t", "count", "Number of components.", "At most 64."),
    "mixture": ("const rm_cubiceos_mixture *", "see fields", "Mixture: components, optional kij matrix and family.", "Not null. At most 64 components."),
    "forms": ("const double *", "no unit", "Four values per component: form code, f1, f2, f3.", "Not null. Length is 4 times the component count."),
    "forms_len": ("size_t", "count", "Number of entries of `forms`.", "4 times the component count."),
    "x": ("const double *", "no unit", "Mole fractions.", "Not null. Finite, nonnegative, positive sum."),
    "x_len": ("size_t", "count", "Number of entries of `x`.", "Equals the component count."),
    "ka": ("const double *", "no unit", "A part of kij = A + B t + C / t, n by n.", "Not null. Symmetric, zero diagonal."),
    "kb": ("const double *", "1/K", "B part of kij, n by n.", "Not null. Same size as `ka`."),
    "kc": ("const double *", "K", "C part of kij, n by n.", "Not null. Same size as `ka`."),
    "k_len": ("size_t", "count", "Number of entries of each of `ka`, `kb` and `kc`.", "n times n."),
    "ge": ("double", "J/mol", "Excess Gibbs energy of the mixture.", "Finite. Not used by method 0."),
    "ln_gamma": ("const double *", "no unit", "Natural log of the activity coefficients.", "Not null. Finite."),
    "ln_gamma_len": ("size_t", "count", "Number of entries of `ln_gamma`.", "Equals the component count."),
    "n": ("size_t", "count", "Matrix size.", "Greater than 0, at most 64."),
    "i": ("size_t", "index", "Row of the pair.", "Less than `n`."),
    "j": ("size_t", "index", "Column of the pair.", "Less than `n`."),
    "out": ("double *", "see Result", "Result.", "Not null. Written only when the code is 0."),
    "out_len": ("size_t", "count", "Number of entries of `out`.", "At least the component count plus 1."),
    "detail": ("rm_cubiceos_error_detail *", "no unit", "Caller-owned error detail.", "May be null. If not null, written once on every outcome."),
}

GE = ("const double ka[4] = {0, 0.02, 0.02, 0};\n"
      "const double kb[4] = {0, 0, 0, 0};\n"
      "const double kc[4] = {0, 0, 0, 0};\n"
      "const double lg[2] = {0.1, 0.05};\n"
      "double out[3] = {0.0, 0.0, 0.0};\n")
FORMS = "const double forms[8] = {1, 0.45, 0.9, 1.2, 2, 0.6, 0.1, 0.05};\ndouble out[3] = {0.0, 0.0, 0.0};\n"

# name: (plain words, result, example code, print line)
S = {
    "alpha_derivs": ("Gives the attraction multiplier of an alpha form and its first two temperature derivatives. Use it to check an alpha form alone.",
        "Three values in `out`: alpha, d alpha/dT and d2 alpha/dT2.",
        "double out[3] = {0.0, 0.0, 0.0};\nint32_t code = rm_cubiceos_alpha_derivs(2, 0.6, 0.1, 0.05, 190.564, 150, out, NULL);\nprintf(\"%d %.15g %.15g %.15g\\n\", (int)code, out[0], out[1], out[2]);"),
    "pure_a_derivs": ("Gives the attraction term of one component with an alpha form, with its first two temperature derivatives.",
        "Three values in `out`: a(T) in Pa m6/mol2, da/dT and d2a/dT2.",
        "double out[3] = {0.0, 0.0, 0.0};\nint32_t code = rm_cubiceos_pure_a_derivs(RM_CUBICEOS_FAMILY_PR, 1, 0.45, 0.9, 1.2, &c[0], 150, out, NULL);\nprintf(\"%d %.15g %.15g %.15g\\n\", (int)code, out[0], out[1], out[2]);"),
    "pressure_alpha": ("Gives the pressure of one component at a temperature and molar volume with an alpha form.",
        "Pressure in Pa in `out[0]`.",
        "double out = 0.0;\nint32_t code = rm_cubiceos_pressure_alpha(RM_CUBICEOS_FAMILY_SRK, 0, 0, 0, 0, &c[0], 150, 1e-3, &out, NULL);\nprintf(\"%d %.15g\\n\", (int)code, out);"),
    "z_alpha": ("Gives the compressibility factor of one component with an alpha form.",
        "Compressibility factor in `out[0]`.",
        "double out = 0.0;\nint32_t code = rm_cubiceos_z_alpha(RM_CUBICEOS_FAMILY_PR, 2, 0.6, 0.1, 0.05, &c[0], 150, 1e6, RM_CUBICEOS_PHASE_STABLE, &out, NULL);\nprintf(\"%d %.15g\\n\", (int)code, out);"),
    "ln_phi_alpha": ("Gives the log fugacity coefficient and the compressibility factor of one component with an alpha form.",
        "Two values in `out`: ln phi and Z.",
        "double out[2] = {0.0, 0.0};\nint32_t code = rm_cubiceos_ln_phi_alpha(RM_CUBICEOS_FAMILY_PR, 1, 0.45, 0.9, 1.2, &c[0], 150, 1e6, RM_CUBICEOS_PHASE_STABLE, out, NULL);\nprintf(\"%d %.15g %.15g\\n\", (int)code, out[0], out[1]);"),
    "mixture_pressure_alpha": ("Gives the pressure of a mixture when each component has its own alpha form.",
        "Pressure in Pa in `out[0]`.",
        FORMS + "int32_t code = rm_cubiceos_mixture_pressure_alpha(&m, forms, 8, z, 2, 250, 1e-3, out, NULL);\nprintf(\"%d %.15g\\n\", (int)code, out[0]);"),
    "mixture_z_alpha": ("Gives the compressibility factor of a mixture when each component has its own alpha form.",
        "Compressibility factor in `out[0]`.",
        FORMS + "int32_t code = rm_cubiceos_mixture_z_alpha(&m, forms, 8, z, 2, 250, 3e6, RM_CUBICEOS_PHASE_STABLE, out, NULL);\nprintf(\"%d %.15g\\n\", (int)code, out[0]);"),
    "mixture_ln_phi_alpha": ("Gives the log fugacity coefficients of a mixture when each component has its own alpha form.",
        "The ln phi of each component in `out`, then Z in `out[n]`.",
        FORMS + "int32_t code = rm_cubiceos_mixture_ln_phi_alpha(&m, forms, 8, z, 2, 250, 3e6, RM_CUBICEOS_PHASE_STABLE, out, 3, NULL);\nprintf(\"%d %.15g %.15g %.15g\\n\", (int)code, out[0], out[1], out[2]);"),
    "ge_params": ("Gives the mixture parameters a and b from an excess-Gibbs mixing rule. Method 0 needs no excess energy.",
        "Two values in `out`: a in Pa m6/mol2 and b in m3/mol.",
        GE + "int32_t code = rm_cubiceos_ge_params(1, RM_CUBICEOS_FAMILY_PR, c, 2, ka, kb, kc, 4, z, 2, 250, -150.0, lg, 2, out, NULL);\nprintf(\"%d %.15g %.15g\\n\", (int)code, out[0], out[1]);"),
    "ge_ln_phi": ("Gives the log fugacity coefficients of a mixture with an excess-Gibbs mixing rule.",
        "The ln phi of each component in `out`.",
        GE + "int32_t code = rm_cubiceos_ge_ln_phi(1, RM_CUBICEOS_FAMILY_PR, c, 2, ka, kb, kc, 4, z, 2, 250, 3e6, RM_CUBICEOS_PHASE_STABLE, -150.0, lg, 2, out, 2, NULL);\nprintf(\"%d %.15g %.15g\\n\", (int)code, out[0], out[1]);"),
    "kij_value": ("Gives the binary interaction parameter of one pair at a temperature, from kij = A + B t + C / t.",
        "kij in `out[0]`.",
        "const double ka[4] = {0, 0.02, 0.02, 0};\nconst double kb[4] = {0, 0.0001, 0.0001, 0};\nconst double kc[4] = {0, 1.0, 1.0, 0};\ndouble out = 0.0;\nint32_t code = rm_cubiceos_kij_value(2, ka, kb, kc, 4, 0, 1, 250, &out, NULL);\nprintf(\"%d %.15g\\n\", (int)code, out);"),
}


def prototypes(name):
    pat = re.compile(r"^int32_t rm_cubiceos_%s(_f32)?\((.*)\);$" % name, re.M)
    return [m.group(0) for m in pat.finditer(HEADER)]


def params(proto):
    inner = proto[proto.index("(") + 1: proto.rindex(")")]
    names = []
    for part in inner.split(","):
        names.append(re.findall(r"[A-Za-z_0-9]+", part)[-1])
    return names


def run(code):
    setup = re.search(r"<!-- shared setup of the examples -->\n```c\n(.*?)\n```", PAGE.read_text(), re.S).group(1)
    pad = lambda t, by: "\n".join(by + l if l else l for l in t.splitlines())
    src = ('#include "ricemath_cubiceos.h"\n#include <stdio.h>\n\nint main(void)\n{\n'
           + pad(setup, "    ") + "\n    {\n" + pad(code, "        ") + "\n    }\n    return 0;\n}\n")
    WORK.mkdir(parents=True, exist_ok=True)
    f = WORK / "e.c"
    f.write_text(src)
    subprocess.run(["cc", "-std=c99", "-Wall", "-Wno-unused-variable", "-pedantic", "-I", str(ROOT / "capi/include"),
                    str(f), str(LIB), "-ldl", "-lpthread", "-lm", "-o", str(WORK / "e")], check=True)
    return subprocess.run([str(WORK / "e")], check=True, capture_output=True, text=True).stdout.rstrip("\n")


def section(name):
    plain, result, code = S[name]
    protos = prototypes(name)
    ps = params(protos[0])
    rows = "\n".join("| `%s` | `%s` | %s | %s | %s |" % ((p,) + (P[p][0], P[p][1], P[p][2], P[p][3])) for p in ps)
    out = run(code)
    return f"""### `{name}`

- **In plain words:** {plain}

- **Call:**

```c
{chr(10).join(protos)}
```
  The `_f32` form has the same arguments with `float` and the `_f32` structs.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
{rows}

- **Result:** Return value `int32_t`: 0 on success, or an error code. {result}

- **Errors:**

- `invalid_input` (kind 1): an input is outside its limits, for example a code that is not listed or a temperature that is not above 0. Read `detail->field` and correct that input.
- `null_pointer` (kind 4): a required pointer is null. Pass valid storage.
- Other kinds are in [Errors](#errors).

- **Example:**

```c
{code}
```

```text
{out}
```

"""


def main():
    page = PAGE.read_text()
    have = set(re.findall(r"^### `([a-z0-9_]+)`", page, re.M))
    new = [n for n in S if n not in have]
    if not new:
        print("nothing to add")
        return 0
    text = "".join(section(n) for n in new)
    rows = "".join("| [`rm_cubiceos_%s`](#%s) | %s |\n" % (n, n, S[n][0]) for n in new)
    page = page.replace("\n## Errors\n", "\n" + text.rstrip("\n") + "\n\n## Errors\n", 1)
    marker = "| [`rm_cubiceos_alpha`](#alpha) |"
    at = page.index(marker)
    end = page.index("\n", at) + 1
    page = page[:end] + rows + page[end:]
    PAGE.write_text(page)
    print("added", ", ".join(new))
    return 0


if __name__ == "__main__":
    sys.exit(main())
