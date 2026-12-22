#!/usr/bin/env bash
# Build and replay a jar offline with this host's native library.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
case "$(uname -s)" in
  Linux) platform=linux; file=libricemath_cubic_eos_capi.so ;;
  Darwin) platform=macos; file=libricemath_cubic_eos_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) platform=windows; file=ricemath_cubic_eos_capi.dll ;;
  *) echo 'unsupported jar build platform' >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64|amd64) arch=x86_64 ;;
  aarch64|arm64) arch=aarch64 ;;
  *) echo 'unsupported jar build architecture' >&2; exit 1 ;;
esac
classes=target/java/classes
tests=target/java/test-classes
mkdir -p "$classes" "$tests" "target/java/resources/native/$platform-$arch" target/java/resources/META-INF
javac --release 22 -Xlint:all -Werror -d "$classes" java/src/main/java/com/ricemath/cubiceos/*.java
javac --release 22 -Xlint:all -Werror -cp "$classes" -d "$tests" java/src/test/java/com/ricemath/cubiceos/*.java
cp "${1:-target/release}/$file" "target/java/resources/native/$platform-$arch/"
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
jar --create --file target/java/ricemath-cubic-eos.jar -C "$classes" . -C target/java/resources .
# A supplied multi-platform jar is the artifact replayed by the release workflow.
packed=${2:-target/java/ricemath-cubic-eos.jar}
separator=:
if [ "$platform" = windows ]; then separator=';'; fi
unset RICEMATH_CUBIC_EOS_LIB JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS LD_LIBRARY_PATH DYLD_LIBRARY_PATH
runner=(java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$packed$separator$tests")
"${runner[@]}" com.ricemath.cubiceos.LoaderTest
"${runner[@]}" com.ricemath.cubiceos.ReplayTest target/java/fixture_results.tsv wasm/src/lib.rs
"${runner[@]}" com.ricemath.cubiceos.ErrorTest
