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


def sub(text: str, single: bool) -> str:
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


def plan_scalar(plan: Plan, param: CParam, single: bool) -> None:
    """Plan a parameter that is passed by value."""
    name, ctype = param.sname, param.ctype
    real = "Float" if single else "Double"
    if ctype == "int32_t" and name in ENUMS:
        plan.sig.append(f"{name}: {ENUMS[name]}")
        plan.args.append(f"{name}.rawValue")
        plan.decode.append(f"let {name} = try {ENUMS[name]}(code: Int32(r.next()))")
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


def plan_input_pointer(plan: Plan, param: CParam, single: bool) -> None:
    """Plan a const pointer parameter."""
    name, target = param.sname, param.target
    real = "Float" if single else "Double"
    suffix = "F32" if single else ""
    if target.startswith("rm_cubiceos_mixture"):
        plan.sig.append(f"{name}: Mixture{suffix}")
        plan.args.append("mp")
        plan.mixture = True
        plan.decode.append(f"let {name} = try r.mixture{suffix}()")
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


def plan_comps(plan: Plan, param: CParam, single: bool) -> None:
    """Plan an array of components."""
    suffix = "F32" if single else ""
    name = param.sname
    plan.sig.append(f"{name}: [Component{suffix}]")
    plan.pre.append(f"let c_{name} = {name}.map {{ $0.c }}")
    plan.args.append(f"c_{name}")
    plan.decode.append(f"let {name} = try r.components{suffix}()")
    plan.decode.append(f"let n = {name}.count")


def plan_output(plan: Plan, param: CParam, single: bool) -> None:
    """Plan a pointer that the call writes."""
    func, name, target = plan.func, param.name, param.target
    sname = param.sname
    real = "Float" if single else "Double"
    count = count_expr(func)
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
    elif name in {"out", "tm", "t_out"} and func.base not in ARRAY_OUT and not any(
            p.name == "out_len" for p in func.params) and func.base not in {"stability_test"}:
        plan.pre.append(f"var {sname}: {real} = 0")
        plan.args.append(f"&{sname}")
    elif name in {"tm", "t_out"}:
        plan.pre.append(f"var {sname}: {real} = 0")
        plan.args.append(f"&{sname}")
    else:
        plan.pre.append(f"var {sname} = [{real}](repeating: 0, count: {{N:{name}}})")
        plan.args.append(f"&{sname}")


def plan_function(func: CFunc) -> Plan:
    """Make the plan of one wrapper from the C signature."""
    plan = Plan(func)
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
            plan_scalar(plan, param, single)
        elif param.target.startswith("rm_cubiceos_component") and name == "comps":
            plan_comps(plan, param, single)
        elif param.is_const:
            plan_input_pointer(plan, param, single)
        else:
            plan_output(plan, param, single)
    plan.pre = [re.sub(r"\{N:(\w+)\}", lambda m: length_of(func, m[1]), line)
                for line in plan.pre]
    if plan.sig and plan.sig[0].split(": ")[1].startswith("["):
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
        if outs and func.base in ARRAY_OUT:
            plan.ret = f"[{'Float' if func.single else 'Double'}]"
            plan.expr = "out"
        elif outs and any(p.name == "out_len" for p in func.params):
            plan.ret = f"[{'Float' if func.single else 'Double'}]"
            plan.expr = "out"
        elif outs:
            plan.ret = "Float" if func.single else "Double"
            plan.expr = "out"


def plan_propagate(func: CFunc, params: list[CParam]) -> Plan:
    """Make the plan of a propagate wrapper."""
    plan = Plan(func)
    single = func.single
    real = "Float" if single else "Double"
    suffix = "F32" if single else ""
    plan.replay = False
    for param in params:
        name = param.name
        if param.name in {"value", "std_dev", "corr"}:
            continue
        if not param.is_pointer:
            plan_scalar(plan, param, single)
    outputs = UNCERTAIN_OUT.get(func.base, 1)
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
