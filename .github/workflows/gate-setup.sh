#!/usr/bin/env bash
# Install runner prerequisites before the offline gate.
set -euo pipefail
cd "${0%/*}/../.."
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential clang-tidy cppcheck libperl-critic-perl libtest2-suite-perl perltidy \
  python3-pip python3-venv octave liboctave-dev gcc-mingw-w64-x86-64 wine \
  r-base-core r-cran-testthat
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
# This prefix is also used by the gate and the Excel ESLint configuration.
npm install --prefix "$HOME/.local/share/ricemath-js-tools" --no-audit --no-fund \
  typescript@5.9.3 eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.2 @types/node@22.20.7
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
# The early gate checks need tsc before the Excel steps add the package prefix.
printf '%s\n' "$HOME/.local/share/ricemath-js-tools/node_modules/.bin" >> "$GITHUB_PATH"
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss-hit==0.9.44 miss-hit-core==0.9.44 maturin==1.16.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# capi and wasm share the root lockfile. The Python extension is a separate workspace.
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
