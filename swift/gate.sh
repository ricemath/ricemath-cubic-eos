#!/usr/bin/env bash
# Swift package: generator check, build, tests and the example of swift/README.md.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "Swift gate: $1" >&2; exit 1; }
python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-cubic-eos-capi
root="$PWD"
out=target/swift
mkdir -p "$out"
cargo run --offline --locked -j 2 --release --quiet -p ricemath-cubic-eos-wasm --example fixture_results > "$out/fixture_results.tsv" 2> "$out/fixture_results.err"
flags=(--package-path swift --scratch-path "$root/$out" -Xswiftc -warnings-as-errors
  -Xlinker -L"$root/target/release" -Xlinker -rpath -Xlinker "$root/target/release")
swift build "${flags[@]}"
RICEMATH_ROOT="$root" RICEMATH_FIXTURE_RESULTS="$root/$out/fixture_results.tsv" \
  swift test "${flags[@]}" 2>&1 | tee "$out/test.log"
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' "$out/test.log" || fail "no test ran, or a test failed"
if grep -q 'skipped' "$out/test.log"; then fail "a test was skipped"; fi
awk '/^<!-- expected output of swift\/Sources\/RiceMathCubicEosExample\/main.swift -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' swift/README.md > "$out/example.expected"
test -s "$out/example.expected" || fail "the page has no expected output of the example"
swift run "${flags[@]}" RiceMathCubicEosExample > "$out/example.log"
diff -u "$out/example.expected" "$out/example.log"
awk '/^```swift$/ { block=1; next } block && /^```$/ { exit } block { print }' swift/README.md | diff -u swift/Sources/RiceMathCubicEosExample/main.swift -
echo "Swift gate: passed"
