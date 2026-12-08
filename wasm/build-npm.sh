#!/usr/bin/env bash
# Build the npm package files in wasm/js/: the wasm32-unknown-unknown module as padic.wasm and the
# licence files of the repository root. The copied files are git-ignored; never commit them.
# Usage: wasm/build-npm.sh [cargo build arguments, for example --offline --locked]
set -euo pipefail
root="$(cd "${0%/*}/.." && pwd)"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm" "$root/wasm/js/padic.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
echo "build-npm: wrote wasm/js/padic.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
