#!/usr/bin/env bash
# Kotlin package gate: build the C library, compile Java and Kotlin, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "error: Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "error: Kotlin: java is not installed" >&2; exit 1; }
kotlinc_real="$(readlink -f "$(command -v kotlinc)")"
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "error: Kotlin: kotlin-stdlib.jar is not in $(dirname "$kotlinc_real")/../lib" >&2; exit 1; }

lib="$PWD/target/release/libricemath_padic_capi.so"
out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"

cargo build --release --offline --locked -p ricemath-padic-capi
[ -f "$lib" ] || { echo "error: Kotlin: $lib was not built" >&2; exit 1; }
# The replay data: the same command as the Java step of tools/gate.sh.
cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > "$out/fixture_results.tsv"

javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/padic/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/padic/kotlin/*.kt kotlin/src/test/kotlin/TestMain.kt

cp="$out/classes:$out/java:$stdlib"
run() { java --enable-native-access=ALL-UNNAMED -Dricemath.padic.lib="$lib" -cp "$1" "${@:2}"; }
run "$cp" TestMainKt coverage
run "$cp" TestMainKt errors
run "$cp" TestMainKt replay "$out/fixture_results.tsv"
run "$cp" TestMainKt page "$out/example"

kotlinc -Werror -jvm-target 22 -cp "$out/classes:$out/java" -d "$out/example/classes" \
  "$out/example/Example.kt" "$out/example/ErrorExample.kt"
for name in Example ErrorExample; do
  run "$out/example/classes:$cp" "${name}Kt" > "$out/example/$name.actual"
  cmp "$out/example/$name.actual" "$out/example/$name.expected" \
    || { echo "error: Kotlin: the output of $name differs from the page" >&2; exit 1; }
done
echo "Kotlin package tests: PASS"
