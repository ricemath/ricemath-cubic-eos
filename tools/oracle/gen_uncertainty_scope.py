"""Generate the public-function scope table and 50-digit seam examples from local sources."""

from __future__ import annotations

import re
from pathlib import Path
from typing import Protocol, Self

import mpmath as mp


class MPFloat(Protocol):
    """Arithmetic needed by callbacks; mpmath creates its concrete type dynamically."""

    def __add__(self, _other: object) -> Self:
        """Add another number."""
        ...

    def __radd__(self, _other: object) -> Self:
        """Add to another number."""
        ...

    def __sub__(self, _other: object) -> Self:
        """Subtract another number."""
        ...

    def __rsub__(self, _other: object) -> Self:
        """Subtract from another number."""
        ...

    def __mul__(self, _other: object) -> Self:
        """Multiply by another number."""
        ...

    def __rmul__(self, _other: object) -> Self:
        """Multiply another number."""
        ...

    def __truediv__(self, _other: object) -> Self:
        """Divide by another number."""
        ...

    def __pow__(self, _other: object) -> Self:
        """Raise to a power."""
        ...

    def __abs__(self) -> Self:
        """Return the magnitude."""
        ...

    def __le__(self, _other: object) -> bool:
        """Compare magnitudes."""
        ...


ROOT = Path(__file__).resolve().parents[2]


def inventory() -> dict[str, str]:
    """Read public modules, inherent methods, and the exported Float trait."""
    modules = re.findall(
        r"^pub mod (\w+);", (ROOT / "src/lib.rs").read_text(), re.MULTILINE
    )
    entries = {}
    for module in (*modules, "float"):
        source = (ROOT / f"src/{module}.rs").read_text().split("#[cfg(test)]")[0]
        if module == "float":
            source = source.split("macro_rules!")[0]
        pattern = r"(?m)^(    fn |(?:    )?pub fn )(\w+)([^\{;]*)[\{;]"
        for match in re.finditer(pattern, source):
            owner = ""
            if match[1] == "    fn ":
                owner = "Float::"
            elif match[0].startswith("    "):
                owners = re.findall(
                    r"(?m)^impl(?:<.*>)?\s+(\w+)", source[: match.start()]
                )
                owner = owners[-1] + "::"
            entries[f"{module}::{owner}{match[2]}"] = match[3]
    entries["batch::batch_kernel"] = ""
    return entries


def classification(name: str, signature: str) -> tuple[str, str, str]:
    """Classify each explicit function by its arguments, output, and role."""
    short = name.rsplit("::", maxsplit=1)[-1]
    if name.startswith("batch::"):
        return "Not in scope: batch or kernel control", "See scalar counterpart", "None"
    if name.startswith("float::"):
        return (
            "Not in scope: arithmetic/conversion helper",
            "Float trait contract",
            "None",
        )
    if "::" in name.split("::", 1)[1]:
        return (
            "Not in scope: accessor, constructor or conversion helper",
            "Method rustdoc",
            "None",
        )
    if short in {"omega_a", "omega_b", "critical_work_size", "full_envelope_work_size"}:
        return (
            "Not in scope: exact family constant or integer workspace size",
            "Discrete family or size",
            "None",
        )
    if "&[" in signature or "&mut [" in signature or "impl Fn" in signature:
        return (
            "Not in scope: array, workspace or callback input",
            "Function rustdoc",
            "None",
        )
    limits = {
        "m_factor": "Finite omega in [-1, 3]",
        "alpha": "Finite omega in [-1, 3]; tr > 0; 1+m(1-sqrt(tr)) > 0",
        "pure_a": "C; T > 0; positive alpha base",
        "pure_da_dt": "C; T > 0; positive alpha base",
        "pure_b": "C",
        "alpha_derivs": "Tc,T > 0; finite form coefficients; MC base > 0",
        "pure_a_derivs": "C; T > 0; finite form coefficients; MC base > 0",
        "pressure_alpha": "C; T > 0; v > b; finite form coefficients; MC base > 0",
        "z_alpha": "C; T,P > 0; finite form coefficients; MC base > 0; root Z > B",
        "ln_phi_alpha": "C; T,P > 0; finite form coefficients; MC base > 0; root Z > B",
        "z_roots": "Finite A >= 0, B > 0; return real roots Z > B",
        "z_phase": "Finite A >= 0, B > 0; return selected root Z > B",
        "saturation_pressure": "C; 0 < T < Tc; positive alpha base; representable iterates",
        "saturation_z": "C; 0 < T < Tc; saturation solver converges",
        "saturation_temperature": "C; 0 < P < Pc; saturation solver converges",
        "ln_phi_shift": "Finite c; finite T,P > 0",
        "wilson_k": "C; finite T,P > 0",
        "wilson_ln_k": "C; finite T,P > 0",
        "wilson_pressure": "C; finite T > 0",
    }
    seams = {
        "m_factor": "P",
        "alpha": "P (propagated by alpha)",
        "pure_a": "P (scaled alpha)",
        "pure_da_dt": "P (temperature derivative)",
        "alpha_derivs": "M (all three fields)",
        "pure_a_derivs": "M (scaled by ac and Tc)",
        "pressure_alpha": "M (value field); rational pressure has no other interior seam",
        "z_alpha": "M (value field), R, G for stable phase",
        "ln_phi_alpha": "M (value field), R, G; L is algebraically identical",
        "z_roots": "R; root count changes at a fold",
        "z_phase": "R, G; L is algebraically identical",
        "saturation_pressure": "P through a(T); iteration guards I",
        "saturation_z": "P through a(T); root coalescence at excluded T=Tc; I",
        "saturation_temperature": "P through a(T); excluded P=Pc; I",
    }
    return (
        "In scope",
        limits[short],
        seams.get(short, "None: smooth throughout the valid open domain"),
    )


def numeric_seams() -> str:
    """Calculate limiting values and one-sided derivatives at formula switches."""
    w = mp.mpf("0.491")

    def low(x: MPFloat) -> MPFloat:
        return mp.mpf("0.37464") + mp.mpf("1.54226") * x - mp.mpf("0.26992") * x * x

    def high(x: MPFloat) -> MPFloat:
        return (
            mp.mpf("0.379642")
            + mp.mpf("1.48503") * x
            - mp.mpf("0.164423") * x * x
            + mp.mpf("0.016666") * x**3
        )

    tc, pc, t = mp.mpf(400), mp.mpf(4000000), mp.mpf(300)
    ac = mp.mpf("0.4572355289213822") * (mp.mpf("8.31446261815324") * tc) ** 2 / pc

    def al(m: MPFloat) -> MPFloat:
        return (1 + m * (1 - mp.sqrt(t / tc))) ** 2

    def da(m: MPFloat) -> MPFloat:
        return -ac * m * (1 + m * (1 - mp.sqrt(t / tc))) / (tc * mp.sqrt(t / tc))

    lines = [
        (
            "| P: function; varying omega | Left value | Right value | Right minus le"
            "ft | Left slope | Right slope | Typical output std_dev | Result |"
        ),
        "|---|---:|---:|---:|---:|---:|---:|---|",
    ]
    for name, transform, sigma in (
        ("m_factor", lambda x: x, mp.mpf("0.01")),
        ("alpha", al, mp.mpf("0.01")),
        ("pure_a", lambda m: ac * al(m), mp.mpf("0.01")),
        ("pure_da_dt", da, mp.mpf("0.0001")),
    ):
        left, right = transform(low(w)), transform(high(w))
        step = right - left
        verdict = "corner" if abs(step) <= sigma / 100 else "jump"
        nums = [
            left,
            right,
            step,
            mp.diff(lambda x, transform=transform: transform(low(x)), w),
            mp.diff(lambda x, transform=transform: transform(high(x)), w),
            sigma,
        ]
        lines.append(
            f"| {name} | "
            + " | ".join(str(mp.nstr(x, 18)) for x in nums)
            + f" | {verdict} |"
        )
    return mc_seams(lines)


def mc_seams(lines: list[str]) -> str:
    """Append Mathias-Copeman and stable logarithm seam values."""
    tc = mp.mpf(400)
    # MC one-sided polynomials in u, with all derivatives taken before evaluation at u=1.
    c1, c2, c3 = mp.mpf("0.7"), mp.mpf("0.2"), mp.mpf("0.1")

    def left(u: MPFloat) -> MPFloat:
        return (
            1
            + c1 * (1 - mp.sqrt(u))
            + c2 * (1 - mp.sqrt(u)) ** 2
            + c3 * (1 - mp.sqrt(u)) ** 3
        ) ** 2

    def right(u: MPFloat) -> MPFloat:
        return (1 + c1 * (1 - mp.sqrt(u))) ** 2

    lines.extend(
        [
            "",
            (
                "| M: alpha_derivs field; varying u=T/Tc, Tc=400 K | Left value | Right v"
                "alue | Step | Left slope | Right slope | Typical output std_dev | Result"
                " |"
            ),
            "|---|---:|---:|---:|---:|---:|---:|---|",
        ]
    )
    for order, sigma in (
        (0, mp.mpf("0.01")),
        (1, mp.mpf("0.0001")),
        (2, mp.mpf("0.000001")),
    ):
        lv, rv = (
            mp.diff(left, 1, order) / tc**order,
            mp.diff(right, 1, order) / tc**order,
        )
        nums = [
            lv,
            rv,
            rv - lv,
            mp.diff(left, 1, order + 1) / tc**order,
            mp.diff(right, 1, order + 1) / tc**order,
            sigma,
        ]
        verdict = "corner" if abs(rv - lv) <= sigma / 100 else "jump"
        lines.append(
            f"| order {order} | "
            + " | ".join(str(mp.nstr(x, 18)) for x in nums)
            + f" | {verdict} |"
        )
    lines.extend(
        [
            "",
            (
                "| L: logarithm switch; varying Z, B=0.01 | Step | Left slope | Right slo"
                "pe | Typical std_dev | Result |"
            ),
            "|---|---:|---:|---:|---:|---|",
        ]
    )
    for offset in (mp.mpf("0.5"), mp.mpf("1.5")):
        z = offset + mp.mpf("0.01")

        def f(x: MPFloat) -> MPFloat:
            return mp.log1p((x - 1) - mp.mpf("0.01"))

        def g(x: MPFloat) -> MPFloat:
            return mp.log(x - mp.mpf("0.01"))

        lines.append(
            f"| Z={mp.nstr(z)} | {mp.nstr(g(z) - f(z), 18)} | "
            f"{mp.nstr(mp.diff(f, z), 18)} | {mp.nstr(mp.diff(g, z), 18)} | "
            "0.01 | corner (smooth identity) |"
        )
    return "\n".join(lines)


def pr_m(w: MPFloat, *, heavy: bool) -> MPFloat:
    """Evaluate each side of the source PR78 polynomial."""
    if heavy:
        return (
            mp.mpf("0.379642")
            + mp.mpf("1.48503") * w
            - mp.mpf("0.164423") * w * w
            + mp.mpf("0.016666") * w**3
        )
    return mp.mpf("0.37464") + mp.mpf("1.54226") * w - mp.mpf("0.26992") * w * w


def saturation_state(t: MPFloat, w: MPFloat, *, heavy: bool) -> tuple[MPFloat, ...]:
    """Solve the two cubic roots and equal chemical potentials independently."""
    tc, pc = mp.mpf(400), mp.mpf(4000000)
    oa, ob = mp.mpf("0.4572355289213822"), mp.mpf("0.07779607390388846")
    q = oa / ob * tc / t * (1 + pr_m(w, heavy=heavy) * (1 - mp.sqrt(t / tc))) ** 2
    d = 2 * mp.sqrt(2)

    def polynomial(z: MPFloat, b: MPFloat) -> MPFloat:
        return (
            z**3
            - (1 - b) * z * z
            + (q * b - 3 * b * b - 2 * b) * z
            - (q * b * b - b * b - b**3)
        )

    def phi(z: MPFloat, b: MPFloat) -> MPFloat:
        return (
            z
            - 1
            - mp.log(z - b)
            - q / d * mp.log((z + (1 + mp.sqrt(2)) * b) / (z + (1 - mp.sqrt(2)) * b))
        )

    def equations(zl: MPFloat, zv: MPFloat, b: MPFloat) -> tuple[MPFloat, ...]:
        return polynomial(zl, b), polynomial(zv, b), phi(zl, b) - phi(zv, b)

    b0 = ob * tc / t * mp.exp(mp.mpf("5.373") * (1 + w) * (1 - tc / t))
    zl, zv, b = mp.findroot(equations, (b0 * mp.mpf("1.3"), mp.mpf("0.9"), b0))
    assert b > 0
    assert zl > b
    assert zv > zl
    return b * pc * t / (ob * tc), zl, zv


def inverse_saturation(w: MPFloat, target: MPFloat, *, heavy: bool) -> MPFloat:
    """Invert the independent saturation solution at fixed pressure."""
    return mp.findroot(
        lambda t: saturation_state(t, w, heavy=heavy)[0] - target,
        (mp.mpf(299), mp.mpf(301)),
    )


def tie_example() -> str:
    """Calculate the Gibbs tie and one-sided root slopes at fixed B."""
    b = mp.mpf("0.05")

    def equations(zl: MPFloat, zv: MPFloat, a: MPFloat) -> tuple[MPFloat, ...]:
        fl = zl**3 - (1 + b) * zl * zl + a * zl - a * b
        fv = zv**3 - (1 + b) * zv * zv + a * zv - a * b
        gl = zl - 1 - mp.log(zl - b) - a / zl
        gv = zv - 1 - mp.log(zv - b) - a / zv
        return fl, fv, gl - gv

    zl, zv, a = mp.findroot(equations, (mp.mpf("0.08"), mp.mpf("0.7"), mp.mpf("0.24")))
    sl = -(zv - b) / (3 * zv * zv - 2 * (1 + b) * zv + a)
    sr = -(zl - b) / (3 * zl * zl - 2 * (1 + b) * zl + a)
    return (
        f"G: stable van der Waals, B=0.05, increasing A; A={mp.nstr(a, 18)}"
        f", Z step={mp.nstr(zl - zv, 18)}, left slope={mp.nstr(sl, 18)}"
        f", right slope={mp.nstr(sr, 18)}; sigma_Z=0.01: jump."
    )


def equilibrium_seams() -> str:
    """Report representative root folds and propagated saturation PR78 jumps."""
    lines = [
        "",
        "### Numeric equilibrium examples",
        "",
        "All following derivatives vary A at fixed B, or omega at fixed T/P as stated.",
        (
            "| R: van der Waals, B=0.05; A increases | A at fold | Step in selected Z | "
            "Left slope | Right slope | sigma_Z | Result |"
        ),
        "|---|---:|---:|---:|---:|---:|---|",
    ]
    b, total = mp.mpf("0.05"), mp.mpf("1.05")
    for sign, phase in ((-1, "liquid appears"), (1, "vapor disappears")):
        zd = (total + 3 * b + sign * mp.sqrt((total + 3 * b) ** 2 - 16 * total * b)) / 4
        a = zd**2 * (total - zd) / (zd - b)
        zs = total - 2 * zd
        slope = -(zs - b) / (3 * zs**2 - 2 * total * zs + a)
        step = zd - zs if sign < 0 else zs - zd
        slopes = (
            f"{mp.nstr(slope, 18)} | -infinity"
            if sign < 0
            else f"-infinity | {mp.nstr(slope, 18)}"
        )
        lines.append(
            f"| {phase} | {mp.nstr(a, 18)} | {mp.nstr(step, 18)} | {slopes} | 0.01 | jump |"
        )
    lines.extend(
        [
            "",
            (
                "| P propagated, omega=0.491, Tc=400 K, Pc=4 MPa | Left | Right | Step | "
                "Left slope | Right slope | Typical std_dev | Result |"
            ),
            "|---|---:|---:|---:|---:|---:|---:|---|",
        ]
    )
    w, t = mp.mpf("0.491"), mp.mpf(300)
    low, high = saturation_state(t, w, heavy=False), saturation_state(t, w, heavy=True)
    for field, name, sigma in (
        (0, "saturation_pressure (Pa)", mp.mpf(10000)),
        (1, "saturation_z liquid", mp.mpf("0.01")),
        (2, "saturation_z vapor", mp.mpf("0.01")),
    ):
        sl = mp.diff(
            lambda x, field=field: saturation_state(t, x, heavy=False)[field], w
        )
        sr = mp.diff(
            lambda x, field=field: saturation_state(t, x, heavy=True)[field], w
        )
        values = [low[field], high[field], high[field] - low[field], sl, sr, sigma]
        verdict = "corner" if abs(values[2]) <= sigma / 100 else "jump"
        lines.append(
            f"| {name} | "
            + " | ".join(str(mp.nstr(v, 18)) for v in values)
            + f" | {verdict} |"
        )
    target = low[0]
    tl = inverse_saturation(w, target, heavy=False)
    tr = inverse_saturation(w, target, heavy=True)
    sl = mp.diff(lambda x: inverse_saturation(x, target, heavy=False), w)
    sr = mp.diff(lambda x: inverse_saturation(x, target, heavy=True), w)
    values = [tl, tr, tr - tl, sl, sr, mp.mpf(1)]
    verdict = "corner" if abs(tr - tl) <= mp.mpf("0.01") else "jump"
    lines.append(
        f"| saturation_temperature (K), fixed P={mp.nstr(target, 12)} Pa | "
        + " | ".join(str(mp.nstr(v, 18)) for v in values)
        + f" | {verdict} |"
    )
    lines.extend(["", tie_example()])
    return "\n".join(lines)


def generate() -> None:
    """Write the generated scope document; tests never regenerate it."""
    lines = [
        "# Uncertainty scope of the plain Rust API",
        "",
        (
            "Generated by `python3 tools/oracle/gen_uncertainty_scope.py` from public"
            " declarations in `src/`."
        ),
        (
            f"Seam arithmetic: mpmath {mp.__version__}, 50 decimal digits; "
            "printed values rounded to 18 digits."
        ),
        (
            "No library code is changed. The compatibility test reads source declarat"
            "ions at runtime."
        ),
        "",
        (
            "In scope means real scalar inputs (including a component or a parameter "
            "record) and a scalar or small numeric record result."
        ),
        (
            "Arrays as inputs, callbacks, batches, exact/integer operations and helpe"
            "rs are excluded."
        ),
        (
            "C is a component: finite Tc > 0 K, Pc > 0 Pa and omega in [-1,3]. All ot"
            "her real inputs must be finite."
        ),
        (
            "Nonfinite results report errors; numerical overflow and domain boundarie"
            "s do not have two valid sides."
        ),
        (
            "No component property table is supplied. Parameters in the examples are "
            "caller test inputs."
        ),
        "",
        "| Public function | Classification | Input limits | Seams |",
        "|---|---|---|---|",
    ]
    for name, signature in sorted(inventory().items()):
        decision, limits, seams = classification(name, signature)
        lines.append(f"| `{name}` | {decision} | {limits} | {seams} |")
    lines.extend(
        [
            "",
            "## Formula switches",
            "",
            "P: `src/eos.rs::m_of`, PR78 at omega=0.491; the low polynomial includes equality.",
            (
                "The table varies omega with Tc=400 K, Pc=4 MPa, T=300 K. PR and other fa"
                "milies have no omega switch."
            ),
            (
                "A corner means abs(step) <= 0.01 times the stated typical output std_dev"
                "; otherwise it is a jump."
            ),
            (
                "These std_dev values are examples, not promised caller uncertainties; ch"
                "anging them can change the classification."
            ),
            (
                "For example, the P step of m_factor requires std_dev >= 100 abs(step) to"
                " qualify as a corner."
            ),
            "",
            "M: `src/alpha.rs::alpha_derivs`, Mathias-Copeman at u=1, c1=0.7,c2=0.2,c3=0.1.",
            "The table includes value, d/dT and d2/dT2, each slope taken with respect to u.",
            (
                "Multiply every M column by ac for pure_a_derivs. Pressure uses -ac times"
                " the value divided by (v+d1*b)(v+d2*b)."
            ),
            "For an implicit Z branch, propagate by dZ/da=-F_a/F_Z; this requires F_Z != 0.",
            (
                "The value and first derivative are continuous; the second derivative has"
                " a finite step when c2 != 0."
            ),
            "Twu and RK1949 have no interior formula switch.",
            "",
            numeric_seams(),
            equilibrium_seams(),
            "",
            "## Root selection and iterative seams",
            "",
            "R: `src/roots.rs::largest`, discriminant D=(q/2)^2+(p/3)^3 changes sign at zero.",
            (
                "The cbrt and acos formulas solve the same cubic, so their common-root va"
                "lue step is zero."
            ),
            (
                "The acos argument clamps at -1 and 1; these are repeated-root endpoints,"
                " not extra physical formula branches."
            ),
            "Deflation changes at z1=0; quadratic recovery changes at its discriminant=0 and q=0.",
            (
                "The mathematical roots agree at these algebraic seams, but ordered root "
                "records change length at coalescence."
            ),
            (
                "A phase-selected branch can disappear: a liquid or vapor root then jumps"
                " to a remaining root."
            ),
            (
                "For any double root zd and remaining root zs, the value step is zs-zd (o"
                "r its negative on entry)."
            ),
            (
                "Slopes on a simple branch are -F_A/F_Z and -F_B/F_Z; they diverge at a g"
                "eneric fold F_Z=0."
            ),
            "For van der Waals B=0.05, F=Z^3-1.05Z^2+AZ-0.05A, so dZ/dA=-(Z-0.05)/(3Z^2-2.1Z+A).",
            (
                "A repeated-root crossing therefore needs a phase/regime decision and can"
                "not use a finite linear slope."
            ),
            "",
            (
                "G: `src/roots.rs::z_phase`, stable selection switches when g_res(ZL)=g_r"
                "es(ZV); the first root wins equality."
            ),
            (
                "The Z step is ZV-ZL and slopes are the implicit slopes of the two roots;"
                " it is a jump when |ZV-ZL| > 0.01 sigma_Z."
            ),
            (
                "For ln_phi_alpha, the returned ln_phi values agree at the tie (zero step"
                ", corner), but the returned Z jumps."
            ),
            (
                "For z_alpha and ln_phi_alpha, fold and tie surfaces move with T, P and f"
                "orm parameters; no single universal slope exists."
            ),
            "L: `src/eos.rs::Reduced::ln_z_minus_b` changes at abs((Z-1)-B)=0.5.",
            (
                "Both forms are ln(Z-B), with slope 1/(Z-B), so step=0; finite-precision "
                "rounding can still differ."
            ),
            "",
            (
                "I: `src/fugacity.rs::saturation_pressure` and saturation_temperature use"
                " safeguarded Newton steps."
            ),
            (
                "Initial estimates are replaced by bracket midpoints outside their bracke"
                "t; Newton steps use midpoints outside the current bracket."
            ),
            (
                "One-root vs multiple-root iterates choose bracket updates by Z/B vs xc; "
                "pressure uses log-space and temperature uses T-space."
            ),
            (
                "Stopping uses four eps, an unchanged next iterate, or the 100-iteration "
                "cap; representability checks can return NoValue."
            ),
            (
                "These are numerical search seams rather than new equilibrium formulas. I"
                "n exact converged arithmetic their value step is zero and their slopes a"
                "re the same implicit equilibrium derivatives on both sides."
            ),
            (
                "At the excluded critical boundary the two roots coalesce; do not assign "
                "two-sided uncertainty to that boundary."
            ),
            (
                "P propagates into all three saturation results because they depend on a("
                "T,omega); determine a caller-specific step by solving the equilibrium on"
                " each polynomial side."
            ),
            (
                "The compatibility pins preserve the current finite-precision iteration r"
                "esults as well as formula evaluations."
            ),
            "",
            "## Plain compatibility measurements",
            "",
            (
                "`tests/plain_api_unchanged.rs` checks signatures in the actual generated"
                " C header `capi/include/ricemath_cubiceos.h`."
            ),
            (
                "That path is the checkout's spelling of the C interface. New functions m"
                "ay be added; existing signatures and sampled result bits must remain."
            ),
            (
                "The observations are produced from the existing Rust implementation, not"
                " from an independent accuracy oracle."
            ),
            (
                "The separate generated numerical fixtures continue to validate accuracy."
                " Each scalar pin uses both f32 and f64 at three normal points."
            ),
            "",
        ]
    )
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines))


if __name__ == "__main__":
    with mp.workdps(50):
        generate()
