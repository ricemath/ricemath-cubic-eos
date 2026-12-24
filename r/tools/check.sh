#!/usr/bin/env bash
# Build the R package from a copy of r/ against the C library, then run its tests.
# Run from the repository root, after: cargo build --release -p ricemath-cubic-eos-capi
# It writes the results file of the Rust fixtures and passes it in RICEMATH_CUBIC_EOS_RESULTS.
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root="$PWD"
work="$root/target/r"
mkdir -p "$work"
tmp=$(mktemp -d "$work/build.XXXXXX")
mkdir -p "$tmp/lib" "$tmp/src"
cp -R r "$tmp/src/r"
export RICEMATH_CAPI_INCLUDE="$root/capi/include"
export RICEMATH_CAPI_LIB="$root/target/release/libricemath_cubic_eos_capi.a"
cargo run --offline --locked --quiet -p ricemath-cubic-eos-wasm --example fixture_results > "$work/fixture_results.tsv"
export RICEMATH_CUBIC_EOS_RESULTS="$work/fixture_results.tsv"
export RICEMATH_UNCERTAIN_REFERENCE="$root/tests/data/uncertain_reference.tsv"
R CMD INSTALL --no-test-load -l "$tmp/lib" "$tmp/src/r" > "$tmp/install.log" 2>&1 || {
  cat "$tmp/install.log"
  exit 1
}
tail -n 3 "$tmp/install.log"
R_LIBS="$tmp/lib" Rscript -e 'library(testthat); library(cubiceos); res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE); df <- as.data.frame(res); cat("tests:", nrow(df), "failed:", sum(df$failed), "errors:", sum(df$error), "\n")'
