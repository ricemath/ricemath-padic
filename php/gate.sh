#!/usr/bin/env bash
# PHP package gate: build the C library, check the declarations, run the tests and the page examples.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" != "${BASH_SOURCE[0]}" ] || here=.
cd "$(cd -- "$here" && pwd)/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "error: PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "error: PHP: the ffi extension is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check

lib="$PWD/target/release/libricemath_padic_capi.so"
out=target/php
rm -rf "$out/example" "$out/fixture_results.tsv"
mkdir -p "$out/example"

cargo build --release --offline --locked -p ricemath-padic-capi
[ -f "$lib" ] || { echo "error: PHP: $lib was not built" >&2; exit 1; }
# The replay data: the same command as the Java step of tools/gate.sh.
cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > "$out/fixture_results.tsv"

find php -name '*.php' -print0 | while IFS= read -r -d '' file; do php -l "$file" >/dev/null; done

run() { RICEMATH_PADIC_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 "$@"; }
run php/tests/coverage.php
run php/tests/errors.php
run php/tests/loader.php
run php/tests/replay.php "$out/fixture_results.tsv"
run php/tests/page.php "$out/example"

# The examples of the page run like a user program: a vendor/autoload.php next to them.
mkdir -p "$out/example/vendor"
printf '<?php\nrequire %s;\n' "'$PWD/php/autoload.php'" > "$out/example/vendor/autoload.php"
for name in Example ErrorExample; do
  (cd "$out/example" && run "$name.php") > "$out/example/$name.actual"
  cmp "$out/example/$name.actual" "$out/example/$name.expected" \
    || { echo "error: PHP: the output of $name differs from the page" >&2; exit 1; }
done
echo "PHP package tests: PASS"
