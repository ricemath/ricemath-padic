#!/usr/bin/env bash
# Swift package gate: build the C library, run the XCTest tests, run the page examples and compare.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

root="$PWD"
lib="$root/target/release"
out="$root/target/swift"
rm -rf "$out/example" "$out/fixture_results.tsv"
mkdir -p "$out/example"

cargo build --release --offline --locked -p ricemath-padic-capi
[ -f "$lib/libricemath_padic_capi.so" ] || { echo "error: Swift: $lib/libricemath_padic_capi.so was not built" >&2; exit 1; }
# The replay data: the same command as the Java step of tools/gate.sh.
cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > "$out/fixture_results.tsv"

flags=(-Xswiftc -warnings-as-errors -Xlinker "-L$lib" -Xlinker -rpath -Xlinker "$lib")
log="$out/swift-test.log"
RICEMATH_PADIC_REPLAY="$out/fixture_results.tsv" swift test --package-path swift --scratch-path "$out" "${flags[@]}" 2>&1 | tee "$log"
# XCTest line: "Executed N tests"; the line "Test run with 0 tests" of the other library is normal.
executed="$(sed -n 's/^[[:space:]]*Executed \([0-9][0-9]*\) tests\{0,1\},.*/\1/p' "$log" | tail -n 1)"
[ -n "$executed" ] && [ "$executed" -gt 0 ] || { echo "error: Swift: no test was executed" >&2; exit 1; }
if grep -Eq "error:|[1-9][0-9]* failures|skipped" "$log"; then echo "error: Swift: a test failed or was skipped" >&2; exit 1; fi
grep -q "Swift exact replay:" "$log" || { echo "error: Swift: the replay did not run" >&2; exit 1; }

# The examples and their output come from the page.
page=swift/README.md
block() { # block <language> <number>
  awk -v lang="$1" -v n="$2" '
    $0 == "```" lang { count++; inside = (count == n); next }
    /^```$/ { inside = 0; next }
    inside { print }' "$page"
}
block swift 1 > "$out/example/Example.swift"
block text 1 > "$out/example/Example.expected"
{ echo "import RiceMathPadic"; block swift 2; } > "$out/example/ErrorExample.swift"
block text 2 > "$out/example/ErrorExample.expected"
for f in Example.swift Example.expected ErrorExample.swift ErrorExample.expected; do
  [ -s "$out/example/$f" ] || { echo "error: Swift: the page has no text for $f" >&2; exit 1; }
done
cmp "$out/example/Example.swift" swift/Sources/RiceMathPadicExample/main.swift \
  || { echo "error: Swift: the example of the page differs from RiceMathPadicExample" >&2; exit 1; }
if grep -q "package: in preparation" "$page"; then echo "error: Swift: the page says in preparation" >&2; exit 1; fi

"$out/debug/RiceMathPadicExample" > "$out/example/Example.actual"
cmp "$out/example/Example.actual" "$out/example/Example.expected" \
  || { echo "error: Swift: the output of Example differs from the page" >&2; exit 1; }

# The error example: compile it against the built module and objects.
mkdir -p "$out/example/err"
cp "$out/example/ErrorExample.swift" "$out/example/err/main.swift"
swiftc -warnings-as-errors -I "$out/debug/Modules" \
  -Xcc "-fmodule-map-file=$root/swift/Sources/CRiceMathPadic/module.modulemap" \
  "$out/example/err/main.swift" "$out/debug/RiceMathPadic.build/"*.o \
  -L "$lib" -lricemath_padic_capi -Xlinker -rpath -Xlinker "$lib" -o "$out/example/err/ErrorExample"
"$out/example/err/ErrorExample" > "$out/example/ErrorExample.actual"
cmp "$out/example/ErrorExample.actual" "$out/example/ErrorExample.expected" \
  || { echo "error: Swift: the output of ErrorExample differs from the page" >&2; exit 1; }
echo "Swift package tests: PASS ($executed tests)"
