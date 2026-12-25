"""Generate Octave/MATLAB bindings from the public C declarations."""

import argparse
import difflib
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
PREFIX = "rm_cubiceos_"
STRUCTS = {"component": ["tc", "pc", "omega"], "mix_params": ["a", "b", "da_dt"],
           "mixture": ["comps.tc", "comps.pc", "comps.omega", "kij", "family"]}


# C exports that the MATLAB binding does not wrap yet; a later task adds them.
LATER = frozenset({"phase_envelope_size"})

# The PH and PS flash, the critical point and the phase envelope: the MATLAB inputs, in order.
# A mixture is five inputs; "n" is an integer count and "i" an integer code.
ENERGY = {
    "ph_flash": "MVVVffff", "ps_flash": "MVVVffff",
    "critical_point": "MV", "critical_point_from": "MVff",
    "phase_envelope": "MVfn", "phase_envelope_with_options": "MVfifn",
    "full_phase_envelope": "MVffn",
}
ENERGY_NAMES = {
    "M": ["mixture"], "V": ["z", "coefficients", "reference"],
}


def signature(name: str) -> list:
    """Read argument base types and names from the public header."""
    header = (ROOT / "capi/include/ricemath_cubiceos.h").read_text(encoding="utf-8")
    match = re.search(r"int32_t rm_cubiceos_" + name + r"\(([^;]+)\);", header)
    if match is None:
        message = f"Missing C declaration: {PREFIX}{name}"
        raise ValueError(message)
    args = []
    for param in match[1].split(","):
        argument = re.fullmatch(r"(.+?)[ *]+(\w+)", param.strip())
        if argument is None:
            message = f"Invalid C argument in {PREFIX}{name}: {param}"
            raise ValueError(message)
        args.append(argument.groups())
    return args


def sliced(name: str) -> bool:
    """Identify declarations that use slices or mixtures."""
    return any(k == "size_t" or "mixture" in k for k, _ in signature(name))


def declarations() -> tuple[dict, list]:
    """Expose inputs while keeping caller buffers inside the gateway."""
    header = (ROOT / "capi/include/ricemath_cubiceos.h").read_text(encoding="utf-8")
    bound = {}
    skipped = []
    for name in re.findall(r"int32_t rm_cubiceos_(\w+)\(", header):
        if name.endswith("_f32") or name == "error_kind":
            continue
        if name in LATER:
            skipped.append(name)
            continue
        if name in ENERGY:
            bound[name] = []
            continue
        args = signature(name)
        if sliced(name):
            bound[name] = [(k, n) for k, n in args if k.startswith("const ")
                           or (k in {"double", "int32_t"} and n not in {"out", "tm", "work",
                                                                      "k", "x", "y"})]
            # Real pointer inputs are const; mutable pointers are outputs or scratch.
        else:
            bound[name] = args[:-2]
    return bound, skipped


def adapter(name: str, args: list, *, single: bool) -> str:
    """Write a scalar adapter, keeping all formulas in the C library."""
    suffix, real = ("_f32", "float") if single else ("", "double")
    lines, call, flat = [], [], []
    for kind, arg in args:
        struct = kind.removeprefix("const " + PREFIX)
        fields = STRUCTS.get(struct, [])
        flat.extend(f"{arg}.{field}" if field else arg for field in fields or [""])
        start = len(flat) - len(fields)
        values = [f"({real})number(in[{start + j}], i)" for j in range(len(fields))]
        if fields:
            lines.append(f"    {PREFIX}{struct}{suffix} {arg} = {{{', '.join(values)}}};")
            call.append(f"&{arg}")
        else:
            value = f"number(in[{len(flat) - 1}], i)"
            call.append(f"enum_code({value})" if kind == "int32_t" else f"({real}){value}")
    output = "roots" if name == "z_roots" else "reduced_values" if name == "reduced" else ""
    out_type = f"{PREFIX}{output}{suffix}" if output else real
    widths = {"saturation_z": 2, "alpha_derivs": 3, "pure_a_derivs": 3, "ln_phi_alpha": 2}
    width = widths.get(name, 1)
    pair = width > 1
    result = "result" if pair else "&result"
    lines += [f"    {out_type} result" + (f"[{width}];" if pair else ";"),
        f"    int32_t status = {PREFIX}{name}{suffix}({', '.join([*call, result, 'detail'])});",
        "    if (status != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }"]
    if output:
        fields = ["count", "z"] if output == "roots" else ["a", "b"]
        quoted = ", ".join(f'"{f}"' for f in fields)
        lines.append(f"    const char *fields[] = {{{quoted}}};")
        lines.append("    mxArray *out = mxCreateStructMatrix(1, 1, 2, fields);")
        for field in fields:
            size = 3 if field == "z" else 1
            lines.append(f"    mxArray *{field} = mxCreateNumericMatrix(1, {size}, cls, mxREAL);")
            for j in range(size):
                value = f"result.z[{j}]" if field == "z" else f"result.{field}"
                lines.append(f"    put({field}, {j}, (double){value});")
            lines.append(f'    mxSetField(out, 0, "{field}", {field});')
        lines.append("    return out;")
    else:
        length = width
        lines.append(f"    mxArray *out = mxCreateNumericMatrix(1, {length}, cls, mxREAL);")
        if pair:
            lines.extend(f"    put(out, {j}, (double)result[{j}]);" for j in range(width))
        else:
            lines.append("    put(out, 0, (double)result);")
        lines.append("    return out;")
    if not single:
        lines = [line.replace("(double)", "") if "result.count" not in line else line
                 for line in lines]
    return (
        f"static mxArray *call_{name}{suffix}(const mxArray *const *in, mwIndex i, "
        "mxClassID cls, rm_cubiceos_error_detail *detail)\n"
        "{\n" + "\n".join(lines) + "\n}\n"
    )


def slice_inputs(args: list, suffix: str, real: str) -> tuple:
    """Flatten mixture fields and retain every input slice length."""
    lines, call, sizes = [], [], {}
    offset = 0
    for kind, arg in args:
        struct = kind.removeprefix("const " + PREFIX)
        if struct in {"mixture", "component"}:
            lines += [f"    {PREFIX}component{suffix} comps[RM_CUBICEOS_MAX_COMPONENTS];",
                      f"    size_t n = components{suffix}(in + {offset}, comps);"]
            sizes["comps_len"] = "n"
            if struct == "mixture":
                lines += [f"    {PREFIX}mixture{suffix} mixture = {{comps, n,",
                          (f"        vector(in[{offset + 3}], &empty), "
                           f"mxGetNumberOfElements(in[{offset + 3}]),"),
                          f"        enum_code(scalar(in[{offset + 4}]))}};"]
                call.append("&mixture")
                offset += 5
            else:
                call.append("comps")
                offset += 3
        elif kind.startswith("const "):
            lines.append(f"    const {real} *{arg} = vector(in[{offset}], &empty);")
            call.append(arg)
            sizes[arg + "_len"] = f"mxGetNumberOfElements(in[{offset}])"
            offset += 1
        else:
            value = f"scalar(in[{offset}])"
            call.append(f"enum_code({value})" if kind == "int32_t" else f"({real}){value}")
            offset += 1
    return lines, call, sizes


def slice_results(outputs: list) -> list:
    """Build named MATLAB results from C scalar, struct, and buffer outputs."""
    lines = []
    for arg, fields in outputs:
        if fields:
            quoted = ", ".join(f'"{f}"' for f in fields)
            lines += [f"    const char *fields_{arg}[] = {{{quoted}}};",
                      (f"    mxArray *result_{arg} = "
                       f"mxCreateStructMatrix(1, 1, {len(fields)}, fields_{arg});")]
            for field in fields:
                lines += [f"    mxArray *value_{field} = mxCreateNumericMatrix(1, 1, cls, mxREAL);",
                          f"    put(value_{field}, 0, (double){arg}.{field});",
                          f'    mxSetField(result_{arg}, 0, "{field}", value_{field});']
    if not outputs:
        lines += ["    return mxCreateNumericMatrix(0, 1, cls, mxREAL);"]
    elif len(outputs) == 1:
        lines.append(f"    return result_{outputs[0][0]};")
    else:
        quoted = ", ".join(f'"{arg}"' for arg, _ in outputs)
        lines += [f"    const char *fields[] = {{{quoted}}};",
                  f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(outputs)}, fields);"]
        lines.extend(f'    mxSetField(result, 0, "{arg}", result_{arg});' for arg, _ in outputs)
        lines.append("    return result;")
    return lines


def slice_adapter(name: str, args: list, *, single: bool) -> str:
    """Marshal vectors and C-owned result shapes without changing any formulas."""
    suffix, real = ("_f32", "float") if single else ("", "double")
    lines, call, sizes = slice_inputs(args, suffix, real)
    outputs = []
    extent = "n" if "comps_len" in sizes else next(iter(sizes.values()), "1")
    lines.insert(0, f"    {real} empty = 0;")
    # Rebuild the C call in declaration order, inserting lengths and owned buffers.
    inputs = iter(call)
    call = []
    for kind, arg in signature(name)[:-1]:
        if (kind, arg) in args:
            call.append(next(inputs))
        elif kind == "size_t":
            call.append(sizes.get(arg, "3 * n" if arg == "work_len" else extent))
        elif arg == "work":
            lines.append(f"    {real} work[3 * RM_CUBICEOS_MAX_COMPONENTS];")
            call.append("work")
        else:
            struct = kind.removeprefix(PREFIX)
            fields = {"mix_params": ["a", "b", "da_dt"],
                      "flash": ["v", "z_liquid", "z_vapor", "phase", "iterations"]}.get(struct)
            if fields:
                lines.append(f"    {kind}{suffix} {arg};")
                call.append("&" + arg)
                outputs.append((arg, fields))
            else:
                length = "1"
                if (arg in {"x", "y", "k"}
                        or (name in {"ln_phi", "stability_test"} and arg == "out")):
                    length = extent
                lines += [(f"    mxArray *result_{arg} = "
                           f"mxCreateNumericMatrix((mwSize)({length}), 1, cls, mxREAL);")]
                call.append(f"vector(result_{arg}, &empty)")
                outputs.append((arg, None))
    lines += [
              f"    int32_t status = {PREFIX}{name}{suffix}({', '.join([*call, 'detail'])});",
              "    if (status != 0) {"]
    lines.extend(f"        mxDestroyArray(result_{arg});" for arg, fields in outputs if not fields)
    lines += ["        return mxCreateDoubleMatrix(0, 0, mxREAL);", "    }"]
    lines.extend(slice_results(outputs))
    if not single:
        lines = [line.replace("(double)", "") for line in lines]
    return (f"static mxArray *call_{name}{suffix}"
            "(const mxArray *const *in, mwIndex i, mxClassID cls, "
            "rm_cubiceos_error_detail *detail)\n"
            "{\n    (void)i;\n" + "\n".join(lines) + "\n}\n")


def energy_names(name: str) -> list:
    """Name the MATLAB inputs of an energy function, as in the other bindings."""
    names = {"ph_flash": "mixture z coefficients reference p target t_min t_max",
             "ps_flash": "mixture z coefficients reference p target t_min t_max",
             "critical_point": "mixture z", "critical_point_from": "mixture z t_guess v_guess",
             "phase_envelope": "mixture z t npoints",
             "phase_envelope_with_options": "mixture z t branch step npoints",
             "full_phase_envelope": "mixture z t step npoints"}
    return names[name].split()


def energy_inputs(name: str, suffix: str, real: str) -> tuple:
    """Read the inputs of an energy function: lines, the C call list and the counts."""
    lines = [f"    {real} empty = 0;",
             f"    {PREFIX}component{suffix} comps[RM_CUBICEOS_MAX_COMPONENTS];",
             f"    size_t n = components{suffix}(in, comps);",
             f"    {PREFIX}mixture{suffix} mixture = {{comps, n, vector(in[3], &empty),",
             "        mxGetNumberOfElements(in[3]), enum_code(scalar(in[4]))};"]
    lines[-1] = lines[-1].replace("))};", "))};")
    lines[-2:] = [f"    {PREFIX}mixture{suffix} mixture = {{comps, n, vector(in[3], &empty),",
                  "        mxGetNumberOfElements(in[3]), enum_code(scalar(in[4]))};"]
    call = ["&mixture"]
    kinds = ENERGY[name]
    index = 5
    vectors = 0
    for kind, arg in zip(kinds[1:], energy_names(name)[1:], strict=True):
        if kind == "V":
            lines.append(f"    const {real} *{arg} = vector(in[{index}], &empty);")
            lines.append(f"    const size_t {arg}_len = mxGetNumberOfElements(in[{index}]);")
            call.extend([arg, f"{arg}_len"])
            vectors += 1
        elif kind == "n":
            lines.append(f"    const size_t {arg} = count_input(scalar(in[{index}]));")
        elif kind == "i":
            lines.append(f"    const int32_t {arg} = branch_code(scalar(in[{index}]));")
            call.append(arg)
        else:
            lines.append(f"    const {real} {arg} = ({real})scalar(in[{index}]);")
            call.append(arg)
        index += 1
    return lines, call


FIELD = ('    mxSetField({s}, 0, "{f}", {v});')


def energy_adapter(name: str, *, single: bool) -> str:
    """Write the adapter of an energy function: all work stays in the C library."""
    suffix, real = ("_f32", "float") if single else ("", "double")
    lines, call = energy_inputs(name, suffix, real)
    names = energy_names(name)
    fn = f"{PREFIX}{name}{suffix}"
    if name in {"ph_flash", "ps_flash"}:
        lines += [f"    {real} x[RM_CUBICEOS_MAX_COMPONENTS] = {{0}};",
                  f"    {real} y[RM_CUBICEOS_MAX_COMPONENTS] = {{0}};",
                  f"    {real} t_out = 0;", f"    {PREFIX}flash{suffix} out = {{0}};",
                  f"    if (z_len != n) {{ invalid(\"z must have one value for each component\"); }}",
                  f"    int32_t status = {fn}({', '.join(call)}, x, y, n, &t_out, &out, detail);"]
        fields = ["t", "v", "z_liquid", "z_vapor", "phase", "iterations", "x", "y"]
        build = ["    mxArray *result = mxCreateStructMatrix(1, 1, 8, fields);",
                 "    mxSetField(result, 0, \"t\", scalar_result(cls, (double)t_out));"]
        build += [f'    mxSetField(result, 0, "{f}", scalar_result(cls, (double)out.{f}));'
                  for f in fields[1:6]]
        build += [f'    mxSetField(result, 0, "{v}", column_result(cls, n, {v}));' for v in "xy"]
    elif name.startswith("critical"):
        lines += [f"    {real} out[3] = {{0}};",
                  f"    int32_t status = {fn}({', '.join(call)}, out, detail);"]
        fields = ["t", "p", "v"]
        build = ["    mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);"]
        build += [f'    mxSetField(result, 0, "{f}", scalar_result(cls, (double)out[{j}]));'
                  for j, f in enumerate(fields)]
    else:
        full = name == "full_phase_envelope"
        total = "2 * npoints + 1" if full else "npoints"
        lines += [f"    const size_t total = {total};",
                  f"    {real} *points = ({real} *)mxCalloc(4 * total, sizeof({real}));",
                  f"    {real} *incipient = ({real} *)mxCalloc(n * total, sizeof({real}));",
                  f"    {real} values[11] = {{0}};",
                  "    size_t sizes[3] = {0, 0, 0};"]
        head = [c for c in call if c not in {"npoints"}]
        extra = ", values" if full else ""
        lines.append(f"    int32_t status = {fn}({', '.join(head)}, "
                     f"{'npoints, ' if name == 'phase_envelope_with_options' else ''}"
                     f"{'npoints, ' if full else ''}"
                     f"points, 4 * total, incipient, n * total, sizes{extra}, detail);")
        fields = ["points", "incipient", "count", "max_temperature_index", "max_pressure_index"]
        if full:
            fields = ["points", "incipient", "count", "critical_index", "critical",
                      "max_temperature", "max_pressure"]
        build = [f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, fields);",
                 '    mxSetField(result, 0, "points", matrix_result(cls, sizes[0], 4, points, 4));',
                 '    mxSetField(result, 0, "incipient", '
                 "matrix_result(cls, sizes[0], n, incipient, n));",
                 '    mxSetField(result, 0, "count", scalar_result(cls, (double)sizes[0]));']
        if full:
            build += ['    mxSetField(result, 0, "critical_index", '
                      "scalar_result(cls, (double)sizes[1] + 1));",
                      '    mxSetField(result, 0, "critical", '
                      "matrix_result(cls, 1, 3, values, 3));",
                      '    mxSetField(result, 0, "max_temperature", '
                      "matrix_result(cls, 1, 4, values + 3, 4));",
                      '    mxSetField(result, 0, "max_pressure", '
                      "matrix_result(cls, 1, 4, values + 7, 4));"]
        else:
            build += ['    mxSetField(result, 0, "max_temperature_index", '
                      "scalar_result(cls, (double)sizes[1] + 1));",
                      '    mxSetField(result, 0, "max_pressure_index", '
                      "scalar_result(cls, (double)sizes[2] + 1));"]
        build = [*build]
    quoted = ", ".join(f'"{f}"' for f in fields)
    lines.append(f"    const char *fields[] = {{{quoted}}};")
    lines.append("    if (status != 0) {")
    if name.endswith("envelope") or "envelope_with" in name:
        lines += ["        mxFree(points);", "        mxFree(incipient);"]
    lines += ["        return mxCreateDoubleMatrix(0, 0, mxREAL);", "    }"]
    lines += build
    if "envelope" in name:
        lines += ["    mxFree(points);", "    mxFree(incipient);"]
    lines.append("    return result;")
    if not single:
        lines = [line.replace("(double)", "") for line in lines]
    return (f"static mxArray *call_{name}{suffix}"
            "(const mxArray *const *in, mwIndex i, mxClassID cls, "
            "rm_cubiceos_error_detail *detail)\n"
            "{\n    (void)i;\n" + "\n".join(lines) + "\n}\n")


def energy_wrapper(name: str) -> str:
    """Generate the public function of an energy function."""
    names = energy_names(name)
    flat = ["mixture.comps.tc", "mixture.comps.pc", "mixture.comps.omega", "mixture.kij",
            "mixture.family", *names[1:]]
    usage = f"{name}({', '.join(names)})"
    return (
        f"function varargout = {usage}\n% {name.upper()} Call the C library {name} function.\n"
        f"% Usage: out = ricemath.cubiceos.{usage}\n"
        "% Inputs: real vectors and scalar state in SI units; single selects f32.\n"
        "% Mixtures: comps.tc/pc/omega vectors, kij vector (empty means none), family.\n"
        "% Outputs: a struct; envelope points are rows of t (K), p (Pa), z_liquid, z_vapor.\n"
        "% Indices in the result start at 1 (the C library starts at 0).\n"
        "% Errors: one output throws; [out, err] returns C status and set detail fields.\n"
        "% Copyright (c) 2026 Kevin J. Rice\n"
        f"    [varargout{{1:nargout}}] = ricemath_cubiceos_call('{name}', "
        f"{{{', '.join(flat)}}}, true);\nend\n"
    )


def wrapper(name: str, args: list) -> str:
    """Generate public help and flatten named scalar struct fields."""
    flat = []
    for kind, arg in args:
        fields = STRUCTS.get(kind.removeprefix("const " + PREFIX), [])
        flat.extend(f"{arg}.{field}" for field in fields) if fields else flat.append(arg)
    usage = f"{name}({', '.join(arg for _, arg in args)})"
    units = "Pa" if "pressure" in name else "K" if "temperature" in name else "dimensionless"
    units = {"pure_a": "Pa m^6/mol^2", "pure_da_dt": "Pa m^6/mol^2/K",
             "pure_b": "m^3/mol"}.get(name, units)
    return (
        f"function varargout = {usage}\n% {name.upper()} Call the C library {name} function.\n"
        f"% Usage: out = ricemath.cubiceos.{usage}\n"
        + ("% Inputs: real vectors and scalar state; single selects f32.\n"
         "% Mixtures: comps.tc/pc/omega vectors, kij vector (empty means none), family.\n"
         "% Multiple outputs: struct fields named as C arguments; buffers are column vectors.\n"
         if sliced(name) else
         "% Inputs: real arrays, singleton dimensions broadcast; single selects f32.\n")
        + "% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).\n"
        "% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).\n"
        f"% Outputs: {units}; struct fields use the units of their C counterparts.\n"
        "% z_roots: count, z; reduced: a, b (C struct field names).\n"
        "% Errors: one output throws; [out, err] returns C status and set detail fields.\n"
        "% Copyright (c) 2026 Kevin J. Rice\n"
        f"    [varargout{{1:nargout}}] = ricemath_cubiceos_call('{name}', {{{', '.join(flat)}}}"
        + (", true" if sliced(name) else "") + ");\nend\n"
    )


def exact_names(name: str) -> list | None:
    """Return the exact arguments of a measured call, or None when there is no such call."""
    header = (ROOT / "capi/include/ricemath_cubic_eos_uncertain.h").read_text(encoding="utf-8")
    match = re.search(r"int32_t rm_cubiceos_" + name + r"_propagate\(([^;]+)\);", header)
    if match is None:
        return None
    names = [p.strip().rsplit(" ", 1)[-1].strip("*") for p in match[1].split(",")]
    return names[:names.index("value")]


def uncertain_adapter(name: str, args: list, exact: list, *, single: bool) -> tuple:
    """Write a measured adapter that passes plain-order values to the C propagate call."""
    suffix, real = ("_f32", "float") if single else ("", "double")
    flat = []
    for kind, arg in args:
        fields = STRUCTS.get(kind.removeprefix("const " + PREFIX), [])
        flat.extend((kind, field) if fields else (kind, arg) for field in fields or [arg])
    names = [n for _, n in flat]
    live = [j for j, n in enumerate(names) if n not in exact]
    width = {"saturation_z": 2, "alpha_derivs": 3, "pure_a_derivs": 3, "ln_phi_alpha": 2,
             "z_roots": 3}.get(name, 1)
    call = []
    lines = [f"    const {real} *v = (const {real} *)mxGetData(in[0]);",
             f"    const {real} *s = (const {real} *)mxGetData(in[1]);"]
    for arg in exact:
        j = names.index(arg)
        lines.append(f'    if (s[{j}] != 0) {{ invalid("{arg} must be a plain number"); }}')
        kind = flat[j][0]
        call.append(f"enum_code((double)v[{j}])" if kind == "int32_t" else f"v[{j}]")
    count = len(live)
    lines += [f"    const {real} rv[{count}] = {{{', '.join(f'v[{j}]' for j in live)}}};",
              f"    const {real} rs[{count}] = {{{', '.join(f's[{j}]' for j in live)}}};",
              f"    {real} ov[{width}];", f"    {real} os[{width}];",
              f"    {real} og[{width * count}];", f"    int32_t on[{width}];",
              f"    double dv[{width}];", f"    double ds[{width}];",
              f"    double dg[{width * count}];",
              (f"    int32_t status = {PREFIX}{name}_propagate{suffix}("
               f"{', '.join([*call, 'rv', 'rs', 'NULL', 'ov', 'os', 'og', 'on', 'detail'])});"),
              "    if (status != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }",
              f"    for (size_t j = 0; j < {width}; ++j) {{",
              "        dv[j] = (double)ov[j]; ds[j] = (double)os[j]; }",
              f"    for (size_t j = 0; j < {width * count}; ++j) {{ dg[j] = (double)og[j]; }}",
              (f"    return uresult(mxGetClassID(in[0]), {width}, {count}, names_{name}, "
               "dv, ds, dg, on);")]
    quoted = ", ".join(f'"{names[j]}"' for j in live)
    header = "" if single else f"static const char *const names_{name}[] = {{{quoted}}};\n"
    return (header +
            f"static mxArray *ucall_{name}{suffix}(const mxArray *const *in, "
            "rm_cubiceos_error_detail *detail)\n{\n" + "\n".join(lines) + "\n}\n"), len(flat)


def generate(bound: dict) -> dict:
    """Return every generated file in memory."""
    files = {"miss_hit.cfg": "enable: false\n"}
    table = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"]
    entries = []
    uentries = []
    for name, args in bound.items():
        exact = exact_names(name)
        if exact is None or sliced(name):
            continue
        for single in (False, True):
            text, count = uncertain_adapter(name, args, exact, single=single)
            table.append(text)
        uentries.append(f'    {{"{name}", ucall_{name}, ucall_{name}_f32, {count}}}')
    for name, args in bound.items():
        if name in ENERGY:
            table.extend(energy_adapter(name, single=single) for single in (False, True))
            count = 5 + len(ENERGY[name]) - 1
            entries.append(f'    {{"{name}", call_{name}, call_{name}_f32, {count}, 1}}')
            files[f"+ricemath/+cubiceos/{name}.m"] = energy_wrapper(name)
            continue
        table.extend((slice_adapter if sliced(name) else adapter)(name, args, single=single)
                     for single in (False, True))
        count = sum(len(STRUCTS.get(k.removeprefix("const " + PREFIX), [n])) for k, n in args)
        entries.append(f'    {{"{name}", call_{name}, call_{name}_f32, {count}, '
                       f'{int(sliced(name))}}}')
        files[f"+ricemath/+cubiceos/{name}.m"] = wrapper(name, args)
    table.extend(("static const Entry entries[] = {\n" + ",\n".join(entries) + "\n};\n",
                  "static const UEntry uentries[] = {\n" + ",\n".join(uentries) + "\n};\n"))
    files["ricemath_cubiceos_mex_table.h"] = "".join(table)
    for name in ("version", "functions"):
        files[f"+ricemath/+cubiceos/{name}.m"] = (
            f"function out = {name}()\n% {name.upper()} Query the C MEX gateway.\n"
            f"% Usage: out = ricemath.cubiceos.{name}()\n"
            "% Outputs: version string or function names.\n"
            "% Copyright (c) 2026 Kevin J. Rice\n"
            f"    out = ricemath_cubiceos_mex('{name}');\nend\n"
        )
    return files


def main() -> int:
    """Generate files, check them with diffs, or list supported/skipped names."""
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("check", "list", "list-skipped"):
        parser.add_argument("--" + flag, action="store_true")
    options = parser.parse_args()
    bound, skipped = declarations()
    if options.list or options.list_skipped:
        names = skipped if options.list_skipped else [*bound, "version", "functions"]
        if names:
            print("\n".join(sorted(names)))
        return 0
    files = generate(bound)
    existing = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()}
    failed = False
    for name in sorted(files.keys() | existing):
        path = DEST / name
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        new = files.get(name, "")
        if options.check:
            if old != new or name not in files:
                diff = difflib.unified_diff(
                    old.splitlines(keepends=True), new.splitlines(keepends=True),
                    fromfile=name, tofile=name + " (generated)")
                print("".join(diff) or f"--- {name}\n+++ /dev/null\n")
                failed = True
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(new, encoding="utf-8")
        else:
            path.unlink()
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
