"""Generate scalar Octave/MATLAB bindings from the public C declarations."""

import argparse
import difflib
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
PREFIX = "rm_cubiceos_"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"
STRUCTS = {"component": ["tc", "pc", "omega"], "mix_params": ["a", "b", "da_dt"]}


def declarations() -> tuple[dict, list]:
    """Separate scalar signatures from slice, buffer, and callback forms."""
    header = (ROOT / "capi/include/ricemath_cubiceos.h").read_text(encoding="utf-8")
    bound, skipped = {}, []
    for name, signature in re.findall(r"int32_t rm_cubiceos_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name in {"error_kind", "mixture_check"}:
            continue
        args = [re.fullmatch(r"(.+?)[ *]+(\w+)", p.strip()).groups() for p in signature.split(",")]
        if "size_t" in signature or "mixture" in signature or "callback" in signature:
            skipped.append(name)
        else:
            bound[name] = args[:-2]
    skipped.append("mixture_check")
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
    lines += [f"    {out_type} result;", "    rm_cubiceos_error_detail detail;",
        f"    int32_t status = {PREFIX}{name}{suffix}({', '.join([*call, '&result', '&detail'])});",
        "    checked(status, &detail);"]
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
        lines += ["    mxArray *out = mxCreateNumericMatrix(1, 1, cls, mxREAL);",
                  "    put(out, 0, (double)result);", "    return out;"]
    if not single:
        lines = [line.replace("(double)", "") if "result.count" not in line else line
                 for line in lines]
    return (
        f"static mxArray *call_{name}{suffix}(const mxArray *const *in, mwIndex i, mxClassID cls)\n"
        "{\n" + "\n".join(lines) + "\n}\n"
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
        f"function out = {usage}\n% {name.upper()} Call the C library {name} function.\n"
        f"% Usage: out = ricemath.cubiceos.{usage}\n"
        "% Inputs: real arrays, singleton dimensions broadcast; single selects f32.\n"
        "% SI units: t, tc in K; p, pc in Pa; v, b in m^3/mol; a in Pa m^6/mol^2.\n"
        "% comp fields: tc, pc, omega; params fields: a, b, da_dt (Pa m^6/mol^2/K).\n"
        "% family: 0 vdW, 1 SRK, 2 PR, 3 PR78; phase: 0 liquid, 1 vapor, 2 stable.\n"
        f"% Outputs: {units}; struct fields use the units of their C counterparts.\n"
        "% z_roots: count, z; reduced: a, b (C struct field names).\n"
        "% Errors: ricemath:cubiceos:<C kind name>, with field and reason.\n"
        + COPYRIGHT
        + f"    out = ricemath_cubiceos_call('{name}', {{{', '.join(flat)}}});\nend\n"
    )


def generate(bound: dict) -> dict:
    """Return every generated file in memory."""
    files = {"miss_hit.cfg": "enable: false\n"}
    table = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"]
    entries = []
    for name, args in bound.items():
        table.extend(adapter(name, args, single=single) for single in (False, True))
        count = sum(len(STRUCTS.get(k.removeprefix("const " + PREFIX), [n])) for k, n in args)
        entries.append(f'    {{"{name}", {count}, call_{name}, call_{name}_f32}}')
        files[f"+ricemath/+cubiceos/{name}.m"] = wrapper(name, args)
    table.append("static const Entry entries[] = {\n" + ",\n".join(entries) + "\n};\n")
    files["ricemath_cubiceos_mex_table.h"] = "".join(table)
    for name in ("version", "functions"):
        files[f"+ricemath/+cubiceos/{name}.m"] = (
            f"function out = {name}()\n% {name.upper()} Query the C MEX gateway.\n"
            f"% Usage: out = ricemath.cubiceos.{name}()\n"
            "% Outputs: version string or function names.\n"
            + COPYRIGHT
            + f"    out = ricemath_cubiceos_mex('{name}');\nend\n"
        )
    return files


def main() -> int:
    """Generate files, check them with diffs, or list supported/skipped names."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    options = parser.parse_args()
    bound, skipped = declarations()
    if options.list or options.list_skipped:
        names = skipped if options.list_skipped else [*bound, "version", "functions"]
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
                print("".join(diff))
                failed = True
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(new, encoding="utf-8")
        else:
            path.unlink()
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
