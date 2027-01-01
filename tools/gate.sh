#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin:$HOME/.local/opt/gnatcheck/gate-bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# Check all prerequisites before a review gate or any build can run.
require_tools() {
  local tool target installed module missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
        case $'\n'"$installed"$'\n' in
          *$'\n'"$target"$'\n'*) ;;
          *) printf 'MISSING TOOL: Rust target %s\n' "$target" >&2; missing=1 ;;
        esac
      done
    else
      printf 'MISSING TOOL: Rust targets (listing failed)\n' >&2
      missing=1
    fi
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "quit(status = !requireNamespace(\"$module\", quietly = TRUE))" 2>/dev/null; then
        printf 'MISSING TOOL: %s (R package)\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl -M"$module" -e1 2>/dev/null; then
        printf 'MISSING TOOL: %s (Perl module)\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest setuptools wheel pip venv mpmath; do
      if ! python3 -c "import $module" 2>/dev/null; then
        printf 'MISSING TOOL: %s (Python module)\n' "$module" >&2; missing=1
      fi
    done
  fi
  for module in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$module" ]; then
      printf 'MISSING TOOL: %s (JavaScript module)\n' "$module" >&2; missing=1
    fi
  done
  if command -v cargo >/dev/null 2>&1; then
    for tool in fmt clippy; do
      if ! cargo "$tool" --version >/dev/null 2>&1; then
        if [ "$tool" = fmt ]; then tool=rustfmt; fi
        printf 'MISSING TOOL: %s (Rust component)\n' "$tool" >&2; missing=1
      fi
    done
  fi
  if command -v gprls >/dev/null 2>&1 && ! gprls -P aunit >/dev/null 2>&1; then
    printf 'MISSING TOOL: aunit (Ada project)\n' >&2; missing=1
  fi
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
    printf 'MISSING TOOL: ffi (PHP extension)\n' >&2; missing=1
  fi
  [ "$missing" -eq 0 ] || exit 1
}
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "MISSING TOOL: $1"
}
# AUnit project lookup is part of the preflight as well as the Ada step.
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
require_tools c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports \
  golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl \
  perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc \
  wine x86_64-w64-mingw32-gcc eslint prettier qemu-aarch64 aarch64-linux-gnu-gcc \
  R Rscript gprbuild gprls gnatformat gnatprove gnatcheck gfortran fpm \
  javac java javadoc jar dotnet kotlinc php swift pyright maturin pkg-config gofmt \
  bash sh git nice find sort grep sed awk cat cp rm mkdir mktemp tar timeout tee \
  touch cut head tail wc diff dirname readlink chmod env

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "third-party licence texts are current"
python3 -I tools/third_party_notices.py --check

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JSWORKFLOW'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/;
if (existsSync(folder)) {
  for (const file of readdirSync(folder).filter((name) => /\.ya?ml$/.test(name))) {
    for (const [index, line] of readFileSync(`${folder}/${file}`, 'utf8').split('\n').entries()) {
      if (/^\s*(?:-\s*)?uses\s*:/.test(line) && !pinned.test(line)) {
        console.error(`gate: ERROR: workflow action must be pinned by full commit hash (${file}:${index + 1})`);
        process.exitCode = 1;
      }
    }
  }
}
JSWORKFLOW

step "wheels workflow: py-v* publish job, pins, id-token only in publish (standard-library check)"
python3 -I tools/check_wheels_workflow.py

step "npm workflow: publish only on tag npm-v*, environment npm, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PYRELEASE'
import json
import re
import sys
from pathlib import Path

try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))

    def required(field):
        values = re.findall(rf"^{field}:\s*([^\n]+)$", citation, re.MULTILINE)
        if len(values) != 1:
            raise ValueError(f"CITATION.cff needs one {field}")
        value = values[0].strip()
        return json.loads(value) if value.startswith('"') else value

    if required("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff cff-version must be 1.2.0")
    title = required("title")
    if not title or zenodo["title"] != title:
        raise ValueError("release titles must be present and equal")
    if required("license") != "MIT OR Apache-2.0" or zenodo["license"] != "MIT OR Apache-2.0":
        raise ValueError("release license must be MIT OR Apache-2.0")
    for field in ("orcid", "doi", "date-released"):
        values = re.findall(rf"^\s*(?:-\s*)?{field}:[ \t]*([^\n]*)$", citation, re.MULTILINE)
        if any(value.strip() != '""' for value in values):
            raise ValueError(f"CITATION.cff {field} must be absent or empty")
    for field in ("doi", "publication_date"):
        if zenodo[field] != "":
            raise ValueError(f".zenodo.json {field} must be empty")
    if not zenodo["creators"] or any(creator["orcid"] != "" for creator in zenodo["creators"]):
        raise ValueError(".zenodo.json creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    print(f"gate: ERROR: release files: {error}", file=sys.stderr)
    sys.exit(1)
PYRELEASE

step "crates.io package: file list and size"
python3 -I <<'PYPACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
ALLOWED_DIRS = ("src/", "tests/", "examples/", "benches/")
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def stop(message):
    print(f"gate: ERROR: crates.io package: {message}", file=sys.stderr)
    sys.exit(1)


try:
    run = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    stop(f"cargo package --list cannot run: {error}")
if run.returncode != 0:
    stop(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if path not in ALLOWED and path not in EXTRA and not path.startswith(ALLOWED_DIRS):
        stop(f"path {path} is not allowed in the package")
for path in REQUIRED:
    if path not in paths:
        stop(f"required path {path} is not in the package")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    stop(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYPACKAGE

step "crates.io package: tests run in the unpacked package (no python3, node or git)"
python3 -I <<'PYUNPACK'
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

CRATE = "ricemath-cubic-eos"
repo = Path.cwd()


def stop(message):
    print(f"gate: ERROR: unpacked package: {message}", file=sys.stderr)
    sys.exit(1)


run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
crates = sorted((repo / "target/package").glob(f"{CRATE}-*.crate"))
if run.returncode != 0:
    # The shared core crate is not on the offline registry yet: `cargo package` cannot resolve it.
    # Build the same archive from the file list of `cargo package --list`, with the patch added below.
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    if listing.returncode != 0:
        stop(f"cargo package failed (exit {run.returncode}): {run.stderr.strip()}")
    version = re.search(r'^version = "([^"]+)"', (repo / "Cargo.toml").read_text(), re.M).group(1)
    fallback = repo / "target/package" / f"{CRATE}-{version}.crate"
    fallback.parent.mkdir(parents=True, exist_ok=True)
    with tarfile.open(fallback, "w:gz") as tar:
        for line in listing.stdout.split():
            if (repo / line).is_file() and line != "Cargo.lock":
                tar.add(repo / line, arcname=f"{CRATE}-{version}/{line}")
    crates = [fallback]
if len(crates) != 1:
    stop(f"expected exactly one .crate file, found {len(crates)}")
work = Path(tempfile.mkdtemp(prefix="package-test-"))
try:
    with tarfile.open(crates[0]) as tar:
        tar.extractall(work / "unpacked", filter="data")
    folders = list((work / "unpacked").glob(f"{CRATE}-*"))
    if len(folders) != 1:
        stop("the package has no single top folder")
    manifest = folders[0] / "Cargo.toml"
    text = manifest.read_text()
    core = repo / "vendor/generated/num-core"
    text = text.replace('path = "vendor/generated/num-core"', f'path = "{core}"')
    text = re.sub(r"^members = \[.*\]$", "members = []", text, flags=re.M)
    if "[patch.crates-io]" not in text:
        text += f'\n[patch.crates-io]\nricemath-core = {{ path = "{core}" }}\n'
    manifest.write_text(text)
    bin_dir = work / "bin"
    bin_dir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            (bin_dir / tool).symlink_to(found)
    for tool in ("python3", "node", "git"):
        script = bin_dir / tool
        script.write_text(f'#!/bin/sh\necho "{tool} is not available in the package test" >&2\nexit 127\n')
        script.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(bin_dir)
    env["CARGO_TARGET_DIR"] = str(repo / "target/package-test")
    env.pop("RICEMATH_REPO_TESTS", None)
    # The test binaries keep the path of the unpacked folder (CARGO_MANIFEST_DIR) and the files keep their
    # old times: drop the artifacts of this crate so that each run builds for its own folder.
    subprocess.run(
        [str(bin_dir / "cargo"), "clean", "-p", CRATE, "--offline"],
        cwd=folders[0], env=env, capture_output=True, text=True, check=False,
    )
    test = subprocess.run(
        [str(bin_dir / "cargo"), "test", "--offline"],
        cwd=folders[0], env=env, capture_output=True, text=True, check=False,
    )
finally:
    shutil.rmtree(work, ignore_errors=True)
if test.returncode != 0:
    print(test.stdout)
    print(test.stderr, file=sys.stderr)
    stop(f"cargo test failed in the unpacked package (exit {test.returncode})")
total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
if total == 0:
    stop("no test ran in the unpacked package")
print(f"unpacked package: {total} tests passed")
PYUNPACK

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_fixtures.py

step "user pages: shared text, public functions and plain words"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also and required Errors rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "every public function shows its sources and its method (bibliography register check)"
python3 -I tools/bibliography.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files to check"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files to check"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "cargo test --features simd (AVX2 kernels, bits equal to the scalar kernels)"
cargo test --offline --locked $J --features simd
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings

step "aarch64 with the feature simd: clippy, and the batch tests of the NEON kernels under qemu-aarch64"
cargo clippy --offline --locked $J --all-targets --features simd --target aarch64-unknown-linux-gnu -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --lib --test batch

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_fortran_uncertain.py --check
python3 -I tools/gen_cobol_uncertain.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-cubic-eos-capi
mkdir -p target/capi

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_cubiceos.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_cubiceos.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -
printf '#include "ricemath_cubic_eos_uncertain.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_cubic_eos_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-cubic-eos-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_cubic_eos_capi.a

step "C library: header names equal the exported symbols"
sed -nE 's/^(int32_t |size_t |const char \*)(rm_cubiceos_[a-z0-9_]+)\(.*/\2/p' capi/include/ricemath_cubiceos.h capi/include/ricemath_cubic_eos_uncertain.h | LC_ALL=C sort > target/capi/header-names.txt
test "$(wc -l < target/capi/header-names.txt)" -eq 207
nm -g --defined-only target/release/libricemath_cubic_eos_capi.a | sed -nE 's/^[0-9a-f]+ T (rm_cubiceos_[a-z0-9_]+)$/\1/p' | LC_ALL=C sort > target/capi/symbols.txt
diff -u target/capi/header-names.txt target/capi/symbols.txt

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: C99 measured test, and the uncertainty header twice in C++11"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/measured.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured
printf '#include "ricemath_cubic_eos_uncertain.h"\n#include "ricemath_cubic_eos_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_cubic_eos_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example_uncertain.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm -o target/capi/example_uncertain
awk '/^<!-- expected output of capi\/examples\/example_uncertain.c -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' docs/c-api.md > target/capi/example_uncertain.expected
test -s target/capi/example_uncertain.expected
target/capi/example_uncertain > target/capi/example_uncertain.actual
diff -u target/capi/example_uncertain.expected target/capi/example_uncertain.actual

step "COBOL: GnuCOBOL 3 or later builds and runs all tests of cobol/ against the C library"
cobc_major=$(cobc --version | sed -nE '1s/^[^0-9]*([0-9]+)\..*/\1/p')
test -n "$cobc_major" && test "$cobc_major" -ge 3 || fail "required GnuCOBOL 3 or later (cobc)"
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/cobol/fixture_results.tsv
RICEMATH_CUBIC_EOS_DATA="$PWD/tests/data" COBOL_BUILD_DIR="$PWD/target/cobol" \
  bash cobol/tests/run.sh target/cobol/fixture_results.tsv target/release/libricemath_cubic_eos_capi.a

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners -j 2 ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/cubic-eos
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

# Ada build, lint, proof, and AUnit checks.
step "Ada: every C uncertainty form has an Ada form (coverage test)"
cargo test --offline --locked $J --test ada_uncertain_gate
cargo test --offline --locked $J --test ada_uncertain_coverage
cargo test --offline --locked $J --test ada_uncertain_alpha

# ADA GATE BEGIN
ada_missing() { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }
# AUnit installs aunit.gpr in these folders; gprls does not search them by default.
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"

step "Ada: no Epsilon attribute (use Model_Epsilon, the machine epsilon)"
ada_eps_hits=$(grep -rnE "'Epsilon([^A-Za-z0-9_]|$)" ada/ || true)
if [ -n "$ada_eps_hits" ]; then
  printf '%s\n' "$ada_eps_hits" | sed 's/^/gate: ERROR: Real'"'"'Epsilon is not the machine epsilon, use Real'"'"'Model_Epsilon (/; s/$/)/' >&2
  exit 1
fi
step "Ada: build with warnings as errors"
export ADA_BUILD_ROOT="$PWD/target/ada"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_cubic_eos.gpr
else
  ada_missing gprbuild
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --no-project --check ada/src/*.ads ada/src/*.adb ada/tests/*.adb
else
  ada_missing gnatformat
fi

# Ada gnatcheck runs in tools/lint.sh (the step "Lint of the other languages").

step "Ada: SPARK silver proof, level 2"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_cubic_eos.gpr -j2 --level=2 --mode=silver \
    --warnings=error --checks-as-errors=on --no-subprojects -U
else
  ada_missing gnatprove
fi

step "Ada: AUnit tests for Float and Long_Float"
if ! command -v gprbuild >/dev/null 2>&1; then
  ada_missing gprbuild
fi
if ! command -v gprls >/dev/null 2>&1 || ! gprls -P aunit >/dev/null 2>&1; then
  ada_missing aunit
fi
rm -rf "$ADA_BUILD_ROOT/tests"
mkdir -p "$ADA_BUILD_ROOT"
nice -n 10 gprbuild -p -j2 -P ada/tests/ada_tests.gpr run_tests.adb
ada_test_log="$ADA_BUILD_ROOT/run_tests.out"
ada_test_status=0
timeout 60 "$ADA_BUILD_ROOT/bin/run_tests" >"$ada_test_log" 2>&1 || ada_test_status=$?
cat "$ada_test_log"
if [ "$ada_test_status" -ne 0 ]; then
  echo "gate: ERROR: Ada AUnit tests failed (status $ada_test_status)" >&2
  exit "$ada_test_status"
fi
# ADA GATE END

step "Ada: gate regression tests"
node --input-type=module <<'ADA_GATE_TESTS'
import assert from 'node:assert/strict';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync,
  rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync('tools/gate.sh', 'utf8');
const block = gate.split('# ADA GATE BEGIN\n')[1].split('\n# ADA GATE END')[0];
const harness = `
set -euo pipefail
step() { :; }
command() {
  if [ "$1" = -v ]; then
    case ",$AVAILABLE," in *",$2,"*) return 0;; *) return 1;; esac
  fi
  builtin command "$@"
}
nice() { shift 2; "$@"; }
gprbuild() { echo "BUILD $*"; return "$BUILD_STATUS"; }
gnatformat() { echo "FORMAT $*"; }
gnatprove() { echo "PROVE $*"; }
gprls() { return "$AUNIT_STATUS"; }
timeout() { echo "TEST $*"; }
`;
function run(available, extra = {}) {
  return spawnSync('/bin/bash', ['-c', harness + block + '\necho "GATE GREEN"'], {
    encoding: 'utf8', timeout: 5000,
    env: { ...process.env, AVAILABLE: available.join(','),
      BUILD_STATUS: '0', AUNIT_STATUS: '0', ...extra },
  });
}
const tools = ['gprbuild', 'gnatformat', 'gnatprove', 'gprls'];
for (const tool of tools) {
  test(`Given no ${tool}, when Ada gate runs, then it fails and names the tool`, () => {
    const result = run(tools.filter((name) => name !== tool));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool === 'gprls' ? 'aunit' : tool}`));
    assert.doesNotMatch(result.stdout, /GATE GREEN|SKIPPED/);
  });
}
test('Given no AUnit project, when Ada gate runs, then the step fails and names AUnit', () => {
  const result = run(tools, { AUNIT_STATUS: '1' });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /MISSING TOOL: aunit/);
  assert.doesNotMatch(result.stdout, /SKIPPED.*AUnit|GATE GREEN/);
  assert.doesNotMatch(result.stdout, /^TEST /m);
});
test('Given a build failure, when Ada gate runs, then it stops', () => {
  const result = run(tools, { BUILD_STATUS: '7' });
  assert.equal(result.status, 7);
  assert.doesNotMatch(result.stdout, /GATE GREEN|SKIPPED/);
});
test('Given installed Ada tools, when the gate runs, then all required checks run', () => {
  const result = run(tools);
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /FORMAT --no-project --check/);
  assert.match(result.stdout, /PROVE .*--level=2 --mode=silver/);
  assert.match(result.stdout, /TEST 60 .*target\/ada\/bin\/run_tests/);
});
function runAdaLint(checkStatus) {
  const root = mkdtempSync(join(tmpdir(), 'ada-lint-'));
  try {
    for (const folder of ['tools', 'ada', 'bin']) mkdirSync(join(root, folder));
    copyFileSync('tools/lint.sh', join(root, 'tools/lint.sh'));
    copyFileSync('ada/gnatcheck.rules', join(root, 'ada/gnatcheck.rules'));
    // Isolate PATH so an installed gnatcheck cannot hide a missing-tool failure.
    for (const tool of ['dirname', 'mktemp', 'grep', 'cat', 'touch', 'rm']) {
      const found = spawnSync('/bin/sh', ['-c', `command -v ${tool}`], {
        encoding: 'utf8', env: { PATH: '/usr/bin:/bin' },
      });
      assert.equal(found.status, 0, found.stderr);
      symlinkSync(found.stdout.trim(), join(root, 'bin', tool));
    }
    if (checkStatus !== null) {
      const checker = join(root, 'bin/gnatcheck');
      writeFileSync(checker, `#!/bin/sh\necho "CHECK $*" > "$HOME/check-args"\nexit ${checkStatus}\n`);
      chmodSync(checker, 0o755);
    }
    const result = spawnSync('/bin/sh', ['tools/lint.sh', 'ada'], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { ...process.env, HOME: root, PATH: join(root, 'bin') },
    });
    result.checkArgs = checkStatus === null ? '' : readFileSync(join(root, 'check-args'), 'utf8');
    return result;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
for (const status of [null, 1, 0]) {
  test(`Given gnatcheck status ${status}, when Ada lint runs, then it reports the result`, () => {
    const result = runAdaLint(status);
    assert.equal(result.status, status === 0 ? 0 : 1, result.stderr);
    assert.match(result.stdout, /lint: ada is done/);
    if (status === null) assert.match(result.stdout, /MISSING TOOL: gnatcheck/);
    else assert.match(result.checkArgs, /CHECK -P ada\/ricemath_cubic_eos\.gpr -U .*gnatcheck.rules/);
    if (status !== 0) assert.match(result.stdout, /lint: ada has findings/);
  });
}
test('Given public Rust constants, when Ada declarations are read, then values match', () => {
  const root = readFileSync('ada/src/ricemath_cubic_eos.ads', 'utf8');
  for (const [rustPath, rustName, adaName] of [
    ['src/mixing.rs', 'MIX_WORK', 'Mix_Work'],
    ['src/flash.rs', 'FLASH_WORK', 'Flash_Work'],
    ['src/batch.rs', 'CHUNK', 'Chunk'],
  ]) {
    const rust = readFileSync(rustPath, 'utf8');
    const value = rust.match(new RegExp(`pub const ${rustName}: usize = (\\d+);`))[1];
    assert.match(root, new RegExp(`${adaName}\\s*: constant Positive := ${value};`));
  }
  const rustGas = readFileSync('src/eos.rs', 'utf8')
    .match(/pub const GAS_CONSTANT: f64 = ([\d_.]+);/)[1];
  const adaGas = readFileSync('ada/src/ricemath_cubic_eos.ads', 'utf8')
    .match(/Gas_Constant_64\s*: constant Long_Float := ([\d_.]+);/)[1];
  assert.equal(adaGas.replaceAll('_', ''), rustGas.replaceAll('_', ''));
});
test('Given the gate after a run, when Ada files are read, then no build output is present', () => {
  const files = readdirSync('ada', { recursive: true, withFileTypes: true });
  for (const file of files.filter((entry) => entry.isFile())) {
    assert.match(file.name, /\.(?:ads|adb|gpr|toml|rules|mjs|sh)$/,
      `unexpected Ada build output: ${file.name}`);
  }
});

ADA_GATE_TESTS

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-cubic-eos-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node wasm/tests/methods.mjs target/wasm/fixture_results.tsv target/wasm/ricemath_cubic_eos_wasm.wasm
node wasm/tests/raw.mjs target/wasm/fixture_results.tsv target/wasm/ricemath_cubic_eos_wasm.wasm
node wasm/tests/uncertain.mjs tests/data/uncertain_reference.tsv target/wasm/ricemath_cubic_eos_wasm.wasm
node wasm/tests/alpha_functions.mjs tests/data/alpha.tsv target/wasm/ricemath_cubic_eos_wasm.wasm
node wasm/tests/energy_envelope.mjs target/wasm/ricemath_cubic_eos_wasm.wasm
node --test wasm/tests/readme.mjs target/wasm/ricemath_cubic_eos_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so" RICEMATH_CUBIC_EOS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: worked examples match their printed results"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so" python3 -I tools/document_examples.py

step "Python: public types are complete (pyright --verifytypes, 100 percent)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathcubiceos --ignoreexternal > target/python/verifytypes.txt 2>&1 || { cat target/python/verifytypes.txt; fail "pyright --verifytypes failed"; }
grep -q 'Type completeness score: 100%' target/python/verifytypes.txt || { cat target/python/verifytypes.txt; fail "pyrmathcubiceos public types are not 100 percent complete"; }
step "Python: wheel build, install and replay"
if python3 -c 'import setuptools, wheel' 2>/dev/null; then
  rm -rf target/wheels target/wheel-venv target/wheel-run target/python-build
  bash tools/python/stage_licences.sh
  python3 -m pip wheel --quiet --no-deps --no-build-isolation --no-index -w target/wheels ./python
  python3 -I tools/python/check_wheel_licences.py target/wheels
  WHEELS=(target/wheels/pyrmathcubiceos-0.1.2-py3-none-*.whl)
  [ "${#WHEELS[@]}" -eq 1 ] && [ -f "${WHEELS[0]}" ] || fail "expected exactly one pyrmathcubiceos-0.1.2-py3-none-*.whl in target/wheels"
  [ "$(find target/wheels -name '*.whl' | wc -l)" -eq 1 ] || fail "target/wheels holds more than one wheel"
  case "${WHEELS[0]}" in *-any.whl) fail "the wheel ${WHEELS[0]} is not a platform wheel" ;; esac
  wheel_list=$(python3 -I -m zipfile -l "${WHEELS[0]}")
  grep -q ' *pyrmathcubiceos/_lib/libricemath_cubic_eos_capi\.so ' <<<"$wheel_list" \
    || fail "the wheel ${WHEELS[0]} has no pyrmathcubiceos/_lib/ C library"
  python3 -I - "${WHEELS[0]}" <<'PYWHEELNOTICE'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = set(wheel.namelist())
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [item for item in names if item == f"pyrmathcubiceos-{name}" or item.endswith(f".dist-info/licenses/{name}")]
        if not matches or any(wheel.read(item) != Path(name).read_bytes() for item in matches):
            raise SystemExit(f"wheel has missing or stale {name}")
PYWHEELNOTICE
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${WHEELS[0]}"
  mkdir -p target/wheel-run
  (
    REPO="$PWD"
    WHEEL_PY="$REPO/target/wheel-venv/bin/python"
    cd target/wheel-run
    unset RICEMATH_CUBIC_EOS_LIB PYTHONPATH
    VENV_SITE=$("$WHEEL_PY" -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
    WHERE=$("$WHEEL_PY" -c 'import pyrmathcubiceos; print(pyrmathcubiceos.__file__)')
    case "$WHERE" in "$VENV_SITE"/pyrmathcubiceos/*) ;; *) fail "pyrmathcubiceos imported from $WHERE, not the wheel" ;; esac
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_CUBIC_EOS_RESULTS="$REPO/target/python/fixture_results.tsv" \
      "$WHEEL_PY" -m pytest -q -p no:cacheprovider "$REPO/python/tests/test_replay.py"
  )
else
  fail 'MISSING TOOL: setuptools or wheel'
fi
step "Python: pyo3 package python/pyo3 (fmt, build and clippy with the root lints, tests)"
PYO3_MANIFEST=python/pyo3/Cargo.toml
cargo fmt --manifest-path "$PYO3_MANIFEST" --check
cargo build --offline --locked $J --manifest-path "$PYO3_MANIFEST"
cargo clippy --offline --locked $J --manifest-path "$PYO3_MANIFEST" --all-targets -- -D warnings
RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so" PYTHONDONTWRITEBYTECODE=1 \
  cargo test --offline --locked $J --manifest-path "$PYO3_MANIFEST"
python3 -I tools/gen_keep.py --check
cargo check --offline --locked $J --no-default-features --features free-threaded --manifest-path "$PYO3_MANIFEST"

step "Python: source package holds the Rust sources and no built library; install and replay"
require_tool maturin
{
  rm -rf target/sdist-out
  (cd python && maturin sdist -m pyo3/Cargo.toml --out ../target/sdist-out)
  python3 -I - target/sdist-out <<'PYSDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: expected one source package in {sys.argv[1]}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
bad = [name for name in names if name.endswith(banned)]
if bad:
    sys.exit(f"gate: ERROR: the source package holds built files: {bad}")
required = ("Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "python/pyo3/Cargo.lock")
for need in required:
    if need not in names:
        sys.exit(f"gate: ERROR: the source package lacks {need}")
for folder in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(name.startswith(folder) and name.endswith(".rs") for name in names):
        sys.exit(f"gate: ERROR: the source package has no Rust source in {folder}")
PYSDIST
  bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
}

PERL_FILES=()
while IFS= read -r -d '' f; do PERL_FILES+=("$f"); done < <(
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0
)
step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if out=$(podchecker -warnings -warnings "$f" 2>&1); then
      if printf '%s\n' "$out" | grep -Eq '\*\*\* (ERROR|WARNING)'; then
        printf '%s\n' "$out"; exit 1
      fi
    else
      printf '%s\n' "$out"; exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/\#\#\s*no\s+critic\b/xms &&
      !/\#\#[ ]no[ ]critic[ ]\(\w+(?:::\w+)+(?:[ ,]+\w+(?:::\w+)+)*\)[ ]--[ ]\S/xms) {
    print "$ARGV:$.: lint exception needs a named policy and a reason\n";
    $bad = 1;
  }
  close ARGV if eof;
  END { exit($bad ? 1 : 0) }
' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-cubic-eos-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so" RICEMATH_CUBIC_EOS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball test outside the repository"
PERL_SRC="$(mktemp -d)"
PERL_OUT="$(mktemp -d)"
PERL_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so"
cp -R perl "$PERL_SRC/perl"
(cd "$PERL_SRC/perl" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_SRC/perl/Math-RiceMath-CubicEos-v0.1.2.tar.gz" -C "$PERL_OUT"
(cd "$PERL_OUT/Math-RiceMath-CubicEos-v0.1.2" \
  && RICEMATH_CUBICEOS_LIB="$PERL_LIB" perl Makefile.PL \
  && RICEMATH_CUBICEOS_LIB="$PERL_LIB" make test)
PERL_META_OK="$(cd "$PERL_OUT/Math-RiceMath-CubicEos-v0.1.2" && grep -c '"repository"' META.json)"
[[ "$PERL_META_OK" -ge 1 ]] || fail "META.json lacks repository"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYMATLAB'
import pathlib
import re
import sys
patterns = [r"mh:ignore_style(?! -- \S)", r'pragma Justify(?!\([^,\n]+,[^,\n]+,\s*"[^"\s][^"\n]*"\);)']
bad = [str(p) for p in pathlib.Path("matlab").rglob("*.m")
       if any(re.search(pattern, p.read_text()) for pattern in patterns)]
if bad:
    sys.exit("Lint exception needs a reason: " + ", ".join(bad))
PYMATLAB
for tool in mh_style mh_lint mh_metric; do
    tool_help=$("$tool" --help 2>&1 || true)
    if grep -q -- --ci <<<"$tool_help"; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done
step "MATLAB: MEX gateway C lint"
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-cubic-eos-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cubic_eos_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cubiceos_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CUBIC_EOS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "No step: excel/tools/addin.mjs is not present; functions.json"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
    --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
    --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYEXCEL'
import pathlib
import re
import sys
bad = []
for path in pathlib.Path("excel").rglob("*"):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for line, text in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in text and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", text
        ):
            bad.append(f"{path}:{line}: lint exception needs named rules and -- reason")
if bad:
    sys.exit("\n".join(bad))
PYEXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "No step: excel/manifest.xml is not present; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_CUBIC_EOS_WASM="$PWD/target/wasm/ricemath_cubic_eos_wasm.wasm" \
  RICEMATH_CUBIC_EOS_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "No step: excel/tools/addin.mjs is not present; add-in build"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cubic-eos-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cubic-eos-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^note: native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_cubic_eos_capi.a"
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_cubiceos.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$($XLL_CC -print-sysroot)/usr/x86_64-w64-mingw32/include
if [ ! -d "$XLL_INCLUDE" ]; then XLL_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- \
    --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr \
    --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_cubiceos.xll target/xll/fixture_results.tsv tests/fixtures

step "Fortran: fpm tests (fixture replay, rejected input) and the example of fortran/README.md"
require_tool gfortran
require_tool fpm
cargo build --offline --locked $J --release -p ricemath-cubic-eos-capi
mkdir -p target/fortran/lib
cp target/release/libricemath_cubic_eos_capi.a target/fortran/lib/
cargo run --offline --locked $J --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/fortran/fixture_results.tsv
FORTRAN_FLAGS="-std=f2018 -Wall -Werror -ffree-line-length-132"
FORTRAN_LINK="-L$PWD/target/fortran/lib"
# fpm does not relink when only the C library changes, so start from an empty build folder.
rm -rf fortran/build
(cd fortran && RICEMATH_CUBIC_EOS_RESULTS="$PWD/../target/fortran/fixture_results.tsv" fpm test --flag "$FORTRAN_FLAGS" --link-flag "$FORTRAN_LINK")
awk '/^<!-- expected output of fortran\/example\/example.f90 -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' fortran/README.md > target/fortran/example.expected
test -s target/fortran/example.expected
(cd fortran && fpm run --example example --flag "$FORTRAN_FLAGS" --link-flag "$FORTRAN_LINK") > target/fortran/example.log
tail -n "$(wc -l < target/fortran/example.expected)" target/fortran/example.log | diff -u target/fortran/example.expected -
awk '/^```fortran$/ { block=1; next } block && /^```$/ { exit } block { print }' fortran/README.md | diff -u fortran/example/example.f90 -

step "Java: javac -Xlint:all -Werror, replay tests, javadoc -Xdoclint:all, the example of java/README.md"
require_tool javac
require_tool java
require_tool javadoc
require_tool jar
cargo build --offline --locked $J --release -p ricemath-cubic-eos-capi
rm -rf target/java
mkdir -p target/java/classes target/java/test-classes target/java/example target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/cubiceos/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test-classes java/src/test/java/com/ricemath/cubiceos/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/example java/example/Example.java
javadoc -Xdoclint:all -Werror --release 22 -quiet -d target/java/doc java/src/main/java/com/ricemath/cubiceos/*.java
cargo run --offline --locked $J --release --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/java/fixture_results.tsv 2> target/java/fixture_results.err
bash java/build.sh
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.cubic-eos.lib=$PWD/target/release/libricemath_cubic_eos_capi.so"
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.cubiceos.CoverageTest capi/include/ricemath_cubiceos.h java/README.md
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.cubiceos.ReplayTest target/java/fixture_results.tsv wasm/src/lib.rs
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.cubiceos.ErrorTest
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.cubiceos.EnergyTest "$PWD"
awk '/^<!-- expected output of java\/example\/Example.java -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > target/java/example.expected
test -s target/java/example.expected
$JAVA_RUN -cp target/java/classes:target/java/example Example > target/java/example.log
diff -u target/java/example.expected target/java/example.log
awk '/^```java$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md | diff -u java/example/Example.java -
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.cubiceos.CompatTest
$JAVA_RUN -cp target/java/classes:target/java/test-classes com.ricemath.cubiceos.UncertainReplayTest tests/data/uncertain_reference.tsv 2> target/java/uncertain_replay.err
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/example java/example/UncertaintyExample.java
awk '/^<!-- expected output of java\/example\/UncertaintyExample.java -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > target/java/uncertainty.expected
test -s target/java/uncertainty.expected
$JAVA_RUN -cp target/java/classes:target/java/example UncertaintyExample > target/java/uncertainty.log
diff -u target/java/uncertainty.expected target/java/uncertainty.log
awk '/^```java$/ { n++ } n == 2 && /^```java$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md | diff -u java/example/UncertaintyExample.java -

step "C#: dotnet build (no package source), dotnet format, replay tests, the example of csharp/README.md"
require_tool dotnet
cargo build --offline --locked $J --release -p ricemath-cubic-eos-capi
mkdir -p target/csharp
export RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so"
cargo run --offline --locked $J --release --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/csharp/fixture_results.tsv 2> target/csharp/fixture_results.err
dotnet restore csharp/tests --configfile csharp/NuGet.config
dotnet restore csharp/example --configfile csharp/NuGet.config
dotnet build csharp/tests -c Release --no-restore
dotnet build csharp/example -c Release --no-restore
dotnet format csharp/tests --verify-no-changes --no-restore
dotnet format csharp/example --verify-no-changes --no-restore
dotnet target/csharp/tests/bin/Release/net10.0/RiceMath.CubicEos.Tests.dll capi/include/ricemath_cubiceos.h csharp/README.md target/csharp/fixture_results.tsv
awk '/^<!-- expected output of csharp\/example\/Example.cs -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' csharp/README.md > target/csharp/example.expected
test -s target/csharp/example.expected
dotnet target/csharp/example/bin/Release/net10.0/Example.dll > target/csharp/example.log
diff -u target/csharp/example.expected target/csharp/example.log
awk '/^```csharp$/ { block=1; next } block && /^```$/ { exit } block { print }' csharp/README.md | diff -u csharp/example/Example.cs -
# The NuGet package: pack for this platform into target/csharp/pkg, check the metadata and the version of
# Cargo.toml, then build and run the replay against that folder alone (no library variable set).
bash csharp/pack.sh linux-x64 "$PWD/target/release/libricemath_cubic_eos_capi.so" target/csharp/fixture_results.tsv
grep -q 'tags: \["v\*"\]' .github/workflows/nuget.yml || fail "nuget.yml must publish on a v* tag only"
if grep -Eq 'uses:[[:space:]]+ricemath/' .github/workflows/nuget.yml; then fail "nuget.yml names a workflow of another repository"; fi
grep -q 'branches: \["nuget/\*\*"\]' .github/workflows/nuget.yml || fail "nuget.yml must start on a push to nuget/**"
if grep -Eq 'NUGET_API_KEY|^  publish:|nuget push|environment: nuget' .github/workflows/nuget.yml; then fail "nuget.yml must publish nothing and hold no NuGet key"; fi
grep -q 'name: nuget-package' .github/workflows/nuget.yml || fail "nuget.yml must upload the artifact nuget-package"

# R: build and install the package from r/ into a temporary library against the C library, then run testthat.
step "R: install r/ into a temporary library and run all testthat tests"
cargo build --offline --locked $J --release -p ricemath-cubic-eos-capi
bash r/tools/check.sh

step "user text: no task names, plan rows or Row/task before a task name on the user pages (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
