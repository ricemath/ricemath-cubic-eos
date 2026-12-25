#!/usr/bin/env bash
# Builds and runs the COBOL tests. Usage: cobol/tests/run.sh <results.tsv> <libricemath_cubic_eos_capi.a>
set -euo pipefail
results=$1
lib=$2
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
out=${COBOL_BUILD_DIR:-$root/../target/cobol}
mkdir -p "$out"
cobc --version > "$out/cobc.version"
head -n 1 "$out/cobc.version"
for prog in replay errors; do
  cobc -x -free -static -I "$root/copy" -o "$out/$prog" "$here/$prog.cob" "$here/rmfx.c" "$lib" -ldl -lpthread -lm
done
"$out/replay" "$results"
"$out/errors"
cobc -x -free -static -I "$root/copy" -o "$out/reference" "$here/reference.cob" "$here/rmref.c" "$lib" -ldl -lpthread -lm
"$out/reference" "${RICEMATH_CUBIC_EOS_DATA:-$root/../tests/data}"
cobc -x -free -static -I "$root/copy" -o "$out/uncertain" "$root/examples/uncertain.cob" "$lib" -ldl -lpthread -lm
"$out/uncertain" > "$out/uncertain.out"
grep -q "same_value TRUE" "$out/uncertain.out"
cobc -x -free -static -Wall -I "$root/copy" -o "$out/functions" "$here/functions.cob" "$here/rmfn.c" "$lib" -ldl -lpthread -lm
"$out/functions" "${RICEMATH_CUBIC_EOS_DATA:-$root/../tests/data}"
cobc -x -free -static -Wall -I "$root/copy" -o "$out/energy" "$here/energy.cob" "$here/rmfn.c" "$lib" -ldl -lpthread -lm
"$out/energy" "${RICEMATH_CUBIC_EOS_DATA:-$root/../tests/data}"
cobc -x -free -static -I "$root/copy" -o "$out/saturation" "$root/examples/saturation.cob" "$lib" -ldl -lpthread -lm
"$out/saturation" > "$out/saturation.out"
grep -q "status +0000001281 for T = 0" "$out/saturation.out"
