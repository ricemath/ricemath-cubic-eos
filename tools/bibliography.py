"""Check and write the bibliography register (works, functions, methods). Standard library only.

Usage: python3 -I tools/bibliography.py --check | --write [--root DIR]
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"


def slug(heading):
    """Return the GitHub anchor of a heading text."""
    text = heading.strip().lower()
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def public_functions(root):
    """Return {name: (file, line)} of the public functions of src/ (free and inherent methods of public types)."""
    found = {}
    for path in sorted((root / "src").rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        public_types = set(re.findall(r"^pub (?:struct|enum) (\w+)", "\n".join(lines), re.MULTILINE))
        owner = None
        for number, line in enumerate(lines, 1):
            head = re.match(r"^impl(?:<[^>]*>)?\s+(\w+)", line)
            if line.startswith("impl"):
                owner = None if " for " in line else (head.group(1) if head else None)
            elif line.startswith("}"):
                owner = None
            match = re.match(r"^pub (?:const )?fn (\w+)", line)
            if match:
                found[match.group(1)] = (path, number)
                continue
            match = re.match(r"^    pub (?:const )?fn (\w+)", line)
            if match and owner in public_types:
                found[f"{owner}::{match.group(1)}"] = (path, number)
    return found


def load_toml(path):
    with open(path, "rb") as handle:
        return tomllib.load(handle)


def load_lines(path):
    """Return {name: reason} from a tab separated list; a line without a tab has an empty reason."""
    result = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                result[name] = reason
    return result


def headings(root, method):
    """Return True when the method link 'docs/methods/x.md#anchor' points to a heading."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not file.startswith("docs/methods/") or not anchor or not path.exists():
        return False
    for line in path.read_text(encoding="utf-8").splitlines():
        found = re.match(r"^#{2,6}\s+(.*)$", line)
        if found and slug(found.group(1)) == anchor:
            return True
    return False


def covered(name, functions):
    """Return the entry of a function, or the entry of its type wildcard."""
    if name in functions:
        return functions[name]
    if "::" in name:
        return functions.get(name.split("::")[0] + "::*")
    return None


def complete(name, functions, root, seen=()):
    """A function is complete when its entry is a definition, a derivation, a read reference or a complete same-as."""
    entry = covered(name, functions)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(entry.get("of", ""), functions, root, seen + (name,))
    if not headings(root, entry.get("method", "")):
        return False
    if kind in ("definition", "derived"):
        return True
    return any(
        ref.get("read") in ("direct", "via") and ref.get("locator", "missing") != "missing"
        for ref in entry.get("refs", [])
    )


def work_read(functions):
    """Return {work: best read state} over the refs of the register."""
    best = {}
    for entry in functions.values():
        for ref in entry.get("refs", []):
            work = ref.get("work")
            state = ref.get("read", "none")
            if RANK.get(state, 0) >= RANK[best.get(work, "none")]:
                best[work] = state
    return best


def spec_citations(root):
    """Yield (spec path, source text, work key or None, read state) for each spec citation."""
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"\n  - source:", text)[1:]:
            source = block.split("\n", 1)[0].strip()
            work = re.search(r"^    work:\s*(.+)$", block, re.MULTILINE)
            read = re.search(r"^    read:\s*(\S+)", block, re.MULTILINE)
            yield (
                path,
                source,
                work.group(1).strip().strip('"') if work else None,
                read.group(1) if read else "none",
            )


def expected_works(source, works):
    """Return the keys of the registered works that a citation text names (first author and year)."""
    text = source.lower()
    found = []
    for key, work in works.items():
        surname = str(work.get("authors", [""])[0]).split(",")[0].strip().lower()
        if surname and surname in text and str(work.get("year")) in text:
            found.append(key)
    return found


def check(root):
    """Return the list of problems of the register."""
    errors = []
    bib = root / "docs/bibliography"
    try:
        works = load_toml(bib / "works.toml")
        functions = load_toml(bib / "functions.toml")
    except (OSError, tomllib.TOMLDecodeError) as error:
        return [f"docs/bibliography: cannot read the register: {error}"]
    gaps = load_lines(root / "docs/missing-citations.txt")
    first = load_lines(bib / "first-gaps.txt")
    public = public_functions(root)
    for key, work in works.items():
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"works.toml [{key}]: write kind as one of {sorted(WORK_KINDS)}")
        for field in ("authors", "title", "year", "checked"):
            if field not in work:
                errors.append(f"works.toml [{key}]: write the field {field}")
    for name, entry in functions.items():
        if name not in public and not (
            name.endswith("::*") and any(p.startswith(name[:-1]) for p in public)
        ):
            errors.append(
                f"functions.toml [{name}]: no such public function in src/; remove the entry"
            )
        kind = entry.get("kind")
        if kind not in KINDS:
            errors.append(f"functions.toml [{name}]: write kind as one of {sorted(KINDS)}")
            continue
        if kind == "same-as":
            if entry.get("of") not in functions and entry.get("of") not in public:
                errors.append(f"functions.toml [{name}]: write of = the plain function that exists")
            if entry.get("refs"):
                errors.append(f"functions.toml [{name}]: a same-as entry has no refs; remove them")
            continue
        method = entry.get("method", "")
        if not headings(root, method):
            errors.append(
                f"functions.toml [{name}]: write method = docs/methods/<module>.md#<heading> with that heading"
            )
        for ref in entry.get("refs", []):
            where = f"functions.toml [{name}]"
            if ref.get("work") not in works:
                errors.append(
                    f"{where}: ref names the work {ref.get('work')!r}, which is not in works.toml"
                )
            if ref.get("read") not in READS:
                errors.append(f"{where}: write read as direct, via or none")
            if ref.get("role") not in ROLES:
                errors.append(f"{where}: write role as one of {sorted(ROLES)}")
            if ref.get("read") == "via" and ref.get("via") not in works:
                errors.append(
                    f"{where}: read is via; write via = the key of the work that was read"
                )
            if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") == "missing":
                errors.append(
                    f"{where}: a {ref.get('read')} ref needs a locator (page, section or equation)"
                )
    for name in sorted(public):
        if covered(name, functions) is None and name not in gaps:
            errors.append(
                f"{name}: no entry in docs/bibliography/functions.toml and not in docs/missing-citations.txt; "
                f"add an entry with a method section, or the gap line '{name}<TAB>reason'"
            )
    for name in sorted(gaps):
        if complete(name, functions, root):
            errors.append(
                f"{name}: the function is complete; remove it from docs/missing-citations.txt"
            )
        if name not in first:
            errors.append(
                f"{name}: a gap name that is not in docs/bibliography/first-gaps.txt; the gap list only gets shorter"
            )
        if name not in public and name not in functions:
            errors.append(
                f"{name}: in docs/missing-citations.txt but no such public function in src/"
            )
    for name in sorted(first):
        if name not in public and name not in functions:
            errors.append(f"{name}: in first-gaps.txt but no such public function in src/")
    for name in sorted(public):
        if (
            covered(name, functions) is not None
            and not complete(name, functions, root)
            and name not in gaps
        ):
            errors.append(
                f"{name}: not complete; add '{name}<TAB>reason' to docs/missing-citations.txt"
            )
    read = work_read(functions)
    for path, source, work, state in spec_citations(root):
        keys = [k.strip() for k in (work or "").split(",") if k.strip()]
        for key in expected_works(source, works):
            if key not in keys:
                errors.append(
                    f"{path.name}: the citation {source[:50]!r} cites the work {key}; add the line 'work: {key}' to it"
                )
        for key in keys:
            if key not in works:
                errors.append(
                    f"{path.name}: the citation names the work {key!r}, which is not in works.toml"
                )
            elif RANK[state] > RANK[read.get(key, "none")]:
                errors.append(
                    f"{path.name}: read {state} for {key} is more than the register says ({read.get(key, 'none')})"
                )
    if errors:
        return errors
    for target, text in render(root, works, functions, gaps, public).items():
        path = root / target
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            errors.append(
                f"{target}: differs from the generated text; run python3 -I tools/bibliography.py --write"
            )
    return errors


def bibtex(key, work):
    kind = {"paper": "article", "book": "book", "report": "techreport"}.get(work["kind"], "misc")
    fields = [
        ("author", " and ".join(work["authors"])),
        ("title", work["title"]),
        ("year", str(work["year"])),
    ]
    for source, target in (
        ("container", "journal"),
        ("volume", "volume"),
        ("issue", "number"),
        ("pages", "pages"),
        ("publisher", "publisher"),
        ("edition", "edition"),
        ("doi", "doi"),
        ("url", "url"),
    ):
        if source in work:
            fields.append((target, str(work[source])))
    body = ",\n".join(f"  {name} = {{{value}}}" for name, value in fields)
    return f"@{kind}{{{key},\n{body}\n}}\n"


def users_of(functions):
    users = {}
    for name, entry in functions.items():
        for ref in entry.get("refs", []):
            users.setdefault(ref.get("work"), []).append((name, ref))
    return users


READ_WORDS = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read; the citation is as recalled",
}


def reference_lines(name, functions, works):
    """Return the text lines of the References section of a function."""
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
        lines.append(
            f"- This crate {'derives' if entry['kind'] == 'derived' else 'defines'} the method; see the method page."
        )
    return lines


def render(root, works, functions, gaps, public):
    """Return {relative path: text} of the files that --write makes."""
    out = {}
    out["docs/bibliography/works.bib"] = "".join(
        bibtex(k, w) + "\n" for k, w in sorted(works.items())
    )
    users = users_of(functions)
    page = [
        "# Bibliography",
        "",
        "Generated by `tools/bibliography.py --write`. Do not edit by hand.",
        "",
    ]
    for key, work in sorted(works.items()):
        page += [
            f"## {key}",
            "",
            f"{'; '.join(work['authors'])} ({work['year']}). {work['title']}.",
        ]
        if "container" in work:
            page[-1] += (
                f" {work['container']}"
                + (f" {work['volume']}" if "volume" in work else "")
                + (f", {work['pages']}" if "pages" in work else "")
                + "."
            )
        if "doi" in work:
            page.append(f"DOI: {work['doi']}")
        page += ["", f"Publication data checked: {work['checked']}.", ""]
        states = work_read(functions).get(key, "none")
        page += [f"Read state: {READ_WORDS[states]}.", ""]
        names = sorted({n for n, _ in users.get(key, [])})
        page += [
            "Functions: " + (", ".join(f"`{n}`" for n in names) if names else "none") + ".",
            "",
        ]
    out["docs/pages/bibliography.md"] = "\n".join(page)
    complete_count = sum(1 for n in public if complete(n, functions, root))
    line = (
        f"Sources: {len(public)} public functions; {complete_count} have a complete source and method; "
        f"{len(public) - complete_count} are in the gap list. See [the bibliography](docs/pages/bibliography.md) "
        f"and [the register](docs/bibliography/README.md)."
    )
    readme = (root / "README.md").read_text(encoding="utf-8")
    block = f"{BEGIN}\n{line}\n{END}"
    if BEGIN in readme:
        readme = re.sub(
            re.escape(BEGIN) + r".*?" + re.escape(END), lambda _: block, readme, flags=re.DOTALL
        )
    elif "\n---\n**[" in readme:
        head, tail = readme.split("\n---\n**[", 1)
        readme = head.rstrip("\n") + "\n\n" + block + "\n\n---\n**[" + tail
    else:
        readme = readme.rstrip("\n") + "\n\n" + block + "\n"
    out["README.md"] = readme
    functions_page = root / "docs/pages/functions.md"
    if functions_page.exists():
        text = functions_page.read_text(encoding="utf-8")
        text = re.sub(r"^\*\*Sources:\*\*.*\n\n?", "", text, flags=re.MULTILINE)
        parts = re.split(r"(?m)^(?=### )", text)
        for index, part in enumerate(parts):
            title = re.match(r"### (\S+)", part)
            lines = reference_lines(title.group(1), functions, works) if title else None
            if lines:
                entry = covered(title.group(1), functions)
                short = (
                    lines[0]
                    if entry["kind"] == "same-as"
                    else "; ".join(
                        f"{works[r['work']]['authors'][0]} ({works[r['work']]['year']}) [{r['read']}]"
                        for r in entry.get("refs", [])
                    )
                    or f"this crate {entry['kind']}"
                )
                body = part.rstrip("\n")
                parts[index] = (
                    f"{body}\n\n**Sources:** {short}. Method: [{entry.get('method', entry.get('of', ''))}]({entry.get('method', '')}).\n\n"
                    if entry["kind"] != "same-as"
                    else f"{body}\n\n**Sources:** {short}\n\n"
                )
        out["docs/pages/functions.md"] = "".join(parts)
    for name, (path, number) in public.items():
        lines = reference_lines(name, functions, works)
        if lines is None:
            continue
        rel = str(path.relative_to(root))
        if rel not in out:
            out[rel] = path.read_text(encoding="utf-8")
    for rel in [r for r in out if r.startswith("src/")]:
        out[rel] = apply_rustdoc(out[rel], rel, functions, works, public, root)
    return out


def apply_rustdoc(text, rel, functions, works, public, root):
    """Write the # References section at the end of the doc comment of each function of one file."""
    lines = text.splitlines()
    targets = sorted(
        (
            (n, ln)
            for name, (p, ln) in public.items()
            if str(p.relative_to(root)) == rel
            for n in [name]
        ),
        key=lambda item: -item[1],
    )
    for name, number in targets:
        refs = reference_lines(name, functions, works)
        if refs is None:
            continue
        at = number - 1
        indent = re.match(r"\s*", lines[at]).group(0)
        top = at
        while top > 0 and (
            lines[top - 1].lstrip().startswith("#[") or lines[top - 1].lstrip().startswith("///")
        ):
            top -= 1
        doc_end = top
        while doc_end < at and lines[doc_end].lstrip().startswith("///"):
            doc_end += 1
        doc = lines[top:doc_end]
        start = next((i for i, l in enumerate(doc) if l.strip() == "/// # References"), None)
        if start is not None:
            doc = doc[: start - 1] if start > 0 and doc[start - 1].strip() == "///" else doc[:start]
        if not doc:
            continue
        doc = (
            doc
            + [f"{indent}///", f"{indent}/// # References", f"{indent}///"]
            + [f"{indent}/// {r}" for r in refs]
        )
        lines[top:doc_end] = doc
    return "\n".join(lines) + "\n"


def write(root):
    works = load_toml(root / "docs/bibliography/works.toml")
    functions = load_toml(root / "docs/bibliography/functions.toml")
    gaps = load_lines(root / "docs/missing-citations.txt")
    for target, text in render(root, works, functions, gaps, public_functions(root)).items():
        (root / target).parent.mkdir(parents=True, exist_ok=True)
        (root / target).write_text(text, encoding="utf-8")


def main(argv):
    root = ROOT
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        write(root)
        return 0
    if "--check" in argv:
        errors = check(root)
        for error in errors:
            print(error)
        print("BIBLIOGRAPHY OK" if not errors else f"BIBLIOGRAPHY FAILED: {len(errors)} problem(s)")
        return 1 if errors else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
