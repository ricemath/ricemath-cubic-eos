#!/usr/bin/env bash
# Kotlin package: generator check, compile, tests and the example of kotlin/README.md.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate: $1" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is absent"
command -v java >/dev/null 2>&1 || fail "java is absent"
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in ../lib beside kotlinc"
python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-cubic-eos-capi
out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/main" "$out/test" "$out/example"
cargo run --offline --locked -j 2 --release --quiet -p ricemath-cubic-eos-wasm --example fixture_results > "$out/fixture_results.tsv" 2> "$out/fixture_results.err"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/cubiceos/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" kotlin/src/main/kotlin/com/ricemath/cubiceos/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" kotlin/src/test/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/example" kotlin/example/Example.kt
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.cubic-eos.lib="$PWD/target/release/libricemath_cubic_eos_capi.so" "$@"
}
cp_test="$out/java:$out/main:$out/test:$stdlib"
run -cp "$cp_test" TestMainKt coverage
run -cp "$cp_test" TestMainKt errors
run -cp "$cp_test" TestMainKt page kotlin/README.md
run -cp "$cp_test" TestMainKt replay "$out/fixture_results.tsv" wasm/src/lib.rs tests/data/uncertain_reference.tsv 2> "$out/replay.err"
awk '/^<!-- expected output of kotlin\/example\/Example.kt -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' kotlin/README.md > "$out/example.expected"
test -s "$out/example.expected"
run -cp "$out/java:$out/main:$out/example:$stdlib" ExampleKt > "$out/example.log"
diff -u "$out/example.expected" "$out/example.log"
awk '/^```kotlin$/ { block=1; next } block && /^```$/ { exit } block { print }' kotlin/README.md | diff -u kotlin/example/Example.kt -
echo "Kotlin gate: passed"
