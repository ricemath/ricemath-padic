#!/usr/bin/env bash
# Visual Basic package gate: build the C library, build the VB projects offline, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

export DOTNET_CLI_HOME="$PWD/target/dotnet" DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
export DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
lib="$PWD/target/release/libricemath_padic_capi.so"
out="$PWD/target/vb"
rm -rf "$out"
mkdir -p "$out/nosrc" "$out/page"

cargo build --release --offline --locked -p ricemath-padic-capi
[ -f "$lib" ] || { echo "error: Visual Basic: $lib was not built" >&2; exit 1; }
# The replay data: the same command as the C# step of tools/gate.sh.
cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > "$out/fixture_results.tsv"

for project in vb/example/Example.vbproj vb/tests/RiceMath.Padic.Vb.Tests.vbproj; do
  dotnet build "$project" -c Release -warnaserror -nologo -v q "-p:RestoreSources=$out/nosrc"
done

RICEMATH_PADIC_LIB="$lib" dotnet "$out/bin/RiceMath.Padic.Vb.Tests/Release/net10.0/RiceMath.Padic.Vb.Tests.dll" "$out/fixture_results.tsv"

# The example and its output come from the page; the example source must equal the page text.
python3 -I - vb/README.md vb/example/Program.vb "$out/page/expected.txt" <<'PY'
import re, sys
page, source, expected = sys.argv[1:4]
text = open(page, encoding="utf-8").read()
m = re.search(r"```vb\n(.*?)```\s*\nOutput:\s*\n\n```text\n(.*?)```", text, re.DOTALL)
if not m:
    sys.exit("error: Visual Basic: the page has no example with output")
if m.group(1) != open(source, encoding="utf-8").read():
    sys.exit("error: Visual Basic: the example of the page differs from vb/example/Program.vb")
open(expected, "w", encoding="utf-8").write(m.group(2))
PY
RICEMATH_PADIC_LIB="$lib" dotnet "$out/bin/Example/Release/net10.0/Example.dll" > "$out/page/actual.txt"
cmp "$out/page/actual.txt" "$out/page/expected.txt" \
  || { echo "error: Visual Basic: the output of the example differs from the page" >&2; exit 1; }
echo "Visual Basic package tests: PASS"
