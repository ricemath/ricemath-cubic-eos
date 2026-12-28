#!/usr/bin/env bash
# Visual Basic: build the example and the test program over the C# assembly, run both, check the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cargo build --release --offline --locked -p ricemath-cubic-eos-capi
out=target/vb
mkdir -p "$out"
# The same command as the C# step of tools/gate.sh; the output goes to target/vb/.
cargo run --offline --locked -j 2 --release --quiet -p ricemath-cubic-eos-wasm --example fixture_results > "$out/fixture_results.tsv" 2> "$out/fixture_results.err"
test -s "$out/fixture_results.tsv"
nosrc="$PWD/$out/nosrc"
mkdir -p "$nosrc"
for project in vb/tests/RiceMath.CubicEos.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$nosrc"
  dotnet build "$project" -c Release -warnaserror -warnnotaserror:MSB3539 --no-restore
done
export RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so"
dotnet "$out/RiceMath.CubicEos.Vb.Tests/bin/Release/net10.0/RiceMath.CubicEos.Vb.Tests.dll" \
  "$out/fixture_results.tsv" tests/data/uncertain_reference.tsv vb/README.md
awk '/^<!-- expected output of vb\/example\/Program.vb -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' vb/README.md > "$out/example.expected"
test -s "$out/example.expected"
dotnet "$out/Example/bin/Release/net10.0/Example.dll" > "$out/example.log"
diff -u "$out/example.expected" "$out/example.log"
awk '/^```vb$/ { block=1; next } block && /^```$/ { exit } block { print }' vb/README.md | diff -u vb/example/Program.vb -
echo "Visual Basic gate: passed"
