#!/usr/bin/env bash
# Build the WebAssembly module and fill wasm/js/ for `npm pack` or `npm publish`.
# Copies the module as wasm/js/cubic-eos.wasm, and LICENSE-MIT, LICENSE-APACHE and NOTICE of the
# repository root into wasm/js/. The copied files are git-ignored. Extra arguments go to cargo build.
set -euo pipefail
root="$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm" "$root/wasm/js/cubic-eos.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$file" "$root/wasm/js/$file"; done
echo "wasm/js/ is ready: cubic-eos.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
