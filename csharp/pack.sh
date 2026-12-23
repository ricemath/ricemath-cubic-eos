#!/usr/bin/env bash
# Pack the NuGet package for this platform into target/csharp/pkg, then run csharp/replay-package.sh on it.
# Usage: csharp/pack.sh <rid> <path of the built C library> <fixture_results.tsv>
# Run from the repository root. A release build of the C library must exist.
set -euo pipefail
rid="$1"; lib="$2"; tsv="$3"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -n "$version"
grep -q "<Version>$version</Version>" csharp/src/RiceMath.CubicEos.csproj || { echo "csharp: ERROR: <Version> differs from Cargo.toml ($version)" >&2; exit 1; }
test -f "$lib"
stage=target/csharp/native
rm -rf target/csharp/pkg target/csharp/pkg-cache target/csharp/package-test "$stage"
mkdir -p "$stage/runtimes/$rid/native" target/csharp/pkg
cp "$lib" "$stage/runtimes/$rid/native/"
dotnet pack csharp/src -c Release -o target/csharp/pkg -p:NativeStage="$PWD/$stage/"
package="target/csharp/pkg/RiceMath.CubicEos.$version.nupkg"
test -f "$package"
listing=$(unzip -Z1 "$package")
grep -qx "runtimes/$rid/native/$(basename "$lib")" <<< "$listing"
grep -qx "README.md" <<< "$listing"
unzip -p "$package" RiceMath.CubicEos.nuspec > target/csharp/package.nuspec
grep -q "<id>RiceMath.CubicEos</id>" target/csharp/package.nuspec
grep -q "<version>$version</version>" target/csharp/package.nuspec
grep -q '<license type="expression">MIT OR Apache-2.0</license>' target/csharp/package.nuspec
grep -q '<readme>README.md</readme>' target/csharp/package.nuspec
grep -q '<repository type="git" url="https://github.com/ricemath/ricemath-cubic-eos"' target/csharp/package.nuspec
grep -q 'projectUrl>https://ricemath.com/\?<' target/csharp/package.nuspec
if grep -q '<dependency ' target/csharp/package.nuspec; then echo "csharp: ERROR: the package has a dependency" >&2; exit 1; fi
bash csharp/replay-package.sh "$tsv"
