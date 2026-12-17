#!/usr/bin/env bash
# COBOL checks. Run from the repository root.
set -euo pipefail
step() { printf "\n== %s\n" "$*"; }
fail() { printf "gate: ERROR: %s\n" "$*" >&2; exit 1; }
for tool in cargo cobc; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done
version=$(cobc --version | head -n 1 | sed -n 's/.* \([0-9][0-9]*\)\.[0-9][0-9]*.*/\1/p')
test -n "$version" && test "$version" -ge 3 || fail "cobc must be GnuCOBOL 3 or later"
step "COBOL: build the C library and the replay program (cobol/)"
cargo build --offline --locked -j 2 --release -p ricemath-padic-capi
lib="$PWD/target/release"
mkdir -p target/cobol
cobc -x -fixed -Wall -I cobol/copy -o target/cobol/replay cobol/test/replay.cob \
  -L "$lib" -lricemath_padic_capi
step "COBOL: replay the fixtures"
LD_LIBRARY_PATH="$lib" target/cobol/replay | tee target/cobol/replay.out
tail -n 1 target/cobol/replay.out | grep -q '^replay: all rows agree$'
step "COBOL: the example of cobol/README.md"
cobc -x -fixed -Wall -I cobol/copy -o target/cobol/example cobol/examples/example.cob \
  -L "$lib" -lricemath_padic_capi
LD_LIBRARY_PATH="$lib" target/cobol/example | diff -u cobol/examples/example.expected -
