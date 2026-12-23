#!/usr/bin/env bash
# Build and run the C# replay against the package in target/csharp/pkg and nothing else:
# one local package source, a fresh package cache, no library variable set.
# Usage: csharp/replay-package.sh <fixture_results.tsv>
# Run from the repository root, after csharp/pack.sh (or after a download of the package).
set -euo pipefail
tsv="$1"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -n "$version"
test -f "target/csharp/pkg/RiceMath.CubicEos.$version.nupkg"
unset RICEMATH_CUBIC_EOS_LIB
rm -rf target/csharp/pkg-cache target/csharp/package-test
dotnet restore csharp/package-test --configfile csharp/package-test/NuGet.config --packages target/csharp/pkg-cache -p:CubicEosPackageVersion="$version"
dotnet build csharp/package-test -c Release --no-restore -p:CubicEosPackageVersion="$version"
dotnet target/csharp/package-test/bin/Release/net10.0/RiceMath.CubicEos.PackageTests.dll \
  capi/include/ricemath_cubiceos.h csharp/README.md "$tsv"
