"""Write the Kotlin wrapper files and the function table of kotlin/README.md from the Java sources.

Run `python3 -I tools/gen_kotlin.py` to write the files. Run it with `--check` to fail when a
file on disk differs from the text that this tool makes.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/cubiceos/Cubiceos.java"
JAVA_PAGE = ROOT / "java/README.md"
PAGE = ROOT / "kotlin/README.md"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/cubiceos/kotlin"
BEGIN = "<!-- kotlin-function-table:begin -->"
END = "<!-- kotlin-function-table:end -->"
HEADER = (
    "// DO NOT EDIT. This file is written by tools/gen_kotlin.py from the Java sources.\n"
    "// Change the Java package or the tool, then run the tool again.\n"
    "// It is a thin layer: no calculation and no native call of its own.\n"
)
PRIMITIVES = {"double": "Double", "float": "Float", "int": "Int", "long": "Long",
              "boolean": "Boolean", "void": "Unit", "String": "String"}
KEYWORDS = {"val", "var", "in", "is", "as", "fun", "object", "when", "typeof", "class",
            "interface", "package", "return", "super", "this", "throw", "try", "typealias"}
DEFAULTS = {"form": "0", "f1": "0.0", "f2": "0.0", "f3": "0.0"}
TOP_LEVEL = ("Family", "Phase", "FlashPhase", "Measured", "UncertainResult",
             "CubicEosException", "ErrorKind")
METHOD = re.compile(r"^    public static (\S+) (\w+)\((.*)\) \{$")
NESTED = re.compile(r"^\s*public (?:record|enum|final class|class) (\w+)")


@dataclass
class Param:
    """One parameter of a Java method."""

    jtype: str
    name: str
    nullable: bool = False


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[Param]
    doc: list[str] = field(default_factory=list)


def fail(text: str) -> None:
    """Print the text and stop with a failure code."""
    print(f"gen_kotlin: {text}", file=sys.stderr)
    sys.exit(1)


def kotlin_type(jtype: str) -> str:
    """Map a Java type name to the Kotlin type name."""
    if jtype.endswith("[][]"):
        return f"Array<{kotlin_type(jtype[:-2])}>"
    if jtype.endswith("[]"):
        base = jtype[:-2]
        if base in ("double", "float", "int", "long"):
            return PRIMITIVES[base] + "Array"
        return f"Array<{kotlin_type(base)}>"
    return PRIMITIVES.get(jtype, jtype)


def split_params(text: str) -> list[Param]:
    """Split the parameter text of a Java signature."""
    if not text.strip():
        return []
    result = []
    for part in text.split(","):
        jtype, name = part.split()
        result.append(Param(jtype, name))
    return result


def doc_before(lines: list[str], index: int) -> list[str]:
    """Return the text lines of the Javadoc comment above a method."""
    end = index - 1
    while end >= 0 and lines[end].strip().startswith("@"):
        end -= 1
    if end < 0 or not lines[end].strip().endswith("*/"):
        return []
    start = end
    while start > 0 and "/**" not in lines[start]:
        start -= 1
    block = lines[start:end + 1]
    cleaned = []
    for line in block:
        text = line.strip().removeprefix("/**").removesuffix("*/").strip().removeprefix("*")
        cleaned.append(text.strip())
    return [line for line in cleaned if line]


def parse_methods(source: str) -> list[Method]:
    """Read every public static method of the Java class."""
    lines = source.splitlines()
    methods = []
    for index, line in enumerate(lines):
        found = METHOD.match(line)
        if not found:
            continue
        method = Method(found[2], found[1], split_params(found[3]), doc_before(lines, index))
        for entry in method.doc:
            tag = re.match(r"@param (\w+) (.*)", entry)
            if tag and "null" in tag[2]:
                for param in method.params:
                    param.nullable = param.nullable or param.name == tag[1]
        methods.append(method)
    return methods


def kdoc_line(entry: str) -> str:
    """Turn one Javadoc line into a KDoc line."""
    linked = re.sub(r"\{@link ([\w.#]+)\}", r"[\1]", entry)
    return (
        re.sub(r"\{@code ([^}]*)\}", r"`\1`", linked)
        .replace("<p>", "")
        .replace("</p>", "")
        .strip()
    )


def kdoc(entries: list[str], fallback: str, indent: str = "") -> str:
    """Build a KDoc comment from Javadoc lines."""
    body = [kdoc_line(entry) for entry in entries] or [fallback]
    out = [f"{indent}/**"]
    out.extend(f"{indent} * {line}".rstrip() for line in body if line)
    out.append(f"{indent} */")
    return "\n".join(out)


def kotlin_name(name: str) -> str:
    """Escape a Kotlin keyword with back quotes."""
    return f"`{name}`" if name in KEYWORDS else name


def render_param(param: Param) -> str:
    """Write one parameter with its Kotlin type and default."""
    text = f"{kotlin_name(param.name)}: {kotlin_type(param.jtype)}"
    if param.nullable and param.jtype.endswith("[]"):
        text += "? = null"
    elif param.name in DEFAULTS and param.jtype in ("int", "double", "float"):
        suffix = "f" if param.jtype == "float" and "." in DEFAULTS[param.name] else ""
        text += f" = {DEFAULTS[param.name]}{suffix}"
    return text


def render_method(method: Method) -> str:
    """Write one wrapper function."""
    params = [render_param(p) for p in method.params]
    args = ", ".join(kotlin_name(p.name) for p in method.params)
    ret = kotlin_type(method.ret)
    head = f"public fun {method.name}({', '.join(params)}): {ret} ="
    if len(head) > 100:
        inner = ",\n".join(f"    {p}" for p in params)
        head = f"public fun {method.name}(\n{inner},\n): {ret} ="
    doc = [e for e in method.doc if not e.startswith("@")]
    tags = [e for e in method.doc if e.startswith("@")]
    fallback = f"Calls the Java method `{method.name}`."
    text = kdoc(doc + tags, fallback)
    return f"{text}\n{head}\n    JavaCubiceos.{method.name}({args})\n"


def render_functions(methods: list[Method]) -> str:
    """Write the file of wrapper functions."""
    out = [HEADER, "package com.ricemath.cubiceos.kotlin\n",
           "import com.ricemath.cubiceos.Cubiceos as JavaCubiceos\n"]
    out.extend((
        "/** The largest number of components of a mixture. */",
        "public const val MAX_COMPONENTS: Int = JavaCubiceos.MAX_COMPONENTS\n",
        "/** The gas constant in J/(mol K). */",
        "public const val GAS_CONSTANT: Double = JavaCubiceos.GAS_CONSTANT\n",
    ))
    out.extend(render_method(method) for method in methods)
    return "\n".join(out)


def render_types(nested: list[str]) -> str:
    """Write the file of type names and the small builders."""
    out = [HEADER, "package com.ricemath.cubiceos.kotlin\n",
           "import com.ricemath.cubiceos.Cubiceos as JavaCubiceos\n"]
    for name in TOP_LEVEL:
        out.extend((
            f"/** The type `{name}` of the Java package. */",
            f"public typealias {name} = com.ricemath.cubiceos.{name}\n",
        ))
    for name in nested:
        out.extend((
            f"/** The type `{name}` of the Java class `Cubiceos`. */",
            f"public typealias {name} = JavaCubiceos.{name}\n",
        ))
    out.append(BUILDERS)
    return "\n".join(out)


BUILDERS = """/**
 * Make one component.
 * @param tc critical temperature, K
 * @param pc critical pressure, Pa
 * @param omega acentric factor
 */
public fun component(tc: Double, pc: Double, omega: Double): Component =
    Component(tc, pc, omega)

/**
 * Make a mixture.
 * @param family model family
 * @param comps the components
 * @param kij interaction parameters, n by n, row by row, or null for none
 */
public fun mixture(family: Family, comps: Array<Component>, kij: DoubleArray? = null): Mixture =
    Mixture(family, comps, kij)

/**
 * Make a measured number.
 * @param value the value
 * @param stdDev the standard deviation, zero for an exact number
 */
public fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
"""


def base_name(method: Method) -> str:
    """Return the function name without the F32 and Propagate endings."""
    return method.name.removesuffix("F32").removesuffix("Propagate")


def forms(group: list[Method]) -> str:
    """List the forms that a group of methods has."""
    found = []
    for method in group:
        types = [p.jtype for p in method.params]
        if any(t == "Measured" for t in types):
            label = "uncertain"
        elif method.name.endswith("Propagate"):
            label = "propagate"
        elif method.name.endswith("F32") or any("float" in t or "F32" in t for t in types):
            label = "Float"
        else:
            label = "Double"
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
            name = call[1].removesuffix("F32")
            result.setdefault(name, (inputs[1], output[1]))
    return result


def cell(text: str) -> str:
    """Make text safe for a table cell."""
    return text.replace("|", "/").strip()


def render_table(methods: list[Method], sections: dict[str, tuple[str, str]]) -> str:
    """Write the function table: one line for each function."""
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(base_name(method), []).append(method)
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |", "|---|---|---|---|"]
    for name in sorted(groups):
        inputs, output = sections.get(name, ("see the function sections below", "see below"))
        rows.append(f"| `{name}` | {forms(groups[name])} | {cell(inputs)} | {cell(output)} |")
    return "\n".join(rows)


def replace_table(page: str, table: str) -> str:
    """Put the table between the two marker comments of the page."""
    start = page.find(BEGIN)
    stop = page.find(END)
    if start < 0 or stop < start:
        fail("kotlin/README.md has no table marker comments")
    return page[:start + len(BEGIN)] + "\n" + table + "\n" + page[stop:]


def build() -> dict[Path, str]:
    """Make the text of every file that this tool owns."""
    source = JAVA.read_text(encoding="utf-8")
    methods = parse_methods(source)
    nested = [m[1] for m in map(NESTED.match, source.splitlines()) if m and m[1] != "Cubiceos"]
    if not methods:
        fail("no Java method was found")
    files = {
        OUT / "Cubiceos.kt": render_functions(methods),
        OUT / "Types.kt": render_types(nested),
    }
    sections = page_sections(JAVA_PAGE.read_text(encoding="utf-8"))
    files[PAGE] = replace_table(PAGE.read_text(encoding="utf-8"), render_table(methods, sections))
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
