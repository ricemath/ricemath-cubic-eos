"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file; each function of the spec has rows in that file. Each `pub fn` of
a function module is in the `functions` list of exactly one spec of that module, and each
function of the fixture file is in a spec. A spec has status `implemented` exactly when all
its functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "alpha",
    "eos",
    "mixing",
    "mixing_ge",
    "roots",
    "fugacity",
    "residual",
    "volume",
    "rachford_rice",
    "wilson",
    "flash",
    "flash_energy",
    "flash_stable",
    "envelope",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}
ROUTES = ["O", "P", "X"]


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the function names of a fixture file, or None when it is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        path = ROOT / "tests" / fixture_file
    if not path.is_file():
        path = ROOT / fixture_file
    if not path.is_file():
        return None
    lines = path.read_text(encoding="utf-8").splitlines()
    return {line.split("\t", 1)[0] for line in lines if not line.startswith("#")}


def public_functions(errors: list[str]) -> dict[str, str]:
    """Return the `pub fn` names of the function modules and their module."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns


class Specs:
    """The state of the check over all specs."""

    def __init__(self) -> None:
        """Start with no errors."""
        self.errors: list[str] = []
        self.fns = public_functions(self.errors)
        self.owner: dict[str, pathlib.Path] = {}
        self.fixture_functions: set[str] = set()

    def fixture(self, where: pathlib.Path, value: str, listed: list[str]) -> None:
        """Check the fixture key of a spec."""
        parts = value.split()
        if len(parts) != len(("file", "key")):
            self.errors.append(f"{where}: fixture must be '<file> <key>'")
            return
        ks = keys_of(parts[0])
        if ks is None:
            self.errors.append(f"{where}: fixture file {parts[0]} missing")
        elif parts[1] not in ks:
            self.errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")
        else:
            self.fixture_functions.update(ks)
            self.errors += [
                f"{where}: {f} has no rows in {parts[0]}" for f in listed if f not in ks
            ]

    def status(
        self, where: pathlib.Path, top: dict[str, str], listed: list[str], tests: list[str]
    ) -> None:
        """Check the status of a spec against the source."""
        mod, status = top["module"], top["status"]
        exist = [self.fns.get(f) == mod for f in listed]
        if status not in {"planned", "implemented"}:
            self.errors.append(f"{where}: status must be planned or implemented")
        elif any(exist) and not all(exist):
            self.errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
        elif all(exist) != (status == "implemented"):
            self.errors.append(f"{where}: status {status}, but the functions exist: {all(exist)}")
        elif status == "implemented":
            self.errors += [
                f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()
            ]

    def citations_and_routes(self, where: pathlib.Path, text: str) -> list[str]:
        """Check the citations and the routes of a spec; return its test files."""
        reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
        if not reads or any(r not in READ for r in reads):
            self.errors.append(f"{where}: each citation needs read: direct, via or none")
        vias = len(re.findall(r"^\s+via:", text, re.MULTILINE))
        if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != vias:
            self.errors.append(f"{where}: each citation with read: via needs a via: line")
        routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
        tests: list[str] = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
        if sorted(routes) != ROUTES or len(tests) != len(ROUTES):
            self.errors.append(f"{where}: needs the routes O, X and P, each with a test")
        return tests

    def spec(self, spec: pathlib.Path) -> None:
        """Check one spec file."""
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            self.errors.append(f"{where}: missing keys {missing}")
            return
        if spec.stem != top["name"]:
            self.errors.append(f"{where}: file name differs from name {top['name']}")
        if top["module"] not in MODULES:
            self.errors.append(f"{where}: module {top['module']} is not a function module")
        listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
        if not listed:
            self.errors.append(f"{where}: functions list is empty")
        for f in listed:
            if f in self.owner:
                self.errors.append(f"{where}: {f} is also in {self.owner[f]}")
            self.owner[f] = where
            if f"pub fn {f}<" not in text and f"pub fn {f}(" not in text:
                self.errors.append(f"{where}: signatures do not name pub fn {f}")
        self.fixture(where, top["fixture"], listed)
        tests = self.citations_and_routes(where, text)
        self.status(where, top, listed, tests)


def plain_of(name: str) -> str | None:
    """Return the plain function name of a `_u`, `_u_f32` or `_propagate` name, else None."""
    for suffix in ("_u_f32", "_u", "_propagate"):
        if name.endswith(suffix):
            return name[: -len(suffix)]
    return None


def main() -> int:
    """Check every spec; return the exit code."""
    state = Specs()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        state.spec(spec)
    errors = state.errors
    errors += [
        f"src/{m}.rs: pub fn {n} is in no spec"
        for n, m in state.fns.items()
        if n not in state.owner and plain_of(n) not in state.owner
    ]
    errors += [
        f"tests/fixtures: function {n} is in no spec"
        for n in sorted(state.fixture_functions - {"function"})
        if n not in state.owner
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        return 1
    n_spec, n_fn, n_impl = len(specs), len(state.owner), len(state.fns)
    print(f"check_specs: {n_spec} specs, {n_fn} functions, {n_impl} implemented, all consistent")
    return 0


if __name__ == "__main__":
    sys.exit(main())
