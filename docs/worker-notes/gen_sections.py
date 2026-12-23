"""One-off: write the 12 README sections for the alpha, excess-Gibbs and stable-flash functions."""

import io
import re
import sys
from contextlib import redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathcubiceos as eos  # noqa: E402

PYI = (ROOT / "python/pyrmathcubiceos/__init__.pyi").read_text()

PRE = """import pyrmathcubiceos as eos

methane = eos.Component(190.564, 4.5992e6, 0.01142)
butane = eos.Component(425.125, 3.796e6, 0.201)
"""
MIX = "mix = eos.Mixture(eos.Family.PR, (methane, butane))\nforms = [0.0, 0.0, 0.0, 0.0] * 2\n"
GE = (
    "comps = [methane, butane]\n"
    "zeros = [0.0] * 4\n"
    "x = [0.4, 0.6]\n"
    "t = 250.0\n"
    "ge = 8.314462618 * t * 0.3 * x[0] * x[1]\n"
    "ln_gamma = [0.3 * x[1] ** 2, 0.3 * x[0] ** 2]\n"
)

P = {
    "form": ("int", "none", "alpha form code", "0 Soave, 1 Twu, 2 Mathias-Copeman"),
    "f1": ("float", "none", "first parameter of the form", "finite; 0 for form 0"),
    "f2": ("float", "none", "second parameter of the form", "finite; 0 for form 0"),
    "f3": ("float", "none", "third parameter of the form", "finite; 0 for form 0"),
    "tc": ("float", "K", "critical temperature", "finite temperature > 0"),
    "t": ("float", "K", "temperature", "finite temperature > 0"),
    "family": ("int", "none", "equation family", "any Family value"),
    "comp": ("Component", "none", "the substance", "tc > 0 K, pc > 0 Pa, omega in [-1, 3]"),
    "v": ("float", "m³/mol", "molar volume", "finite volume larger than the co-volume b"),
    "p": ("float", "Pa", "pressure", "finite pressure > 0"),
    "phase": ("int", "none", "root to choose", "any Phase value"),
    "mix": ("Mixture", "none", "the mixture", "a Mixture"),
    "forms": ("list[float]", "none", "four numbers for each component", "form code, f1, f2, f3"),
    "x": ("list[float]", "none", "mole fractions", "n finite entries >= 0 with a sum > 0"),
    "method": ("int", "none", "mixing rule code", "0 van der Waals, 1 Huron-Vidal, 2 Wong-Sandler"),
    "comps": ("list[Component]", "none", "the substances", "n components"),
    "ka": ("list[float]", "none", "constant part of kij", "n*n finite entries"),
    "kb": ("list[float]", "none", "part of kij that grows with T", "n*n finite entries"),
    "kc": ("list[float]", "none", "part of kij that falls with T", "n*n finite entries"),
    "ge": ("float", "J/mol", "molar excess Gibbs energy", "finite"),
    "ln_gamma": ("list[float]", "none", "log activity coefficients", "n finite entries"),
    "n": ("int", "none", "component count", "n >= 1"),
    "i": ("int", "none", "row index", "0 <= i < n"),
    "j": ("int", "none", "column index", "0 <= j < n"),
    "z": ("list[float]", "none", "feed amounts", "n finite entries >= 0, finite sum > 0"),
    "work": ("list[float]", "none", "scratch list", "n*n + 12*n + 1 floats"),
    "y": ("list[float]", "none", "vapor amounts", "list that the call fills, n + 1 entries"),
}

F = {
    "alpha_derivs": (
        "Gives the temperature function alpha and its first two derivatives. Use it to check an alpha form.",
        "`tuple[float, float, float]`. Alpha, d(alpha)/dT in 1/K and d²(alpha)/dT² in 1/K².",
        "Selects the form and evaluates it with its derivatives at T/Tc.",
        "eos.alpha_derivs(0, 0.0, 0.0, 0.0, 190.564, 250.0)",
        "",
    ),
    "pure_a_derivs": (
        "Gives a pure substance attraction and its two temperature derivatives for a chosen alpha form.",
        "`tuple[float, float, float]`. a in Pa m⁶/mol², da/dT and d²a/dT².",
        "Multiplies the critical attraction by alpha and by its derivatives.",
        "eos.pure_a_derivs(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0)",
        "",
    ),
    "pressure_alpha": (
        "Finds the pressure of a pure fluid at a temperature and a molar volume with a chosen alpha form.",
        "`float`. Pressure in Pa.",
        "Evaluates the cubic equation with the attraction of the chosen alpha form.",
        "eos.pressure_alpha(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0, 1e-3)",
        "",
    ),
    "z_alpha": (
        "Finds the compressibility factor of a pure fluid with a chosen alpha form.",
        "`float`. The dimensionless compressibility factor Z.",
        "Solves the cubic for Z and selects the root of the phase.",
        "eos.z_alpha(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0, 1e6, eos.Phase.VAPOR)",
        "",
    ),
    "ln_phi_alpha": (
        "Finds the log fugacity coefficient of a pure fluid with a chosen alpha form.",
        "`tuple[float, float]`. The log fugacity coefficient and Z, both without a unit.",
        "Solves the cubic for Z and applies the residual-property formula.",
        "eos.ln_phi_alpha(eos.Family.PR, 0, 0.0, 0.0, 0.0, methane, 250.0, 1e6, eos.Phase.VAPOR)",
        "",
    ),
    "mixture_pressure_alpha": (
        "Finds the pressure of a mixture with an alpha form for each component.",
        "`float`. Pressure in Pa.",
        "Mixes the attraction of each component and evaluates the cubic equation.",
        "eos.mixture_pressure_alpha(mix, forms, [0.4, 0.6], 250.0, 1e-3)",
        MIX,
    ),
    "mixture_z_alpha": (
        "Finds the compressibility factor of a mixture with an alpha form for each component.",
        "`float`. The dimensionless compressibility factor Z.",
        "Mixes the attraction, solves the cubic and selects the root of the phase.",
        "eos.mixture_z_alpha(mix, forms, [0.4, 0.6], 250.0, 1e6, eos.Phase.VAPOR)",
        MIX,
    ),
    "mixture_ln_phi_alpha": (
        "Finds the log fugacity coefficient of each component of a mixture with an alpha form for each component.",
        "`tuple[float, ...]`. One log fugacity coefficient for each component, without a unit.",
        "Mixes the attraction, solves the cubic and applies the mixture fugacity formula.",
        "eos.mixture_ln_phi_alpha(mix, forms, [0.4, 0.6], 250.0, 1e6, eos.Phase.VAPOR)",
        MIX,
    ),
    "ge_params": (
        "Finds the mixture attraction and co-volume from an excess Gibbs energy and a mixing rule.",
        "`tuple[float, float]`. a in Pa m⁶/mol² and b in m³/mol.",
        "Applies the chosen mixing rule: van der Waals, Huron-Vidal or Wong-Sandler.",
        "eos.ge_params(1, eos.Family.PR, comps, zeros, zeros, zeros, x, t, ge, ln_gamma)",
        GE,
    ),
    "ge_ln_phi": (
        "Finds the log fugacity coefficient of each component with an excess-Gibbs mixing rule.",
        "`tuple[float, ...]`. One log fugacity coefficient for each component, without a unit.",
        "Applies the chosen mixing rule and the fugacity formula of the cubic equation.",
        "eos.ge_ln_phi(1, eos.Family.PR, comps, zeros, zeros, zeros, x, t, 1e6, 1, ge, ln_gamma)",
        GE,
    ),
    "kij_value": (
        "Gives the pair interaction value at a temperature from the constants a, b and c.",
        "`float`. The value a + b T + c / T of the pair; 0 on the diagonal.",
        "Reads the three tables at the pair and sums the three terms.",
        "eos.kij_value(2, [0.0, 0.03, 0.03, 0.0], [0.0, 1e-4, 1e-4, 0.0], [0.0, 2.0, 2.0, 0.0], 0, 1, 300.0)",
        "",
    ),
    "pt_flash_stable": (
        "Finds how a feed divides into liquid and vapor at a set pressure and temperature, after a stability test.",
        "`Flash`. The class `Flash` has the fields `v`, `z_liquid`, `z_vapor`, `phase` and `iterations`; the call writes x and y. A single phase gives a NaN vapor fraction.",
        "Tests stability with Wilson trials, then minimizes the Gibbs energy of the split.",
        "eos.pt_flash_stable(mix, [0.4, 0.6], 250.0, 3e6, [0.0] * 40, x, y)",
        MIX + "x, y = [0.0] * 3, [0.0] * 3\n",
    ),
}

ERR = {
    "InvalidInputError": (
        "an input breaks a stated rule. Correct the input that breaks a limit in the Inputs table."
    ),
    "NoValueError": "no finite result exists for these inputs. Change the state or the substance values.",
}


def signature(name: str) -> str:
    m = re.search(rf"^def {name}\((.*?)\) -> (.*?): \.\.\.$", PYI, re.DOTALL | re.MULTILINE)
    assert m, name
    return m.group(0)


def section(name: str) -> str:
    plain, result, method, call, setup = F[name]
    sig = signature(name)
    params = re.findall(r"(\w+): ", sig.split(") ->")[0])
    rows = "\n".join(
        f"  | `{p}` | `{P[p][0]}` | {P[p][1]} | {P[p][2]} | {P[p][3]} |" for p in params
    )
    code = PRE + setup + "\nprint(" + call + ")\n"
    buf = io.StringIO()
    with redirect_stdout(buf):
        exec(code, {})  # noqa: S102
    out = buf.getvalue()
    errs = [f"  - `InvalidInputError` (also a `ValueError`): {ERR['InvalidInputError']}"]
    errs.append(f"  - `NoValueError` (also an `ArithmeticError`): {ERR['NoValueError']}")
    if name == "pt_flash_stable":
        errs.append(
            "  - `NoConvergenceError` (also an `ArithmeticError`): the solver did not finish in "
            "its step limit. Change the state, for example move away from the critical point."
        )
    ind = "\n".join(("  " + ln) if ln else "" for ln in sig.splitlines())
    ex = "\n".join(("  " + ln) if ln else "" for ln in code.splitlines())
    return f"""### `{name}`

- **In plain words:** {plain}

- **Call:**

  ```pyi
{ind}
  ```

  The form `{name}_f32` has the same arguments and calculates in 32-bit floating point.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
{rows}
- **Result:** {result}
- **Errors:**

{chr(10).join(errs)}
- **Example:**

  ```python
{ex}
  ```

  The example prints:

  ```text
  {out.rstrip()}
  ```
- **Method:** {method}

"""


def main() -> None:
    names = list(F)
    readme = ROOT / "python/README.md"
    text = readme.read_text()
    index = "".join(f"- [`{n}`](#{n})\n" for n in names)
    text = text.replace("- [`dew_pressure`](#dew_pressure)\n", "- [`dew_pressure`](#dew_pressure)\n" + index, 1)
    body = "".join(section(n) for n in names)
    text = text.replace("## Errors\n", body + "## Errors\n", 1)
    readme.write_text(text)


main()
