#!/usr/bin/env bash
# Fortran checks. Run from the repository root.
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
step() { printf "\n== %s\n" "$*"; }
fail() { printf "gate: ERROR: %s\n" "$*" >&2; exit 1; }
for tool in cargo fpm gfortran; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done
step "Fortran: build and replay the fixtures (fortran/)"
cargo build --offline --locked -j 2 --release -p ricemath-padic-capi
lib="$PWD/target/release"
(cd fortran && LD_LIBRARY_PATH="$lib" fpm test --flag "-Wall -Wextra -Werror -Wno-compare-reals -Wno-maybe-uninitialized" \
  --link-flag "-L$lib")
