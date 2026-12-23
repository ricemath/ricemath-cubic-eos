#!/usr/bin/env bash
# Build and run the C# tests. Run from the repository root.
set -euo pipefail
export RICEMATH_CUBIC_EOS_LIB="$PWD/target/release/libricemath_cubic_eos_capi.so"
mkdir -p target/csharp
cargo run --offline --locked --release --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/csharp/fixture_results.tsv 2> target/csharp/fixture_results.err
dotnet restore csharp/tests
dotnet build csharp/tests -c Release --no-restore
dotnet target/csharp/tests/bin/Release/net10.0/RiceMath.CubicEos.Tests.dll capi/include/ricemath_cubiceos.h csharp/README.md target/csharp/fixture_results.tsv
