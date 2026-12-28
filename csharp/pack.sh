#!/usr/bin/env bash
# Pack RiceMath.Padic into target/csharp/pkg, then replay the fixtures from that package.
# Usage: csharp/pack.sh [library-file | native-directory]
#   With a library file: stage it under the folder of this platform, then pack.
#   With a directory (the merged artifacts native-<rid>, one <rid>/native/ folder each): stage all of them.
#   With KEEP_STAGE=1: pack the tree already in target/nuget-native/runtimes (all platforms).
set -euo pipefail
cd "${0%/*}/.."
export DOTNET_CLI_HOME="$PWD/target/dotnet" DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
stage=target/nuget-native
if [[ -z "${KEEP_STAGE:-}" ]]; then
  if [[ -d "${1:-}" ]]; then
    rm -rf "$stage"
    mkdir -p "$stage/runtimes"
    cp -R "$1"/. "$stage/runtimes/"
  else
    case "$(uname -s)-$(uname -m)" in
      Linux-x86_64) rid=linux-x64 file=libricemath_padic_capi.so ;;
      Linux-aarch64|Linux-arm64) rid=linux-arm64 file=libricemath_padic_capi.so ;;
      Darwin-x86_64) rid=osx-x64 file=libricemath_padic_capi.dylib ;;
      Darwin-arm64) rid=osx-arm64 file=libricemath_padic_capi.dylib ;;
      MINGW*-x86_64|MSYS*-x86_64) rid=win-x64 file=ricemath_padic_capi.dll ;;
      *) echo "csharp/pack.sh: unknown platform" >&2; exit 1 ;;
    esac
    lib="${1:-target/release/$file}"
    test -s "$lib"
    mkdir -p "$stage/runtimes/$rid/native"
    cp "$lib" "$stage/runtimes/$rid/native/"
  fi
fi
test -n "$(find "$stage/runtimes" -type f 2>/dev/null | head -1)"
mkdir -p target/csharp target/csharp/pkg
dotnet pack csharp/src/RiceMath.Padic.csproj -c Release -nologo -v q -warnaserror -o target/csharp/pkg
# The fixture results come from the Rust example, not from a typed file; the replay reads the package only.
mkdir -p target/replay
cargo run --offline --locked --quiet -j 2 -p ricemath-padic-wasm --example fixture_results > target/replay/results.tsv
bash csharp/replay/run.sh target/replay/results.tsv
