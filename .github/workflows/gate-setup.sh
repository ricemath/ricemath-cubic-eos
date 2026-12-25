#!/usr/bin/env bash
# Install runner prerequisites before the offline gate.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
# Use one archive snapshot to fix the versions of system packages.
APT_SNAPSHOT=20261201T000000Z
sudo apt-get --snapshot "$APT_SNAPSHOT" update
sudo apt-get --snapshot "$APT_SNAPSHOT" install -y binutils build-essential clang-tidy cppcheck gnucobol \
  gcc-mingw-w64-x86-64 libffi-platypus-perl octave-dev libperl-critic-perl \
  libtest2-suite-perl octave perltidy wine wine64 \
  python3-dev python3-pip python3-venv qemu-user gcc-aarch64-linux-gnu
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  pip==25.1.1 setuptools==78.1.1 wheel==0.46.3 \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44

# Match the gate's external JavaScript tool directory.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund --package-lock=false \
  typescript@5.9.3 eslint@9.39.1 prettier@3.6.2 \
  typescript-eslint@8.48.1 @types/node@22.19.1
export PATH="$HOME/.local/bin:$HOME/go/bin:$PATH"
export GOMAXPROCS=2 GOFLAGS='-p=2'
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# capi and wasm use the root workspace lockfile. pyo3 has its own lockfile.
cargo fetch --locked --manifest-path Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
