"""Check and write the bibliography register (works, functions, methods), standard library only.

Usage: python3 -I tools/bibliography.py --check | --write [--root DIR]
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"
READ_WORDS = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read; the citation is as recalled",
}
GEN_HINT = "run python3 -I tools/bibliography.py --write"
Table = dict[str, Any]


def slug(heading: str) -> str:
    """Return the GitHub anchor of a heading text."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def public_functions(root: Path) -> dict[str, tuple[Path, int]]:
    """Return {name: (file, line)} of the public functions of src/."""
    found: dict[str, tuple[Path, int]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        types = set(re.findall(r"^pub (?:struct|enum) (\w+)", "\n".join(lines), re.MULTILINE))
        owner = None
        for number, line in enumerate(lines, 1):
            if line.startswith("impl"):
                head = re.match(r"^impl(?:<[^>]*>)?\s+(\w+)", line)
                owner = head.group(1) if head and " for " not in line else None
            elif line.startswith("}"):
                owner = None
            free = re.match(r"^pub (?:const )?fn (\w+)", line)
            method = re.match(r"^    pub (?:const )?fn (\w+)", line)
            if free:
                found[free.group(1)] = (path, number)
            elif method and owner in types:
                found[f"{owner}::{method.group(1)}"] = (path, number)
    return found


def load_toml(path: Path) -> Table:
    """Read a TOML file."""
    with path.open("rb") as handle:
        return tomllib.load(handle)


def load_lines(path: Path) -> dict[str, str]:
    """Return {name: reason} from a tab separated list."""
    result: dict[str, str] = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                result[name] = reason
    return result


def has_heading(root: Path, method: str) -> bool:
    """Tell whether 'docs/methods/x.md#anchor' points to a heading."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not file.startswith("docs/methods/") or not anchor or not path.exists():
        return False
    for line in path.read_text(encoding="utf-8").splitlines():
        found = re.match(r"^#{2,6}\s+(.*)$", line)
        if found and slug(found.group(1)) == anchor:
            return True
    return False


def covered(name: str, functions: Table) -> Table | None:
    """Return the entry of a function, or the entry of its type wildcard."""
    if name in functions:
        return functions[name]
    if "::" in name:
        return functions.get(name.split("::", maxsplit=1)[0] + "::*")
    return None


def has_read_ref(entry: Table) -> bool:
    """Tell whether an entry has a ref that was read and has a locator."""
    return any(
        ref.get("read") in ("direct", "via") and ref.get("locator", "missing") != "missing"
        for ref in entry.get("refs", [])
    )


def complete(name: str, functions: Table, root: Path, seen: tuple[str, ...] = ()) -> bool:
    """Tell whether a function is complete (see docs/bibliography/README.md)."""
    entry = covered(name, functions)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(entry.get("of", ""), functions, root, (*seen, name))
    if not has_heading(root, entry.get("method", "")):
        return False
    return kind in ("definition", "derived") or has_read_ref(entry)


def work_read(functions: Table) -> dict[str, str]:
    """Return {work: best read state} over the refs of the register."""
    best: dict[str, str] = {}
    for entry in functions.values():
        for ref in entry.get("refs", []):
            work, state = ref.get("work"), ref.get("read", "none")
            if RANK.get(state, 0) >= RANK[best.get(work, "none")]:
                best[work] = state
    return best


def spec_citations(root: Path) -> list[tuple[str, str, str, str]]:
    """Return (spec name, source text, work keys, read state) of each spec citation."""
    found = []
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"\n  - source:", text)[1:]:
            source = block.split("\n", 1)[0].strip()
            work = re.search(r"^    work:\s*(.+)$", block, re.MULTILINE)
            read = re.search(r"^    read:\s*(\S+)", block, re.MULTILINE)
            keys = work.group(1).strip().strip('"') if work else ""
            found.append((path.name, source, keys, read.group(1) if read else "none"))
    return found


def expected_works(source: str, works: Table) -> list[str]:
    """Return the keys of the registered works that a citation text names (author and year)."""
    text = source.lower()
    found = []
    for key, work in works.items():
        surname = str(work.get("authors", [""])[0]).split(",")[0].strip().lower()
        if surname and surname in text and str(work.get("year")) in text:
            found.append(key)
    return found


def check_works(works: Table) -> list[str]:
    """Check the fields of works.toml."""
    errors = []
    for key, work in works.items():
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"works.toml [{key}]: write kind as one of {sorted(WORK_KINDS)}")
        errors.extend(
            f"works.toml [{key}]: write the field {field}"
            for field in ("authors", "title", "year", "checked")
            if field not in work
        )
    return errors


def check_ref(where: str, ref: Table, works: Table) -> list[str]:
    """Check one ref of a function entry."""
    errors = []
    if ref.get("work") not in works:
        errors.append(
            f"{where}: ref names the work {ref.get('work')!r}, which is not in works.toml"
        )
    if ref.get("read") not in READS:
        errors.append(f"{where}: write read as direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{where}: write role as one of {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in works:
        errors.append(f"{where}: read is via; write via = the key of the work that was read")
    if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") == "missing":
        errors.append(f"{where}: a {ref.get('read')} ref needs a locator (page, section, equation)")
    return errors


def check_entry(name: str, entry: Table, ctx: Table) -> list[str]:
    """Check one entry of functions.toml."""
    where = f"functions.toml [{name}]"
    public, works, root = ctx["public"], ctx["works"], ctx["root"]
    wildcard = name.endswith("::*") and any(p.startswith(name[:-1]) for p in public)
    errors = []
    if name not in public and not wildcard:
        errors.append(f"{where}: no such public function in src/; remove the entry")
    kind = entry.get("kind")
    if kind not in KINDS:
        return [*errors, f"{where}: write kind as one of {sorted(KINDS)}"]
    if kind == "same-as":
        if entry.get("of") not in ctx["functions"] and entry.get("of") not in public:
            errors.append(f"{where}: write of = the plain function that exists")
        if entry.get("refs"):
            errors.append(f"{where}: a same-as entry has no refs; remove them")
        return errors
    if not has_heading(root, entry.get("method", "")):
        errors.append(
            f"{where}: write method = docs/methods/<module>.md#<heading> (heading must exist)"
        )
    for ref in entry.get("refs", []):
        errors.extend(check_ref(where, ref, works))
    return errors


def check_gaps(ctx: Table) -> list[str]:
    """Check the gap list against the register and the first list."""
    functions, gaps, first, public = ctx["functions"], ctx["gaps"], ctx["first"], ctx["public"]
    errors = []
    for name in sorted(public):
        if covered(name, functions) is None and name not in gaps:
            errors.append(
                f"{name}: no entry in docs/bibliography/functions.toml and not in "
                f"docs/missing-citations.txt; add an entry with a method section, "
                f"or the gap line '{name}<TAB>reason'"
            )
        elif name not in gaps and not complete(name, functions, ctx["root"]):
            errors.append(
                f"{name}: not complete; add '{name}<TAB>reason' to docs/missing-citations.txt"
            )
    for name in sorted(gaps):
        if complete(name, functions, ctx["root"]):
            errors.append(
                f"{name}: the function is complete; remove it from docs/missing-citations.txt"
            )
        if name not in first:
            errors.append(
                f"{name}: a gap name that is not in docs/bibliography/first-gaps.txt; "
                "the gap list only gets shorter"
            )
        if name not in public and name not in functions:
            errors.append(
                f"{name}: in docs/missing-citations.txt but no such public function in src/"
            )
    errors.extend(
        f"{name}: in first-gaps.txt but no such public function in src/"
        for name in sorted(first)
        if name not in public and name not in functions
    )
    return errors


def check_specs(ctx: Table) -> list[str]:
    """Check that spec citations name their registered works and read no more."""
    works, read = ctx["works"], work_read(ctx["functions"])
    errors = []
    for name, source, work, state in spec_citations(ctx["root"]):
        keys = [k.strip() for k in work.split(",") if k.strip()]
        errors.extend(
            f"{name}: the citation {source[:30]!r} cites the work {key}; add 'work: {key}' to it"
            for key in expected_works(source, works)
            if key not in keys
        )
        for key in keys:
            if key not in works:
                errors.append(
                    f"{name}: the citation names the work {key!r}, which is not in works.toml"
                )
            elif RANK[state] > RANK[read.get(key, "none")]:
                errors.append(
                    f"{name}: read {state} for {key} is more than the register says "
                    f"({read.get(key, 'none')})"
                )
    return errors


def check(root: Path) -> list[str]:
    """Return the list of problems of the register."""
    bib = root / "docs/bibliography"
    try:
        works = load_toml(bib / "works.toml")
        functions = load_toml(bib / "functions.toml")
    except (OSError, tomllib.TOMLDecodeError) as error:
        return [f"docs/bibliography: cannot read the register: {error}"]
    ctx: Table = {
        "root": root,
        "works": works,
        "functions": functions,
        "gaps": load_lines(root / "docs/missing-citations.txt"),
        "first": load_lines(bib / "first-gaps.txt"),
        "public": public_functions(root),
    }
    errors = check_works(works)
    for name, entry in functions.items():
        errors.extend(check_entry(name, entry, ctx))
    errors.extend(check_gaps(ctx))
    errors.extend(check_specs(ctx))
    if errors:
        return errors
    for target, text in render(ctx).items():
        path = root / target
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{target}: differs from the generated text; {GEN_HINT}")
    return errors


def bibtex(key: str, work: Table) -> str:
    """Return the BibTeX entry of a work."""
    kind = {"paper": "article", "book": "book", "report": "techreport"}.get(work["kind"], "misc")
    fields = [("author", " and ".join(work["authors"])), ("title", work["title"])]
    fields.append(("year", str(work["year"])))
    names = (
        ("container", "journal"),
        ("volume", "volume"),
        ("issue", "number"),
        ("pages", "pages"),
        ("publisher", "publisher"),
        ("edition", "edition"),
        ("doi", "doi"),
        ("url", "url"),
    )
    fields.extend((target, str(work[source])) for source, target in names if source in work)
    body = ",\n".join(f"  {name} = {{{value}}}" for name, value in fields)
    return f"@{kind}{{{key},\n{body}\n}}\n"


def users_of(functions: Table) -> dict[str, list[str]]:
    """Return {work: function names that cite it}."""
    users: dict[str, list[str]] = {}
    for name, entry in functions.items():
        for ref in entry.get("refs", []):
            users.setdefault(ref.get("work"), []).append(name)
    return users


def reference_lines(name: str, functions: Table, works: Table) -> list[str] | None:
    """Return the text lines of the References section of a function, or None."""
    entry = covered(name, functions)
    if entry is None:
        return None
    if entry.get("kind") == "same-as":
        return [f"Same method as [`{entry['of']}`]; no separate source."]
    lines = [f"Method: `{entry['method']}`."]
    for ref in entry.get("refs", []):
        work = works[ref["work"]]
        place = f"{work['authors'][0]} ({work['year']}), {work['title']}"
        lines.append(
            f"- {place}; {ref['role']}; locator: {ref['locator']}; {READ_WORDS[ref['read']]}."
        )
    if entry.get("kind") in ("derived", "definition"):
        verb = "derives" if entry["kind"] == "derived" else "defines"
        lines.append(f"- This crate {verb} the method; see the method page.")
    return lines


def work_page(works: Table, functions: Table) -> str:
    """Return the text of docs/pages/bibliography.md."""
    page = [
        "# Bibliography",
        "",
        "Made by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
    ]
    users, states = users_of(functions), work_read(functions)
    for key, work in sorted(works.items()):
        page += [
            f"## {key}",
            "",
            f"{'; '.join(work['authors'])} ({work['year']}). {work['title']}.",
        ]
        if "container" in work:
            volume = f" {work['volume']}" if "volume" in work else ""
            pages = f", {work['pages']}" if "pages" in work else ""
            page[-1] += f" {work['container']}{volume}{pages}."
        if "doi" in work:
            page.append(f"DOI: {work['doi']}")
        page += ["", f"Publication data checked: {work['checked']}.", ""]
        page += [f"Read state: {READ_WORDS[states.get(key, 'none')]}.", ""]
        names = sorted(set(users.get(key, [])))
        listing = ", ".join(f"`{n}`" for n in names) if names else "none"
        page += [f"Functions: {listing}.", ""]
    return "\n".join(page)


def readme_text(ctx: Table) -> str:
    """Return the README with the counts block."""
    public, functions = ctx["public"], ctx["functions"]
    done = sum(1 for n in public if complete(n, functions, ctx["root"]))
    line = (
        f"Sources: {len(public)} public functions; {done} have a complete source and method; "
        f"{len(public) - done} are in the gap list. "
        "See [the bibliography](https://github.com/ricemath/ricemath-cubic-eos/"
        "blob/main/docs/pages/bibliography.md) "
        "and [the register](https://github.com/ricemath/ricemath-cubic-eos/"
        "blob/main/docs/bibliography/README.md)."
    )
    block = f"{BEGIN}\n{line}\n{END}"
    readme = (ctx["root"] / "README.md").read_text(encoding="utf-8")
    if BEGIN in readme:
        return re.sub(
            re.escape(BEGIN) + r".*?" + re.escape(END), lambda _: block, readme, flags=re.DOTALL
        )
    if "\n---\n**[" in readme:
        head, tail = readme.split("\n---\n**[", 1)
        return head.rstrip("\n") + "\n\n" + block + "\n\n---\n**[" + tail
    return readme.rstrip("\n") + "\n\n" + block + "\n"


def sources_line(name: str, ctx: Table) -> str | None:
    """Return the Sources line of a function page section, or None."""
    entry = covered(name, ctx["functions"])
    if entry is None:
        return None
    if entry["kind"] == "same-as":
        return f"**Sources:** Same method as `{entry['of']}`."
    refs = "; ".join(
        f"{ctx['works'][r['work']]['authors'][0]} ({ctx['works'][r['work']]['year']}), {r['read']}"
        for r in entry.get("refs", [])
    )
    refs = refs or f"this crate, kind {entry['kind']}"
    return f"**Sources:** {refs}. Method: [{entry['method']}]({entry['method']})."


def functions_page(ctx: Table) -> str | None:
    """Return docs/pages/functions.md with one Sources line in each function section."""
    page = ctx["root"] / "docs/pages/functions.md"
    if not page.exists():
        return None
    text = re.sub(
        r"^\*\*Sources:\*\*.*\n\n?", "", page.read_text(encoding="utf-8"), flags=re.MULTILINE
    )
    cut = text.rfind("\n---\n")
    body, footer = (text[:cut + 1], text[cut + 1:]) if cut >= 0 else (text, "")
    parts = re.split(r"(?m)^(?=### )", body)
    for index, part in enumerate(parts):
        title = re.match(r"### (\S+)", part)
        line = sources_line(title.group(1), ctx) if title else None
        if line:
            parts[index] = f"{part.rstrip(chr(10))}\n\n{line}\n\n"
    return "".join(parts) + footer


def apply_rustdoc(text: str, targets: list[tuple[str, int]], ctx: Table) -> str:
    """Write the # References section at the end of the doc comment of each function."""
    lines = text.splitlines()
    for name, number in sorted(targets, key=lambda item: -item[1]):
        refs = reference_lines(name, ctx["functions"], ctx["works"])
        if refs is None:
            continue
        indent = lines[number - 1][: len(lines[number - 1]) - len(lines[number - 1].lstrip())]
        top = number - 1
        while top > 0 and lines[top - 1].lstrip().startswith(("#[", "///")):
            top -= 1
        end = top
        while end < number - 1 and lines[end].lstrip().startswith("///"):
            end += 1
        doc = lines[top:end]
        marker = next((i for i, line in enumerate(doc) if line.strip() == "/// # References"), None)
        if marker is not None:
            cut = marker - 1 if marker > 0 and doc[marker - 1].strip() == "///" else marker
            doc = doc[:cut]
        if doc:
            body = [f"{indent}/// {r}" for r in refs]
            lines[top:end] = [
                *doc,
                f"{indent}///",
                f"{indent}/// # References",
                f"{indent}///",
                *body,
            ]
    return "\n".join(lines) + "\n"


def render(ctx: Table) -> dict[str, str]:
    """Return {relative path: text} of the files that --write makes."""
    root, works, functions = ctx["root"], ctx["works"], ctx["functions"]
    out = {
        "docs/bibliography/works.bib": "".join(
            bibtex(k, w) + "\n" for k, w in sorted(works.items())
        ),
        "docs/pages/bibliography.md": work_page(works, functions),
        "README.md": readme_text(ctx),
    }
    page = functions_page(ctx)
    if page is not None:
        out["docs/pages/functions.md"] = page
    by_file: dict[str, list[tuple[str, int]]] = {}
    for name, (path, number) in ctx["public"].items():
        if covered(name, functions) is not None:
            by_file.setdefault(str(path.relative_to(root)), []).append((name, number))
    for rel, targets in by_file.items():
        out[rel] = apply_rustdoc((root / rel).read_text(encoding="utf-8"), targets, ctx)
    return out


def write(root: Path) -> None:
    """Write the generated files."""
    bib = root / "docs/bibliography"
    ctx: Table = {
        "root": root,
        "works": load_toml(bib / "works.toml"),
        "functions": load_toml(bib / "functions.toml"),
        "public": public_functions(root),
    }
    for target, text in render(ctx).items():
        (root / target).parent.mkdir(parents=True, exist_ok=True)
        (root / target).write_text(text, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    root = Path(argv[argv.index("--root") + 1]) if "--root" in argv else ROOT
    if "--write" in argv:
        write(root)
        return 0
    if "--check" in argv:
        errors = check(root)
        for error in errors:
            sys.stdout.write(error + "\n")
        sys.stdout.write(
            "BIBLIOGRAPHY OK\n"
            if not errors
            else f"BIBLIOGRAPHY FAILED: {len(errors)} problem(s)\n"
        )
        return 1 if errors else 0
    sys.stdout.write(f"{__doc__}\n")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
