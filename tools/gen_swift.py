"""Write the Swift wrapper files and the function table of swift/README.md from the C headers.

Run `python3 -I tools/gen_swift.py` to write the files. Run it with `--check` to fail when a
file on disk differs from the text that this tool makes.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = [ROOT / "capi/include/ricemath_cubiceos.h",
           ROOT / "capi/include/ricemath_cubic_eos_uncertain.h"]
JAVA_PAGE = ROOT / "java/README.md"
PAGE = ROOT / "swift/README.md"
OUT = ROOT / "swift/Sources/RiceMathCubicEos"
TESTS = ROOT / "swift/tests/RiceMathCubicEosTests"
NOT_HERE = ROOT / "swift/not-in-this-package.tsv"
BEGIN = "<!-- swift-function-table:begin -->"
END = "<!-- swift-function-table:end -->"
SEC_BEGIN = "<!-- swift-function-sections:begin -->"
SEC_END = "<!-- swift-function-sections:end -->"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
LABELS = ("Inputs", "Result", "It fails when", "Method")
OMITTED = {
    "deltas", "family", "components", "count", "kij", "log_term", "ln_z_minus_b",
    "m_factor_batch", "alpha_batch", "ln_phi_shift_batch", "force_scalar_kernel", "from_f64",
    "to_f64", "abs", "sqrt", "cbrt", "exp", "ln", "ln_1p", "cos", "acos", "mul_add",
    "is_finite", "phase_envelope", "phase_envelope_with_options", "full_phase_envelope",
}
NEW_SECTION = (
    "**Swift:** `Mixture(family: Family, comps: [Component], kij: [Double] = [])`\n\n"
    "**In plain words:** {plain}\n\n"
    "**Inputs:** `family` (no unit): any Family choice. `comps` (components): at least one; "
    "each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `kij` (1): empty for zeros, "
    "or n * n finite entries, row by row.\n\n"
    "**Result:** A `Mixture` value. A call that uses it checks it again.\n\n"
    "**It fails when:** Components are empty, a component is invalid, or kij breaks a stated "
    "rule. The call that uses the mixture throws the error.\n\n"
    "**Method:** Keeps the family, the components and the interaction table; the C library "
    "checks them in each call.\n"
)
HEADER = (
    "// DO NOT EDIT. This file is written by tools/gen_swift.py from the C headers.\n"
    "// Change the headers or the tool, then run the tool again.\n"
    "// It is a thin layer: no calculation of its own.\n"
)
PREFIX = "rm_cubiceos_"
SIGNATURE = re.compile(r"^(?:const )?(int32_t|char \*|const char \*)\s*(rm_cubiceos_\w+)\((.*)\);$")
ENUMS = {"family": "Family", "phase": "Phase"}
INT_SCALARS = {"form": "Int32", "method": "Int32", "branch": "Int32"}
SIZE_SCALARS = {"n", "i", "j", "points", "npoints"}
STRUCT_IN = {"mix_params": "MixParams"}
STRUCT_OUT = {"flash": "Flash", "mix_params": "MixParams", "reduced_values": "Reduced",
              "roots": "Roots"}
ARRAY_OUT = {"alpha_derivs": 3, "pure_a_derivs": 3, "ge_params": 2, "critical_point": 3,
             "critical_point_from": 3, "ln_phi_alpha": 2, "saturation_z": 2}
UNCERTAIN_OUT = {"z_roots": 3, "alpha_derivs": 3, "pure_a_derivs": 3, "ln_phi_alpha": 2,
                 "saturation_z": 2}
NOT_WRAPPED = {
    "error_kind": "A status code never goes back to the caller; the error value holds the kind.",
    "error_kind_name": "A status code never goes back to the caller; the error value has its name.",
    "phase_envelope": "The result has lists of points of variable length; this release has no "
                      "type for it.",
    "phase_envelope_with_options": "The result has lists of points of variable length; this "
                                   "release has no type for it.",
    "full_phase_envelope": "The result has lists of points of variable length; this release has "
                           "no type for it.",
    "phase_envelope_size": "It sizes the buffers of the envelope calls, which this release does "
                           "not wrap.",
}
RESULTS = {
    "flash": "Flash(v: out.v, zLiquid: out.z_liquid, zVapor: out.z_vapor, "
             "phase: FlashPhase(code: out.phase), iterations: Int(out.iterations), x: x, y: y)",
    "mix_params": "MixParams(a: out.a, b: out.b, daDt: out.da_dt)",
    "reduced_values": "Reduced(a: out.a, b: out.b)",
    "roots": "Roots(count: Int(out.count), z: withUnsafeBytes(of: out.z) { "
             "Array($0.bindMemory(to: {T}.self).prefix(Int(out.count))) })",
}
# Result types made from the output variables of one call: name, type, expression.
SPECIAL = {
    "stability_test": ("Stability", "Stability(tm: tm, w: out)"),
    "pt_flash": ("Flash", RESULTS["flash"]),
    "pt_flash_stable": ("Flash", RESULTS["flash"]),
    "phase_compositions": ("PhaseCompositions", "PhaseCompositions(x: x, y: y)"),
    "wilson_flash": ("WilsonFlash", "WilsonFlash(vaporFraction: out, k: k, x: x, y: y)"),
    "wilson_vapor_fraction": ("VaporFraction", "VaporFraction(vaporFraction: out, k: k)"),
    "bubble_pressure": ("BubblePressure", "BubblePressure(pressure: out, y: y)"),
    "dew_pressure": ("DewPressure", "DewPressure(pressure: out, x: x)"),
    "ph_flash": ("EnergyFlash", "EnergyFlash(t: tOut, flash: " + RESULTS["flash"] + ")"),
    "ps_flash": ("EnergyFlash", "EnergyFlash(t: tOut, flash: " + RESULTS["flash"] + ")"),
    "critical_point": ("CriticalPoint", "CriticalPoint(t: out[0], p: out[1], v: out[2])"),
    "critical_point_from": ("CriticalPoint", "CriticalPoint(t: out[0], p: out[1], v: out[2])"),
}
# Fields of the result structs, in the order that the replay flattens them.
STRUCTS = {
    "MixParams": [("a", "{T}"), ("b", "{T}"), ("daDt", "{T}")],
    "Reduced": [("a", "{T}"), ("b", "{T}")],
    "Roots": [("count", "Int"), ("z", "[{T}]")],
    "Flash": [("v", "{T}"), ("zLiquid", "{T}"), ("zVapor", "{T}"), ("phase", "FlashPhase"),
              ("iterations", "Int"), ("x", "[{T}]"), ("y", "[{T}]")],
    "PhaseCompositions": [("x", "[{T}]"), ("y", "[{T}]")],
    "Stability": [("tm", "{T}"), ("w", "[{T}]")],
    "VaporFraction": [("vaporFraction", "{T}"), ("k", "[{T}]")],
    "WilsonFlash": [("vaporFraction", "{T}"), ("k", "[{T}]"), ("x", "[{T}]"), ("y", "[{T}]")],
    "BubblePressure": [("pressure", "{T}"), ("y", "[{T}]")],
    "DewPressure": [("pressure", "{T}"), ("x", "[{T}]")],
    "EnergyFlash": [("t", "{T}"), ("flash", "Flash{S}")],
    "CriticalPoint": [("t", "{T}"), ("p", "{T}"), ("v", "{T}")],
}
FLAT = {
    "Roots": "[{T_D}(count)] + (z + [{T}](repeating: 0, count: 3)).prefix(3).map { {T_D}($0) }",
    "Flash": "[{T_D}(phase.rawValue), {T_D}(v), {T_D}(zLiquid), {T_D}(zVapor), "
             "{T_D}(iterations)] + x.map { {T_D}($0) } + y.map { {T_D}($0) }",
    "EnergyFlash": "[{T_D}(t)] + flash.flat",
}


@dataclass
class CParam:
    """One parameter of a C function."""

    ctype: str
    name: str

    @property
    def sname(self) -> str:
        """Return the Swift name of the parameter."""
        return camel(self.name)

    @property
    def is_pointer(self) -> bool:
        """Say whether the type is a pointer."""
        return "*" in self.ctype

    @property
    def is_const(self) -> bool:
        """Say whether the type is a const pointer."""
        return self.ctype.startswith("const ")

    @property
    def target(self) -> str:
        """Return the C type that a pointer points to, with no const and no star."""
        return self.ctype.replace("const ", "").replace("*", "").strip()


@dataclass
class CFunc:
    """One function of the C headers."""

    cname: str
    ret: str
    params: list[CParam]

    @property
    def single(self) -> bool:
        """Say whether this is the 32-bit float form."""
        return "_f32" in self.cname

    @property
    def base(self) -> str:
        """Return the name without the prefix, the f32 mark and the u mark."""
        text = self.cname.removeprefix(PREFIX).replace("_f32", "")
        return text.removesuffix("_u") if self.uncertain else text

    @property
    def uncertain(self) -> bool:
        """Say whether this is a call with measured numbers."""
        return self.cname.endswith("_u")

    @property
    def propagate(self) -> bool:
        """Say whether this is a propagate call."""
        return "_propagate" in self.cname

    @property
    def swift_name(self) -> str:
        """Return the Swift name of the function."""
        return camel(self.base)


@dataclass
class Plan:
    """The pieces of one Swift wrapper."""

    func: CFunc
    sig: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    names: dict[str, str] = field(default_factory=dict)
    mixture: bool = False
    ret: str = "Void"
    expr: str = ""
    decode: list[str] = field(default_factory=list)
    replay: bool = True
    name: str = ""


def fail(text: str) -> None:
    """Print the text and stop with a failure code."""
    print(f"gen_swift: {text}", file=sys.stderr)
    sys.exit(1)


def camel(name: str) -> str:
    """Turn a snake case name into a lower camel case name."""
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def parse_headers() -> list[CFunc]:
    """Read every function of the two headers."""
    found = []
    for path in HEADERS:
        for line in path.read_text(encoding="utf-8").splitlines():
            match = SIGNATURE.match(line.strip())
            if not match:
                continue
            text = match[3].strip()
            params = []
            for part in ([] if text == "void" else text.split(",")):
                words = part.strip().rsplit(" ", 1)
                ctype, name = words[0], words[1]
                while name.startswith("*"):
                    name = name[1:]
                    ctype += " *"
                params.append(CParam(ctype.replace("* *", "**"), name))
            found.append(CFunc(match[2], match[1], params))
    return found


def sub(text: str, *, single: bool) -> str:
    """Put the real type name and the type suffix into a template."""
    real = "Float" if single else "Double"
    return (text.replace("{T_D}", "Double").replace("{T}", real)
            .replace("{S}", "F32" if single else ""))


def count_expr(func: CFunc) -> str:
    """Return the Swift expression for the number of components of a call."""
    names = {p.name for p in func.params}
    for key, text in (("mixture", "mixture.comps.count"), ("comps", "comps.count"),
                      ("z", "z.count"), ("x", "x.count"), ("y", "y.count")):
        if key in names:
            return text
    return "0"


def length_expr(func: CFunc, name: str, names: dict[str, str]) -> str:
    """Return the Swift expression for the length parameter of a call."""
    owner = name.removesuffix("_len")
    special = {"k_len": "ka.count", "work_len": f"3 * {count_expr(func)}",
               "out_len": count_expr(func), "xy_len": count_expr(func),
               "xyk_len": count_expr(func)}
    if name == "out_len" and func.base in ARRAY_OUT:
        return str(ARRAY_OUT[func.base])
    if owner in names:
        return f"{names[owner]}.count"
    return special.get(name, "0")


def plan_scalar(plan: Plan, param: CParam, *, single: bool) -> None:
    """Plan a parameter that is passed by value."""
    name, ctype = param.sname, param.ctype
    real = "Float" if single else "Double"
    if ctype == "int32_t" and name in ENUMS:
        plan.sig.append(f"{name}: {ENUMS[name]}")
        plan.args.append(f"{name}.rawValue")
        plan.decode.append(f"let {name} = try r.enumValue({ENUMS[name]}.self)")
    elif ctype == "int32_t":
        plan.sig.append(f"{name}: Int32")
        plan.args.append(name)
        plan.replay = False
    elif ctype == "size_t":
        plan.sig.append(f"{name}: Int")
        plan.args.append(name)
        plan.replay = False
    elif ctype.startswith("rm_measured"):
        plan.sig.append(f"{name}: Measured{'F32' if single else ''}")
        plan.args.append(f"{name}.c")
    else:
        plan.sig.append(f"{name}: {real}")
        plan.args.append(name)
        plan.decode.append(f"let {name} = {real}(r.next())")


def plan_input_pointer(plan: Plan, param: CParam, *, single: bool) -> None:
    """Plan a const pointer parameter."""
    name, target = param.sname, param.target
    real = "Float" if single else "Double"
    suffix = "F32" if single else ""
    if target.startswith("rm_cubiceos_mixture"):
        plan.sig.append(f"{name}: Mixture{suffix}")
        plan.args.append("mp")
        plan.mixture = True
        plan.decode.append(f"let {name} = try r.mixture{suffix}()")
        plan.decode.append(f"let n = {name}.comps.count")
    elif target.startswith("rm_cubiceos_component") and target.endswith("_u"):
        plan.sig.append(f"{name}: MeasuredComponent{suffix}")
        plan.pre.append(f"var c_{name} = {name}.c")
        plan.args.append(f"&c_{name}")
        plan.replay = False
    elif target.startswith("rm_cubiceos_component"):
        plan.sig.append(f"{name}: Component{suffix}")
        plan.pre.append(f"var c_{name} = {name}.c")
        plan.args.append(f"&c_{name}")
        plan.decode.append(f"let {name} = r.component{suffix}()")
    elif target.startswith("rm_cubiceos_mix_params"):
        plan.sig.append(f"{name}: MixParams{suffix}")
        plan.pre.append(f"var c_{name} = {name}.c")
        plan.args.append(f"&c_{name}")
        plan.replay = False
    elif target in {"double", "float"}:
        plan.sig.append(f"{name}: [{real}]")
        plan.args.append(name)
        plan.decode.append(f"let {name} = r.array({real}.self, n)")
    else:
        plan.replay = False
        plan.sig.append(f"{name}: [{target}]")
        plan.args.append(name)


def plan_comps(plan: Plan, param: CParam, *, single: bool) -> None:
    """Plan an array of components."""
    suffix = "F32" if single else ""
    name = param.sname
    plan.sig.append(f"{name}: [Component{suffix}]")
    plan.pre.append(f"let c_{name} = {name}.map {{ $0.c }}")
    plan.args.append(f"c_{name}")
    plan.decode.append(f"let {name} = try r.components{suffix}()")
    plan.decode.append(f"let n = {name}.count")


def plan_output(plan: Plan, param: CParam, *, single: bool) -> None:
    """Plan a pointer that the call writes."""
    func, name, target = plan.func, param.name, param.target
    sname = param.sname
    real = "Float" if single else "Double"
    if target.startswith("rm_cubiceos_error_detail"):
        return
    if target.startswith("rm_measured_out"):
        suffix = "F32" if single else ""
        if func.base in UNCERTAIN_OUT:
            size = UNCERTAIN_OUT[func.base]
            plan.pre.append(f"var out = [rm_measured_out{'_f32' if single else ''}]"
                            f"(repeating: .init(), count: {size})")
            plan.ret = f"[Uncertain{suffix}]"
            plan.expr = f"out.map {{ Uncertain{suffix}(c: $0) }}"
        else:
            plan.pre.append(f"var out = rm_measured_out{'_f32' if single else ''}()")
            plan.ret = f"Uncertain{suffix}"
            plan.expr = f"Uncertain{suffix}(c: out)"
        plan.args.append("&out")
    elif target.startswith("rm_cubiceos_") and name == "out":
        plan.pre.append(f"var out = {target}()")
        plan.args.append("&out")
    elif name == "sizes":
        plan.pre.append("var sizes = [Int](repeating: 0, count: 2)")
        plan.args.append("&sizes")
    elif name in {"tm", "t_out"} or (
            name == "out" and func.base not in ARRAY_OUT
            and not any(p.name == "out_len" for p in func.params)):
        plan.pre.append(f"var {sname}: {real} = 0")
        plan.args.append(f"&{sname}")
    else:
        plan.pre.append(f"var {sname} = [{real}](repeating: 0, count: {{N:{name}}})")
        plan.args.append(f"&{sname}")


def plan_function(func: CFunc) -> Plan:
    """Make the plan of one wrapper from the C signature."""
    plan = Plan(func, name=func.swift_name)
    single = func.single
    params = [p for p in func.params if p.ctype != "rm_cubiceos_error_detail *"]
    names = {p.name: p.sname for p in params if p.is_pointer}
    if func.propagate:
        return plan_propagate(func, params)
    for param in params:
        name = param.name
        if param.ctype == "size_t" and name.endswith("_len"):
            plan.args.append(length_expr(func, name, names))
        elif not param.is_pointer:
            plan_scalar(plan, param, single=single)
        elif param.target.startswith("rm_cubiceos_component") and name == "comps":
            plan_comps(plan, param, single=single)
        elif param.is_const:
            plan_input_pointer(plan, param, single=single)
        else:
            plan_output(plan, param, single=single)
    plan.pre = [re.sub(r"\{N:(\w+)\}", lambda m: length_of(func, m[1]), line)
                for line in plan.pre]
    if func.single and not any(t in text for text in plan.sig for t in ("Float", "F32")):
        plan.name += "F32"
    if plan.decode and ".array(" in plan.decode[0]:
        plan.decode.insert(0, "let n = Int(r.next())")
    if any(line.startswith("let n =") for line in plan.decode):
        plan.decode.append("_ = n")
    finish_result(plan)
    return plan


def length_of(func: CFunc, name: str) -> str:
    """Return the size of an output array."""
    if name == "out" and func.base in ARRAY_OUT:
        return str(ARRAY_OUT[func.base])
    if name == "work":
        return f"3 * {count_expr(func)}"
    return count_expr(func)


def struct_key(param: CParam) -> str:
    """Return the short name of the C struct that a pointer points to."""
    return param.target.removeprefix(PREFIX).removesuffix("_f32")


def finish_result(plan: Plan) -> None:
    """Set the return type and the return expression of a wrapper."""
    func = plan.func
    suffix = "F32" if func.single else ""
    if func.base in SPECIAL:
        name, expr = SPECIAL[func.base]
        plan.ret = name + suffix
        plan.expr = expr.replace("{T}", "Float" if func.single else "Double")
        plan.expr = re.sub(r"\b(Flash|EnergyFlash|PhaseCompositions|Stability|WilsonFlash|"
                           r"VaporFraction|BubblePressure|DewPressure|CriticalPoint)\(",
                           lambda m: m[1] + suffix + "(", plan.expr)
        plan.expr = plan.expr.replace("FlashPhase" + suffix, "FlashPhase")
        if func.base in {"pt_flash", "pt_flash_stable", "ph_flash", "ps_flash"}:
            plan.expr = plan.expr.replace("x: x, y: y", "x: x, y: y")
    elif any(struct_key(p) in STRUCT_OUT for p in func.params if not p.is_const):
        out = next(p for p in func.params if struct_key(p) in STRUCT_OUT and not p.is_const)
        plan.ret = STRUCT_OUT[struct_key(out)] + suffix
        text = RESULTS[struct_key(out)]
        plan.expr = text.replace("{T}", "Float" if func.single else "Double")
        plan.expr = re.sub(r"\b(Flash|MixParams|Reduced|Roots)\(",
                           lambda m: m[1] + suffix + "(", plan.expr)
    elif not plan.expr:
        outs = [p for p in func.params if p.is_pointer and not p.is_const and p.name == "out"]
        if outs and (func.base in ARRAY_OUT or any(p.name == "out_len" for p in func.params)):
            plan.ret = f"[{'Float' if func.single else 'Double'}]"
            plan.expr = "out"
        elif outs:
            plan.ret = "Float" if func.single else "Double"
            plan.expr = "out"


def plan_propagate(func: CFunc, params: list[CParam]) -> Plan:
    """Make the plan of a propagate wrapper."""
    plan = Plan(func, name=func.swift_name)
    single = func.single
    real = "Float" if single else "Double"
    suffix = "F32" if single else ""
    plan.replay = False
    for param in params:
        if param.name in {"value", "std_dev", "corr"}:
            continue
        if not param.is_pointer:
            plan_scalar(plan, param, single=single)
    outputs = UNCERTAIN_OUT.get(func.base.removesuffix("_propagate"), 1)
    plan.sig += [f"value: [{real}]", f"stdDev: [{real}]", f"corr: [[{real}]]? = nil"]
    plan.pre += [
        "let count = value.count",
        f"let flatCorr: [{real}]? = corr.map {{ $0.flatMap {{ $0 }} }}",
        f"var outValue = [{real}](repeating: 0, count: {outputs})",
        f"var outStdDev = [{real}](repeating: 0, count: {outputs})",
        f"var outGrad = [{real}](repeating: 0, count: {outputs} * count)",
        "var outNote = [Int32](repeating: 0, count: " + str(outputs) + ")",
    ]
    plan.args = [*plan.args, "value", "stdDev", "flatCorr",
                        "&outValue", "&outStdDev", "&outGrad", "&outNote"]
    plan.ret = f"[Uncertain{suffix}]"
    plan.expr = (f"(0..<{outputs}).map {{ Uncertain{suffix}(value: outValue[$0], "
                 "stdDev: outStdDev[$0], note: Note(code: outNote[$0]), "
                 "gradient: Array(outGrad[($0 * count)..<(($0 + 1) * count)])) }")
    return plan


def render_function(plan: Plan) -> str:
    """Write one Swift wrapper function."""
    func = plan.func
    call = f"{func.cname}({', '.join([*plan.args, '&detail'])})"
    status = f"mixture.withC {{ mp in {call} }}" if plan.mixture else call
    lines = [f"/// Calls `{func.cname}`.",
             f"public func {plan.name}({', '.join(plan.sig)}) throws -> {plan.ret} {{"]
    lines += [f"    {line}" for line in plan.pre]
    lines += ["    var detail = rm_cubiceos_error_detail()", f"    let status = {status}",
              "    try checkStatus(status, detail)"]
    if plan.expr:
        lines.append(f"    return {plan.expr}")
    lines.append("}\n")
    return "\n".join(lines)


def render_functions(plans: list[Plan]) -> str:
    """Write the file of wrapper functions."""
    out = [HEADER, "import CRiceMathCubicEos\n"]
    out.extend(render_function(plan) for plan in plans)
    return "\n".join(out)


def render_struct(name: str, fields: list[tuple[str, str]], *, single: bool) -> str:
    """Write one result struct for one precision."""
    suffix = "F32" if single else ""
    typed = [(label, sub(kind, single=single)) for label, kind in fields]
    lines = [f"/// The result type `{name}{suffix}`.",
             f"public struct {name}{suffix}: Sendable, Equatable {{"]
    lines += [f"    public let {label}: {kind}" for label, kind in typed]
    params = ", ".join(f"{label}: {kind}" for label, kind in typed)
    lines.append(f"    public init({params}) {{")
    lines += [f"        self.{label} = {label}" for label, _ in typed]
    lines += ["    }", "}\n"]
    return "\n".join(lines)


TYPES_FIXED = """/// The model family.
public enum Family: Int32, Sendable, CaseIterable {
    case vanDerWaals = 0, srk = 1, pr = 2, pr78 = 3
}

/// The phase that a call must give.
public enum Phase: Int32, Sendable, CaseIterable {
    case liquid = 0, vapor = 1, stable = 2
}

/// The phase that a flash found.
public enum FlashPhase: Int32, Sendable {
    case liquid = 0, vapor = 1, twoPhase = 2, single = 3, unknown = -1

    /// Make a phase from a code of the C library.
    public init(code: Int32) {
        self = FlashPhase(rawValue: code) ?? .unknown
    }
}

/// The kind of an error.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1, noValue = 2, noConvergence = 3, nullPointer = 4, panic = 5
    case unknownError = 6, badStdDev = 7, badCorrelation = 8, unavailable = 9

    /// Make a kind from a status code.
    public init(status: Int32) {
        self = ErrorKind(rawValue: rm_cubiceos_error_kind(status)) ?? .unknownError
    }
}

/// An error of the C library.
public struct CubicEosError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library.
    public let status: Int32
    /// The position of the argument in the call, from zero, or nil.
    public let position: Int?
    /// The name of the input that the library rejects, or an empty text.
    public let field: String
    /// The reason in words.
    public let reason: String

    public var description: String {
        let name = String(cString: rm_cubiceos_error_kind_name(status))
        return "\\(name): \\(field) \\(reason)"
    }
}

/// A note about a result with a standard deviation.
public enum Note: Sendable, Equatable {
    case normal
    case nearLimit(input: Int?)
    case unavailable(input: Int?)
    case other(code: Int32)

    /// Make a note from a code of the C library.
    public init(code: Int32) {
        let input: Int? = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
        switch code & 255 {
        case 0: self = .normal
        case Int32(RM_CUBICEOS_NOTE_NEAR_LIMIT): self = .nearLimit(input: input)
        case Int32(RM_CUBICEOS_NOTE_UNAVAILABLE): self = .unavailable(input: input)
        default: self = .other(code: code)
        }
    }

    /// The note in words.
    public var text: String {
        switch self {
        case .normal: return String(cString: rm_cubiceos_note_text(0))
        case .nearLimit(let input): return noteText(RM_CUBICEOS_NOTE_NEAR_LIMIT, input)
        case .unavailable(let input): return noteText(RM_CUBICEOS_NOTE_UNAVAILABLE, input)
        case .other(let code): return String(cString: rm_cubiceos_note_text(code))
        }
    }
}

func noteText(_ kind: Int32, _ input: Int?) -> String {
    String(cString: rm_cubiceos_note_text(kind + 256 * Int32((input ?? -1) + 1)))
}

/// The version of the C library.
public func libraryVersion() -> String {
    String(cString: rm_cubiceos_version())
}

/// The largest number of components of a mixture.
public let maxComponents = Int(RM_CUBICEOS_MAX_COMPONENTS)

/// The gas constant in J/(mol K).
public let gasConstant: Double = RM_CUBICEOS_GAS_CONSTANT

func checkStatus(_ status: Int32, _ detail: rm_cubiceos_error_detail) throws {
    if status == 0 { return }
    var copy = detail
    let field = withUnsafePointer(to: &copy.field) {
        $0.withMemoryRebound(to: CChar.self, capacity: 32) { String(cString: $0) }
    }
    let reason = withUnsafePointer(to: &copy.reason) {
        $0.withMemoryRebound(to: CChar.self, capacity: 128) { String(cString: $0) }
    }
    let place = Int(status >> 8) - 1
    throw CubicEosError(kind: ErrorKind(status: status), status: status,
                        position: place >= 0 ? place : nil, field: field, reason: reason)
}
"""

TYPES_PER = """/// One component: tc in K, pc in Pa, omega with no unit.
public struct Component{S}: Sendable, Equatable {
    public var tc: {T}
    public var pc: {T}
    public var omega: {T}

    public init(tc: {T}, pc: {T}, omega: {T}) {
        self.tc = tc
        self.pc = pc
        self.omega = omega
    }

    var c: rm_cubiceos_component{c} { rm_cubiceos_component{c}(tc: tc, pc: pc, omega: omega) }
}

/// A mixture: a family, its components and the interaction parameters, n by n, row by row.
public struct Mixture{S}: Sendable, Equatable {
    public var family: Family
    public var comps: [Component{S}]
    public var kij: [{T}]

    public init(family: Family, comps: [Component{S}], kij: [{T}] = []) {
        self.family = family
        self.comps = comps
        self.kij = kij
    }

    func withC<R>(_ body: (UnsafePointer<rm_cubiceos_mixture{c}>) throws -> R) rethrows -> R {
        let cComps = comps.isEmpty ? [Component{S}(tc: 0, pc: 0, omega: 0).c] : comps.map { $0.c }
        return try cComps.withUnsafeBufferPointer { cp in
            try kij.withUnsafeBufferPointer { kp in
                let mix = rm_cubiceos_mixture{c}(comps: cp.baseAddress, comps_len: comps.count,
                                                 kij: kp.baseAddress, kij_len: kij.count,
                                                 family: family.rawValue)
                return try withUnsafePointer(to: mix) { try body($0) }
            }
        }
    }
}

/// A number with a standard deviation. The standard deviation is zero for an exact number.
public struct Measured{S}: Sendable, Equatable {
    public var value: {T}
    public var stdDev: {T}

    public init(_ value: {T}, stdDev: {T} = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured{m} { rm_measured{m}(value: value, std_dev: stdDev) }
}

/// A component with measured numbers.
public struct MeasuredComponent{S}: Sendable, Equatable {
    public var tc: Measured{S}
    public var pc: Measured{S}
    public var omega: Measured{S}

    public init(tc: Measured{S}, pc: Measured{S}, omega: Measured{S}) {
        self.tc = tc
        self.pc = pc
        self.omega = omega
    }

    var c: rm_cubiceos_component{u} {
        rm_cubiceos_component{u}(tc: tc.c, pc: pc.c, omega: omega.c)
    }
}

/// A result with a standard deviation, a note and the gradient with respect to the inputs.
public struct Uncertain{S}: Sendable, Equatable {
    public let value: {T}
    public let stdDev: {T}
    public let note: Note
    public let gradient: [{T}]

    public init(value: {T}, stdDev: {T}, note: Note, gradient: [{T}] = []) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
        self.gradient = gradient
    }

    init(c: rm_measured_out{m}) {
        self.init(value: c.value, stdDev: c.std_dev, note: Note(code: c.note))
    }

    /// True when the output has a value.
    public var isAvailable: Bool {
        if case .unavailable = note { return false }
        return !value.isNaN
    }
}

extension MixParams{S} {
    var c: rm_cubiceos_mix_params{c} { rm_cubiceos_mix_params{c}(a: a, b: b, da_dt: daDt) }
}
"""


def render_types() -> str:
    """Write the file of types."""
    out = [HEADER, "import CRiceMathCubicEos\n", TYPES_FIXED]
    for single in (False, True):
        text = TYPES_PER.replace("{c}", "_f32" if single else "")
        text = text.replace("{m}", "_f32" if single else "")
        text = text.replace("{u}", "_f32_u" if single else "_u")
        out.append(sub(text, single=single))
        out.extend(render_struct(name, fields, single=single) for name, fields in STRUCTS.items())
    return "\n".join(out)


def flat_text(name: str, fields: list[tuple[str, str]]) -> str:
    """Write the flat list of one result struct, as the Java replay writes it."""
    body = FLAT.get(name)
    if body is None:
        parts = []
        for label, kind in fields:
            if label == "k":
                continue
            parts.append(f"[Double({label})]" if not kind.startswith("[")
                         else f"{label}.map {{ Double($0) }}")
        body = " + ".join(parts)
    return body


def render_flat() -> str:
    """Write the replay helpers that flatten a result."""
    out = [HEADER, "import RiceMathCubicEos\n"]
    for single in (False, True):
        suffix = "F32" if single else ""
        for name, fields in STRUCTS.items():
            body = sub(flat_text(name, fields), single=single)
            if name == "EnergyFlash":
                body = "[Double(t)] + flash.flat"
            out.append(f"extension {name}{suffix}: Flat {{\n"
                       f"    var flat: [Double] {{ {body} }}\n}}\n")
    return "\n".join(out)


def decode_call(plan: Plan) -> str:
    """Write the replay lines that decode the arguments and call the wrapper."""
    labels = [item.split(":")[0] for item in plan.sig]
    args = ", ".join(f"{label}: {label}" for label in labels)
    lines = [f"            {line}" for line in plan.decode]
    lines.append(f"            return flatten(try {plan.name}({args}))")
    return "\n".join(lines)


def render_replay(plans: list[Plan]) -> str:
    """Write the dispatch table of the replay of the plain results."""
    out = [HEADER, "import RiceMathCubicEos\n",
           "enum ReplayTable {",
           ("    static func call(_ name: String, single: Bool, _ r: inout Reader) throws "
            "-> [Double]? {"),
           "        switch (name, single) {"]
    done = set()
    for plan in plans:
        func = plan.func
        if func.uncertain or func.propagate or not plan.replay:
            continue
        key = (func.base, func.single)
        if key in done:
            continue
        done.add(key)
        out.append(f'        case ("{func.base}", {str(func.single).lower()}):')
        out.append(decode_call(plan))
    out += ["        default: return nil", "        }", "    }", "}\n"]
    return "\n".join(out)


def render_uncertain_replay(plans: list[Plan]) -> str:
    """Write the dispatch table of the replay of the propagate calls."""
    out = [HEADER, "import RiceMathCubicEos\n", "enum UncertainTable {",
           "    // swiftlint:disable:next function_parameter_count",
           "    static func call(_ name: String, _ a: UncertainArgs) throws -> [Uncertain]? {",
           "        switch name {"]
    for plan in plans:
        func = plan.func
        if not func.propagate or func.single:
            continue
        labels = [item.split(":")[0] for item in plan.sig]
        values = {"family": "a.family", "form": "a.form", "f1": "a.f1", "f2": "a.f2",
                  "f3": "a.f3", "phase": "a.phase", "value": "a.value", "stdDev": "a.stdDev",
                  "corr": "nil"}
        args = ", ".join(f"{label}: {values[label]}" for label in labels)
        out.append(f'        case "{func.base.removesuffix("_propagate")}":')
        out.append(f"            return try {func.swift_name}({args})")
    out += ["        default: return nil", "        }", "    }", "}\n"]
    return "\n".join(out)


def forms(group: list[CFunc]) -> str:
    """List the forms that a group of functions has."""
    found = []
    for func in group:
        if func.propagate:
            label = "propagate"
        elif func.uncertain:
            label = "uncertain"
        else:
            label = "Float" if func.single else "Double"
        if func.single and label in {"propagate", "uncertain"}:
            label = f"{label} Float"
        if label not in found:
            found.append(label)
    return ", ".join(found)


def page_sections(text: str) -> dict[str, tuple[str, str]]:
    """Read the inputs and the result of each function section of the Java page."""
    result: dict[str, tuple[str, str]] = {}
    for block in re.split(r"(?m)^### ", text)[1:]:
        call = re.search(r"\*\*Java:\*\* `Cubiceos\.(\w+)\(", block)
        inputs = re.search(r"\*\*Inputs:\*\* (.*)", block)
        output = re.search(r"\*\*Result:\*\* (.*)", block)
        if call and inputs and output:
            result.setdefault(call[1].removesuffix("F32"), (inputs[1], output[1]))
    return result


def cell(text: str) -> str:
    """Make text safe for a table cell."""
    return text.replace("|", "/").strip()


def render_table(funcs: list[CFunc], sections: dict[str, tuple[str, str]]) -> str:
    """Write the function table: one line for each function."""
    groups: dict[str, list[CFunc]] = {}
    for func in funcs:
        groups.setdefault(camel(func.base.removesuffix("_propagate")), []).append(func)
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |", "|---|---|---|---|"]
    for name in sorted(groups):
        inputs, output = sections.get(name, ("see the page of the function", "see the page"))
        rows.append(f"| `{name}` | {forms(groups[name])} | {cell(inputs)} | {cell(output)} |")
    return "\n".join(rows)


def replace_table(page: str, table: str) -> str:
    """Put the table between the two marker comments of the page."""
    start = page.find(BEGIN)
    stop = page.find(END)
    if start < 0 or stop < start:
        fail("swift/README.md has no table marker comments")
    return page[:start + len(BEGIN)] + "\n" + table + "\n" + page[stop:]


def canonical_blocks(text: str) -> dict[str, str]:
    """Read the function sections of the reference page, outside code blocks."""
    text = re.sub(r"(?ms)^(`{3,}|~{3,})[^\n]*\n.*?^\1[^\n]*$", "", text)
    return {head.strip(): body for head, body in
            re.findall(r"(?m)^### (.+)\n([\s\S]*?)(?=^#{1,3} |\Z)", text)}


def label_text(body: str, label: str) -> str:
    """Read the text after one bold label of a function section."""
    found = re.search(rf"\*\*{label}:\*\*[ \t]*(.+)", body)
    return found[1].strip() if found else ""


def java_blocks(text: str) -> dict[str, str]:
    """Read the function sections of the Java page by name."""
    return canonical_blocks(text)


def signature(plan: Plan) -> str:
    """Write the Swift signature of a plain wrapper."""
    return f"{plan.name}({', '.join(plan.sig)}) throws -> {plan.ret}"


def render_sections(plans: list[Plan]) -> str:
    """Write one section for each function that the package wraps."""
    reference = canonical_blocks(FUNCTIONS_PAGE.read_text(encoding="utf-8"))
    java = java_blocks(JAVA_PAGE.read_text(encoding="utf-8"))
    plain = {p.func.base: p for p in plans
             if not (p.func.single or p.func.uncertain or p.func.propagate)}
    out = []
    for heading, body in reference.items():
        words = plain_text(body)
        if heading == "new":
            out.append(f"### new\n\n{NEW_SECTION.format(plain=words)}")
            continue
        if heading in OMITTED or heading not in plain:
            continue
        lines = [f"### {heading}\n", f"**Swift:** `{signature(plain[heading])}`\n",
                 f"**In plain words:** {words}\n"]
        for label in LABELS:
            text = label_text(java.get(heading, ""), label) or label_text(body, label)
            lines.append(f"**{label}:** {text}\n")
        out.append("\n".join(lines))
    return "\n".join(out)


def plain_text(body: str) -> str:
    """Read the paragraph after the plain words label."""
    found = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)", body)
    return " ".join(found[1].split()) if found else ""


def replace_between(page: str, begin: str, end: str, text: str) -> str:
    """Put text between two marker comments of the page."""
    start = page.find(begin)
    stop = page.find(end)
    if start < 0 or stop < start:
        message = f"swift/README.md has no marker {begin}"
        fail(message)
    return page[:start + len(begin)] + "\n" + text + "\n" + page[stop:]


def build() -> dict[Path, str]:
    """Make the text of every file that this tool owns."""
    funcs = parse_headers()
    if not funcs:
        fail("no C function was found")
    wrapped = [f for f in funcs if f.base not in NOT_WRAPPED]
    plans = [plan_function(f) for f in wrapped if f.cname != f"{PREFIX}version"
             and not f.cname.endswith("note_text")]
    files = {
        OUT / "Types.swift": render_types(),
        OUT / "Functions.swift": render_functions(plans),
        TESTS / "Flat.swift": render_flat(),
        TESTS / "ReplayTable.swift": render_replay(plans),
        TESTS / "UncertainTable.swift": render_uncertain_replay(plans),
    }
    rows = [f"{PREFIX}{f.base}{'_f32' if f.single else ''}\t{NOT_WRAPPED[f.base]}"
            for f in funcs if f.base in NOT_WRAPPED]
    files[NOT_HERE] = ("# function<TAB>reason. A C function without a Swift call is listed "
                       "here.\n" + "\n".join(sorted(rows)) + "\n")
    sections = page_sections(JAVA_PAGE.read_text(encoding="utf-8"))
    table = render_table(wrapped, sections)
    page = replace_table(PAGE.read_text(encoding="utf-8"), table)
    files[PAGE] = replace_between(page, SEC_BEGIN, SEC_END, render_sections(plans))
    return files


def main() -> None:
    """Write the files, or with --check compare them with the disk."""
    files = build()
    bad = []
    for path, text in files.items():
        current = path.read_text(encoding="utf-8") if path.exists() else None
        if "--check" in sys.argv[1:]:
            if current != text:
                bad.append(str(path.relative_to(ROOT)))
        elif current != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if bad:
        message = "files differ from the generator output: " + ", ".join(bad)
        fail(message)


if __name__ == "__main__":
    main()
