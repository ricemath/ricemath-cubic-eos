"""Write the PHP declarations, the wrapper class and the page tables from the C headers.

Run `python3 -I tools/gen_php.py` to write the files. Run it with `--check` to fail when a
file on disk differs from the text that this tool makes.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    ROOT / "capi/include/ricemath_cubiceos.h",
    ROOT / "capi/include/ricemath_cubic_eos_uncertain.h",
)
REFERENCE = ROOT / "docs/pages/functions.md"
PAGE = ROOT / "php/README.md"
SRC = ROOT / "php/src"
TSV = ROOT / "php/not-in-this-package.tsv"
PREFIX = "rm_cubiceos_"
TABLE_MARKS = ("<!-- php-function-table:begin -->", "<!-- php-function-table:end -->")
SECTION_MARKS = ("<!-- php-function-sections:begin -->", "<!-- php-function-sections:end -->")
GENERATED = "DO NOT EDIT. This file is written by tools/gen_php.py from the C headers."
FUNCTION = re.compile(r"^(int32_t|const char \*)\s*(\w+)\((.*)\);$")
TYPEDEF = re.compile(r"^typedef struct (\w+) \{ (.*) \} (\w+);$")
DEFINE = re.compile(r"^#define RM_CUBICEOS_(\w+) (\(?-?[\d.]+\)?)$")
REAL_TYPES = ("double", "float")
INT_TYPES = ("int32_t", "uint32_t", "uint64_t", "size_t")
OUT_COUNT = {
    "alpha_derivs": 3, "pure_a_derivs": 3, "z_roots": 3, "ln_phi_alpha": 2,
    "saturation_z": 2, "critical_point": 3, "critical_point_from": 3,
}
OUT_EXTRA = {"mixture_ln_phi_alpha": "n+1", "ge_ln_phi": "n+1"}
NOT_WRAPPED = (
    ("phase_envelope", "The caller chooses the size of its point buffers; use the C library."),
    ("ph_flash", "It needs caller buffers of sizes that depend on the call; use the C library."),
    ("ps_flash", "It needs caller buffers of sizes that depend on the call; use the C library."),
    ("ge_params", "The header does not state the number of its result values."),
    ("error_kind", "A status code never goes back to the caller; the exception holds the kind."),
)


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    pointer: bool
    const: bool


@dataclass
class CFunction:
    """One C function of the headers."""

    name: str
    returns: str
    params: list[Param]


def fail(text: str) -> None:
    """Print the text and stop with a failure code."""
    print(f"gen_php: {text}", file=sys.stderr)
    sys.exit(1)


def read_headers() -> list[str]:
    """Return the lines of both headers."""
    lines: list[str] = []
    for path in HEADERS:
        lines.extend(path.read_text(encoding="utf-8").splitlines())
    return lines


def parse_param(text: str) -> Param:
    """Read one C parameter."""
    text = text.strip()
    const = text.startswith("const ")
    body = text.removeprefix("const ").strip()
    pointer = "*" in body
    body = body.replace("*", " ")
    ctype, name = body.split()
    return Param(ctype, name, pointer, const)


def parse_functions(lines: list[str]) -> list[CFunction]:
    """Read every function prototype."""
    found = []
    for line in lines:
        match = FUNCTION.match(line)
        if not match:
            continue
        text = match[3].strip()
        params = [] if text in ("", "void") else [parse_param(p) for p in text.split(",")]
        found.append(CFunction(match[2], match[1].strip(), params))
    return found


def parse_structs(lines: list[str]) -> dict[str, list[tuple[str, str]]]:
    """Read the typedef structs: name to a list of (field, kind)."""
    structs: dict[str, list[tuple[str, str]]] = {}
    for line in lines:
        match = TYPEDEF.match(line)
        if not match:
            continue
        fields = []
        for part in match[2].split(";"):
            if not part.strip():
                continue
            fields.append(field_kind(part.strip()))
        structs.setdefault(match[3], fields)
    return structs


def field_kind(text: str) -> tuple[str, str]:
    """Return the name and the kind of one struct field."""
    array = re.match(r"(\S+) (\w+)\[(\d+)\]$", text)
    if array:
        kind = "text" if array[1] == "char" else f"real:{array[3]}"
        return array[2], kind
    ctype, name = text.rsplit(" ", 1)
    name = name.lstrip("*")
    if "*" in text:
        return name, "pointer"
    if ctype in REAL_TYPES:
        return name, "real"
    if ctype in INT_TYPES:
        return name, "int"
    return name, f"struct:{ctype}"


def php_literal(value: object) -> str:
    """Write a Python value as a PHP literal."""
    if isinstance(value, str):
        return "'" + value.replace("\\", "\\\\").replace("'", "\\'") + "'"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, int | float):
        return repr(value)
    if isinstance(value, dict):
        return "[" + ", ".join(
            f"{php_literal(k)} => {php_literal(v)}" for k, v in value.items()) + "]"
    if isinstance(value, list | tuple):
        return "[" + ", ".join(php_literal(v) for v in value) + "]"
    if value is None:
        return "null"
    message = f"cannot write {value!r}"
    raise TypeError(message)


def camel(text: str) -> str:
    """Turn snake_case into lowerCamelCase."""
    head, *rest = text.split("_")
    return head + "".join(part.capitalize() for part in rest)


def base_name(name: str) -> str:
    """Return the function name without the prefix and the form endings."""
    base = name.removeprefix(PREFIX)
    for _ in range(3):
        for ending in ("_u", "_f32", "_propagate"):
            base = base.removesuffix(ending)
    return base


def forms_of(name: str) -> str:
    """Return the form label of a function name."""
    short = name.removeprefix(PREFIX)
    if short.endswith("_u"):
        return "uncertain"
    if "_propagate" in short:
        return "propagate"
    return "float" if short.endswith("_f32") else "double"


def method_name(name: str) -> str:
    """Return the PHP method name of a C function."""
    short = name.removeprefix(PREFIX)
    if short.endswith("_u"):
        short = short.removesuffix("_u") + "_measured"
    return camel(short)


def why_not_wrapped(name: str) -> str | None:
    """Return the reason when a function is not wrapped by choice."""
    short = name.removeprefix(PREFIX)
    for part, reason in NOT_WRAPPED:
        if part in short:
            return reason
    return None


def run_end(params: list[Param], index: int) -> bool:
    """Tell whether a run of output pointers ends with a length parameter."""
    while index < len(params) and params[index].pointer and not params[index].const:
        index += 1
    return index < len(params) and params[index].name.endswith("_len") and not params[index].pointer


def out_size(function: str, name: str) -> str:
    """Return the size rule of an output array."""
    if name == "work":
        return "3n"
    return OUT_EXTRA.get(function, "n") if name == "out" else "n"


def classify_pointer(function: CFunction, index: int, structs: dict) -> list | None:
    """Return the argument token of a pointer parameter, or None when it is not known."""
    param = function.params[index]
    if function.name.endswith(("_propagate", "_propagate_f32")):
        return propagate_token(param)
    ctype = param.ctype
    if ctype.startswith("rm_cubiceos_mixture"):
        real = REAL_TYPES["_f32" in ctype]
        return ["mixture", ctype, ctype.replace("mixture", "component"), real]
    if ctype.startswith(("rm_cubiceos_component", "rm_measured_out")):
        return component_token(function, index)
    if ctype in structs:
        return ["sin" if param.const else "outs", ctype, param.name, structs[ctype]]
    if ctype in REAL_TYPES:
        return real_pointer(function, index, base_name(function.name))
    return None


def component_token(function: CFunction, index: int) -> list:
    """Return the token of a pointer to a component or to measured outputs."""
    param = function.params[index]
    ctype = param.ctype
    if ctype.startswith("rm_measured_out"):
        return ["mout", ctype, param.name, OUT_COUNT.get(base_name(function.name), 1)]
    if ctype.endswith("_u"):
        return ["mcomp", ctype]
    after = function.params[index + 1] if index + 1 < len(function.params) else None
    has_len = after is not None and after.name.endswith("_len")
    return ["comps", ctype, param.name] if has_len else ["comp", ctype]


def real_pointer(function: CFunction, index: int, short: str) -> list:
    """Return the token of a pointer to real numbers."""
    param = function.params[index]
    if param.const:
        return ["reals", param.ctype, param.name]
    if run_end(function.params, index):
        return ["outr", param.ctype, param.name, out_size(short, param.name)]
    return ["out1", param.ctype, param.name, OUT_COUNT.get(short, 1)]


def propagate_token(param: Param) -> list | None:
    """Return the token of a pointer parameter of a propagate function."""
    names = {
        "value": ["pvalue", param.ctype], "std_dev": ["pstd", param.ctype],
        "corr": ["pcorr", param.ctype], "out_value": ["pout", param.ctype, "value"],
        "out_std_dev": ["pout", param.ctype, "std"], "out_grad": ["pout", param.ctype, "grad"],
        "out_note": ["pnote"], "detail": ["detail"],
    }
    return names.get(param.name)


def classify(function: CFunction, structs: dict) -> list | None:
    """Return the token list of a function, or None when a parameter has an unknown shape."""
    tokens: list = []
    for index in range(len(function.params)):
        token = classify_param(function, index, structs)
        if token is None:
            return None
        tokens.append(token)
    return tokens


def classify_param(function: CFunction, index: int, structs: dict) -> list | None:
    """Return the token of one parameter."""
    param = function.params[index]
    if param.name == "detail":
        return ["detail"]
    if param.pointer:
        return classify_pointer(function, index, structs)
    if param.name.endswith("_len"):
        return ["len"]
    if param.ctype in REAL_TYPES:
        return ["real"]
    if param.ctype.startswith("rm_measured"):
        return ["meas", param.ctype]
    return ["int"] if param.ctype in INT_TYPES else None


@dataclass
class Wrapper:
    """A function that has a PHP method."""

    cfunc: CFunction
    method: str
    tokens: list


def php_param(function: CFunction, token: list, index: int) -> tuple[str, str] | None:
    """Return the PHP type and name of the argument that a token takes."""
    name = camel(function.params[index].name)
    kind = token[0]
    types = {
        "int": "int", "real": "float", "meas": "Measured", "mixture": "Mixture",
        "comp": "Component", "mcomp": "MeasuredComponent", "sin": "Result",
        "reals": "array", "comps": "array", "pvalue": "array", "pstd": "array",
        "pcorr": "?array",
    }
    return (types[kind], name) if kind in types else None


def php_return(function: CFunction, tokens: list) -> str:
    """Return the PHP return type of a wrapper."""
    if function.returns != "int32_t":
        return "string"
    outs = [t for t in tokens if t[0] in OUT_KINDS and t[2:3] != ["work"]]
    if any(t[0] == "pout" for t in outs):
        return "Propagated"
    if len(outs) != 1:
        return "void" if not outs else "Result"
    kind, many = outs[0][0], outs[0][-1] != 1
    types = {"out1": "array" if many else "float", "outr": "array", "outs": "Result",
             "mout": "array" if many else "UncertainResult"}
    return types[kind]


OUT_KINDS = ("out1", "outr", "outs", "mout", "pout")


def signature(wrapper: Wrapper) -> str:
    """Write the PHP signature of a wrapper."""
    parts = []
    for index, token in enumerate(wrapper.tokens):
        item = php_param(wrapper.cfunc, token, index)
        if item:
            parts.append(f"{item[0]} ${item[1]}")
    ret = php_return(wrapper.cfunc, wrapper.tokens)
    return f"{wrapper.method}({', '.join(parts)}): {ret}"


def argument_list(wrapper: Wrapper) -> str:
    """Write the PHP variables that a wrapper passes on."""
    names = []
    for index, token in enumerate(wrapper.tokens):
        item = php_param(wrapper.cfunc, token, index)
        if item:
            names.append(f"${item[1]}")
    return ", ".join(names)


def spec_of(wrapper: Wrapper) -> dict:
    """Return the spec array that the PHP invoker reads."""
    function = wrapper.cfunc
    base = base_name(function.name)
    kind = "code" if function.returns == "int32_t" else "string"
    if function.name == "rm_cubiceos_error_kind":
        kind = "int"
    return {"fn": function.name, "ret": kind, "k": OUT_COUNT.get(base, 1), "args": wrapper.tokens}


def render_method(wrapper: Wrapper) -> str:
    """Write one PHP static method."""
    ret = php_return(wrapper.cfunc, wrapper.tokens)
    body = f"Invoker::call(self::SPECS['{wrapper.cfunc.name}'], [{argument_list(wrapper)}])"
    line = f"        return {body};" if ret != "void" else f"        {body};"
    doc = f"    /** Call `{wrapper.cfunc.name}` of the C library. */"
    return f"{doc}\n    public static function {signature(wrapper)}\n    {{\n{line}\n    }}\n"


def render_class(wrappers: list[Wrapper], lines: list[str]) -> str:
    """Write the PHP class file."""
    consts = []
    for line in lines:
        found = DEFINE.match(line)
        if found:
            value = found[2].strip("()")
            consts.append(f"    public const {found[1]} = {value};")
    specs = [
        f"        {php_literal(w.cfunc.name)} => {php_literal(spec_of(w))},"
        for w in wrappers
    ]
    table = [f"        {php_literal(w.cfunc.name)} => {php_literal(w.method)}," for w in wrappers]
    head = (
        f"<?php\n// {GENERATED}\n// A thin layer: no calculation of its own.\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\CubicEos;\n\n"
        "/** One static method for each wrapped function of the C library. */\n"
        "final class Cubiceos\n{\n"
    )
    body = [
        "\n".join(consts),
        "\n    /** The C function and the PHP method of each wrapped function. */",
        "    public const FUNCTIONS = [\n" + "\n".join(table) + "\n    ];\n",
        "    /** The call description of each wrapped function. */",
        "    public const SPECS = [\n" + "\n".join(specs) + "\n    ];\n",
    ]
    body.extend(render_method(w) for w in wrappers)
    return head + "\n".join(body) + "}\n"


def render_declarations(lines: list[str], functions: list[CFunction]) -> str:
    """Write the C declarations for FFI::cdef: each type once, no preprocessor lines."""
    out = [f"/* {GENERATED} */"]
    seen = set()
    for line in lines:
        match = TYPEDEF.match(line)
        if match and match[3] not in seen:
            seen.add(match[3])
            out.append(line)
    names = {f.name for f in functions}
    for line in lines:
        found = FUNCTION.match(line)
        if found and found[2] in names:
            out.append(line)
    return "\n".join(out) + "\n"


def reference_blocks() -> dict[str, str]:
    """Read the sections of the reference page: heading to body."""
    text = REFERENCE.read_text(encoding="utf-8")
    text = re.sub(r"(?ms)^(`{3,}|~{3,})[^\n]*\n.*?^\1[^\n]*$", "", text)
    blocks = re.findall(r"(?m)^### (.+)\n([\s\S]*?)(?=^#{1,3} |\Z)", text)
    return {heading.strip(): body for heading, body in blocks}


def labelled(body: str, label: str) -> str:
    """Return the text of one labelled paragraph of a reference section."""
    match = re.search(rf"\*\*{label}:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)", body)
    return " ".join(match[1].split()) if match else ""


def cell(text: str) -> str:
    """Make text safe for a table cell."""
    return text.replace("|", "/").strip() or "see the function section"


def split_functions(
    functions: list[CFunction], structs: dict,
) -> tuple[list[Wrapper], list[tuple[str, str]]]:
    """Split the functions into wrapped ones and ones with a reason."""
    wrappers = []
    skipped = []
    names = {f.name for f in functions}
    for function in functions:
        reason = why_not_wrapped(function.name)
        ending = re.search(r"_(ratio|i64)$", function.name)
        if ending and function.name[:ending.start()] in names:
            reason = "the forms of this language come with its own task"
        tokens = classify(function, structs) if reason is None else None
        if reason is tokens is None:
            reason = "A parameter has a shape that this package does not wrap; use the C library."
        if reason is not None or tokens is None:
            skipped.append((function.name, reason or ""))
            continue
        wrappers.append(Wrapper(function, method_name(function.name), tokens))
    return wrappers, skipped


def render_table(wrappers: list[Wrapper], skipped: list[tuple[str, str]]) -> str:
    """Write the function table: one line for each function."""
    blocks = reference_blocks()
    groups: dict[str, list[str]] = {}
    for wrapper in wrappers:
        groups.setdefault(base_name(wrapper.cfunc.name), []).append(forms_of(wrapper.cfunc.name))
    for name, _ in skipped:
        groups.setdefault(base_name(name), [])
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |", "|---|---|---|---|"]
    for base in sorted(groups):
        found = sorted(set(groups[base]), key=("double", "float", "uncertain", "propagate").index)
        forms = ", ".join(found) if found else "not in this package"
        body = blocks.get(base, "")
        inputs = cell(labelled(body, "Inputs"))
        output = cell(labelled(body, "Result"))
        method = camel(base)
        rows.append(f"| `{method}` | {forms} | {inputs} | {output} |")
    return "\n".join(rows)


def render_sections(wrappers: list[Wrapper], blocks: dict[str, str]) -> str:
    """Write one section for each function of the reference page that this package has."""
    have = {}
    for wrapper in wrappers:
        if forms_of(wrapper.cfunc.name) == "double":
            have[base_name(wrapper.cfunc.name)] = wrapper
    out = []
    for heading, body in blocks.items():
        wrapper = have.get(heading)
        if wrapper is None:
            continue
        out.append(f"### {heading}\n\n**PHP:** `Cubiceos::{signature(wrapper)}`\n")
        labels = ("In plain words", "Inputs", "Result", "It fails when", "Method")
        out.extend(f"**{label}:** {labelled(body, label)}\n" for label in labels)
    return "\n".join(out)


def omitted_line(wrappers: list[Wrapper], blocks: dict[str, str]) -> str:
    """Write the line that names the reference functions that this package has no section for."""
    have = {base_name(w.cfunc.name) for w in wrappers}
    names = [heading for heading in blocks if heading not in have]
    return "Not in this language: " + ", ".join(names) + "."


def replace_between(page: str, marks: tuple[str, str], text: str) -> str:
    """Put the text between two marker comments of the page."""
    start = page.find(marks[0])
    stop = page.find(marks[1])
    if start < 0 or stop < start:
        fail(f"php/README.md has no markers {marks[0]}")
    return page[:start + len(marks[0])] + "\n" + text + "\n" + page[stop:]


def render_tsv(skipped: list[tuple[str, str]]) -> str:
    """Write the file of functions that this package does not wrap."""
    lines = ["# function<TAB>reason. A C function without a PHP call is listed here."]
    lines.extend(f"{name}\t{reason}" for name, reason in skipped)
    return "\n".join(lines) + "\n"


def render_page(page: str, wrappers: list[Wrapper], skipped: list[tuple[str, str]]) -> str:
    """Put the generated tables into the page."""
    blocks = reference_blocks()
    page = replace_between(page, TABLE_MARKS, render_table(wrappers, skipped))
    sections = render_sections(wrappers, blocks) + "\n" + omitted_line(wrappers, blocks)
    return replace_between(page, SECTION_MARKS, sections)


def build() -> dict[Path, str]:
    """Make the text of every file that this tool owns."""
    lines = read_headers()
    functions = parse_functions(lines)
    if not functions:
        fail("no C function was found")
    structs = parse_structs(lines)
    wrappers, skipped = split_functions(functions, structs)
    files = {
        SRC / "declarations.h": render_declarations(lines, functions),
        SRC / "Cubiceos.php": render_class(wrappers, lines),
        TSV: render_tsv(skipped),
    }
    if PAGE.exists() and TABLE_MARKS[0] in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = render_page(PAGE.read_text(encoding="utf-8"), wrappers, skipped)
    return files


def run() -> None:
    """Write the generated files, or with --check compare them with the disk."""
    check = "--check" in sys.argv[1:]
    stale = []
    for path, text in build().items():
        if path.exists() and path.read_text(encoding="utf-8") == text:
            continue
        stale.append(str(path.relative_to(ROOT)))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if check and stale:
        message = "files differ from the generator output: " + ", ".join(stale)
        fail(message)


if __name__ == "__main__":
    run()
