"""Check shared user-page text and public function coverage, using only the standard library."""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-cubic-eos/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}]({BASE}{path})"
    for label, path in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
        ("COBOL", "cobol/README.md"),
    )
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = (
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
)
ALPHA_GROUP = {
    "alpha_derivs", "pure_a_derivs", "pressure_alpha", "z_alpha", "ln_phi_alpha",
    "mixture_pressure_alpha", "mixture_z_alpha", "mixture_ln_phi_alpha",
}
# Rust-only functions that a language package has: its page needs a section for each one.
LANGUAGE_FUNCTIONS = {
    "wasm/js/README.md": ALPHA_GROUP | {"pt_flash_stable"},
    "java/README.md": ALPHA_GROUP | {"pt_flash_stable"},
    "csharp/README.md": ALPHA_GROUP | {"pt_flash_stable"},
    "fortran/README.md": ALPHA_GROUP | {"pt_flash_stable"},
    "r/README.md": ALPHA_GROUP | {"pt_flash_stable"},
    "cobol/README.md": ALPHA_GROUP | {"pt_flash_stable"},
}
IN_PREPARATION = "<!-- package: in preparation -->"
LABELS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


def public_functions(root: Path) -> set[str]:
    """Find explicit public functions, methods, and the exported Float trait methods."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    modules = re.findall(r"^pub mod (\w+);", lib, re.MULTILINE)
    names = set(re.findall(r"^pub fn (\w+)", lib, re.MULTILINE))
    for module in modules:
        source = (root / f"src/{module}.rs").read_text(encoding="utf-8")
        names.update(re.findall(r"^\s*pub fn (\w+)", source, re.MULTILINE))
    source = (root / "src/float.rs").read_text(encoding="utf-8").split("macro_rules!")[0]
    names.update(re.findall(r"^    fn (\w+)", source, re.MULTILINE))
    return names


def normalize(name: str) -> str:
    """Ignore language spelling case and underscores."""
    return name.lower().replace("_", "")


def sections(text: str) -> list[tuple[str, str]]:
    """Read level-three sections outside fenced code examples."""
    text = re.sub(r"(?ms)^(`{3,}|~{3,})[^\n]*\n.*?^\1[^\n]*$", "", text)
    return re.findall(r"(?m)^### (.+)\n([\s\S]*?)(?=^#{1,3} |\Z)", text)


def plain_words(body: str) -> str:
    """Read one paragraph after the plain-words label; permit line wrapping."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)", body)
    return " ".join(match[1].split()) if match else ""


def page_errors(name: str, text: str, canonical: dict[str, str]) -> list[str]:
    """Return page-specific faults for a page that opts into the user-page format."""
    if "<!-- user-page -->" not in text.splitlines():
        return []
    errors = []
    if LANGUAGES not in text.splitlines():
        errors.append("missing Languages line")
    if not text.rstrip().endswith(FOOTER):
        errors.append("missing footer")
    reference_page = name in {"functions.md", "under-construction.md"}
    if not reference_page and "## Release notes" not in text.splitlines():
        errors.append("missing Release notes")
    main, separator, technical = text.partition("\n## Technical notes\n")
    if separator and re.search(r"(?m)^## ", technical):
        errors.append("Technical notes must be the last section")
    errors.extend(f"banned text: {word}" for word in BANNED if word.lower() in main.lower())
    if name in {"under-construction.md", "numbers-with-an-uncertainty.md"}:
        return errors
    if IN_PREPARATION in text.splitlines():
        return errors
    return errors + function_errors(main, canonical)


def function_errors(main: str, canonical: dict[str, str]) -> list[str]:
    """Compare documented function paragraphs and require explicit omissions."""
    errors = []
    aliases = {normalize(key): key for key in canonical}
    omitted = set()
    for line in re.findall(r"(?m)^Not in this language: (.+)$", main):
        omitted.update(normalize(word) for word in re.findall(r"\w+", line))
    omitted = {key[3:] if key.startswith("new") and key[3:] in aliases else key
               for key in omitted}
    found = set()
    for heading, body in sections(main):
        tokens = re.findall(r"[A-Za-z_]\w*", heading.split("(")[0])
        keys = [normalize(token) for token in tokens]
        keys = [key[3:] if key.startswith("new") and key[3:] in aliases else key for key in keys]
        for key in set(keys) & aliases.keys():
            function = aliases[key]
            if key in found:
                errors.append(f"duplicate function: {function}")
            found.add(key)
            if not plain_words(body) or plain_words(body) != canonical[function]:
                errors.append(f"changed or missing In plain words: {function}")
    missing = aliases.keys() - found - omitted
    errors.extend(f"missing function: {aliases[key]}" for key in sorted(missing))
    return errors


def available_functions(
    canonical: dict[str, str], rust_only: set[str], *, rust: bool,
    go_functions: set[str] | None = None,
) -> dict[str, str]:
    """Require extensions on each language page that declares their availability."""
    return canonical if rust else {key: value for key, value in canonical.items()
                                   if key not in rust_only or key in (go_functions or set())}


def with_language_functions(
    available: dict[str, str], canonical: dict[str, str], page: str,
) -> dict[str, str]:
    """Add the extension functions that the package of this page has."""
    extra = LANGUAGE_FUNCTIONS.get(page, set())
    return {**available, **{key: canonical[key] for key in extra if key in canonical}}


def check(root: Path) -> list[str]:
    """Check the canonical reference and all marked language pages."""
    reference = root / "docs/pages/functions.md"
    if not reference.is_file():
        return ["docs/pages/functions.md: missing reference page"]
    text = reference.read_text(encoding="utf-8")
    blocks = sections(text)
    canonical = {heading: plain_words(body) for heading, body in blocks}
    rust_only = {heading for heading, body in blocks
                 if "**Availability:** Rust only." in body
                 or "**Availability:** Rust and Go." in body}
    errors = [f"{reference.relative_to(root)}: missing function: {name}"
              for name in sorted(public_functions(root) - canonical.keys())]
    for heading, body in blocks:
        errors.extend(f"docs/pages/functions.md: {heading}: missing {label}"
                      for label in LABELS
                      if not re.search(rf"\*\*{label}:\*\*\s*(?!\s|\*\*)\S", body))
    paths = [root / path for path in
             ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
              "fortran/README.md", "java/README.md", "csharp/README.md",
              "r/README.md", "cobol/README.md", "kotlin/README.md", "php/README.md",
              "swift/README.md", "vb/README.md")]
    paths += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    paths += sorted((root / "docs/guide").glob("*.md"))
    rust_only = {heading for heading, body in blocks
                 if "**Availability:** Rust only." in body
                 or "**Availability:** Rust and Go." in body}
    for path in paths:
        if path.is_file():
            errors.extend(f"{path.relative_to(root)}: {fault}" for fault in
                          page_errors(path.name, path.read_text(encoding="utf-8"),
                                      with_language_functions(available_functions(
                                          canonical, rust_only,
                                          rust=path in {reference, root / "README.md"},
                                          go_functions={heading for heading, body in blocks
                                                        if "**Availability:** Rust and Go." in body}
                                          if path in {root / "go/README.md", root / "docs/go.md"}
                                          else None,
                                      ), canonical, str(path.relative_to(root)))))
    return errors


def self_test() -> None:
    """Given marked pages, when each required part changes, then reject the fault."""
    canonical = {"rafter_length": "Tells you how long to cut a rafter."}
    page = (f"# Example\n{LANGUAGES}\n\n### RafterLength\n\n**In plain words:** "
            f"{canonical['rafter_length']}\n\n## Release notes\n\n{FOOTER}")
    assert not page_errors("test.md", page, canonical)
    for before, after, fault in (
        ("### RafterLength", "### SomethingElse", "missing function"),
        ("Tells you", "Shows you", "In plain words"),
        (FOOTER, "<!-- user-page -->", "missing footer"),
        (LANGUAGES, "", "Languages"),
        ("## Release notes", "## Changes", "Release notes"),
    ):
        faults = page_errors("test.md", page.replace(before, after), canonical)
        assert any(fault in error for error in faults)
    for word in BANNED:
        faults = page_errors("test.md", word + "\n" + page, canonical)
        assert any("banned text" in error for error in faults)
        technical = page.replace(FOOTER, f"## Technical notes\n{word}\n\n{FOOTER}")
        assert not page_errors("test.md", technical, canonical)
    for alias in ("rafter_length", "rafterLength", "NewRafterLength"):
        assert not page_errors("test.md", page.replace("RafterLength", alias), canonical)
    omitted = page.replace("### RafterLength", "Not in this language: rafter_length\n\n### Other")
    assert not page_errors("test.md", omitted, canonical)
    go_omitted = omitted.replace("rafter_length", "NewRafterLength")
    assert not page_errors("test.md", go_omitted, canonical)
    assert not page_errors("old.md", "Unmarked page", canonical)
    assert not page_errors("under-construction.md", LANGUAGES + "\n" + FOOTER, canonical)
    preparing = page.replace("### RafterLength", "Text.").replace("Tells you", "x")
    assert any("missing function" in f for f in page_errors("README.md", preparing, canonical))
    marked = preparing.replace("Text.", f"{IN_PREPARATION}\nText.")
    assert not page_errors("README.md", marked, canonical)
    assert any("Release notes" in f for f in
               page_errors("README.md", marked.replace("## Release notes", ""), canonical))
    duplicate = page.replace("## Release notes", "### rafter_length\n\n## Release notes")
    assert any("duplicate" in fault for fault in page_errors("test.md", duplicate, canonical))
    early_notes = page.replace("### RafterLength", "## Technical notes\n\n### RafterLength")
    assert any("last section" in fault for fault in page_errors("test.md", early_notes, canonical))
    extension = with_language_functions({}, {"z_alpha": "x", "other": "y"}, "r/README.md")
    assert extension == {"z_alpha": "x"}
    assert not with_language_functions({}, {"z_alpha": "x"}, "docs/other.md")
    absent = {"z_alpha": "Finds Z."}
    bare = page.replace("RafterLength", "Other").replace("Tells you how long to cut a rafter.", "x")
    assert any("missing function: z_alpha" in fault for fault in page_errors("a.md", bare, absent))
    listed = bare.replace("### Other", "Not in this language: z_alpha, other\n\n### Other")
    assert not any("z_alpha" in fault for fault in page_errors("a.md", listed, absent))
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "src").mkdir()
        (root / "docs/pages").mkdir(parents=True)
        (root / "src/lib.rs").write_text("pub mod model;", encoding="utf-8")
        (root / "src/model.rs").write_text("pub fn absent() {}", encoding="utf-8")
        (root / "src/float.rs").write_text("", encoding="utf-8")
        (root / "docs/pages/functions.md").write_text(page, encoding="utf-8")
        assert public_functions(root) == {"absent"}
        assert "docs/pages/functions.md: missing function: absent" in check(root)
    print("check_pages: self-test passed")


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        self_test()
    else:
        faults = check(ROOT)
        for fault in faults:
            print(f"check_pages: {fault}", file=sys.stderr)
        if not faults:
            print("check_pages: all user pages passed")
        sys.exit(int(bool(faults)))
