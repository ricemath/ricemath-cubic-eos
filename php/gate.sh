#!/usr/bin/env bash
# PHP package: generator check, syntax check, tests and the example of php/README.md.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
fail() { echo "PHP gate: $1" >&2; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"
python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-cubic-eos-capi
out=target/php
mkdir -p "$out"
cargo run --offline --locked -j 2 --release --quiet -p ricemath-cubic-eos-wasm --example fixture_results > "$out/fixture_results.tsv" 2> "$out/fixture_results.err"
lib="$PWD/target/release/libricemath_cubic_eos_capi.so"
while IFS= read -r file; do php -l "$file" > /dev/null; done < <(find php -name '*.php' | sort)
run() { RICEMATH_CUBIC_EOS_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "$@"; }
run php/tests/coverage.php
run php/tests/errors.php
run php/tests/loader.php
run php/tests/replay.php "$out/fixture_results.tsv" wasm/src/lib.rs tests/data/uncertain_reference.tsv
run php/tests/page.php
echo "PHP gate: passed"
