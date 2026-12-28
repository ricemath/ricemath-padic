#!/usr/bin/env bash
# Build and run the C# replay against the package in target/csharp/pkg, with no other package source
# and no library variable. Run from the repository root after csharp/pack.sh.
# Usage: csharp/replay/run.sh [results.tsv]
set -euo pipefail
cd "${0%/*}/../.."
export DOTNET_CLI_HOME="$PWD/target/dotnet" DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
test -s "target/csharp/pkg/RiceMath.Padic.$version.nupkg"
# A new packages folder each run, so that no earlier copy of the same version is used.
mkdir -p target/csharp
packages=$(mktemp -d "$PWD/target/csharp/packages.XXXXXX")
dotnet build csharp/replay/RiceMath.Padic.Replay.csproj -nologo -v q -warnaserror \
  -p:PadicVersion="$version" -p:RestorePackagesPath="$packages"
dll=$(find target/csharp/bin/RiceMath.Padic.Replay -name RiceMath.Padic.Replay.dll | head -1)
# The package must have put the native file next to the program.
env -u RICEMATH_PADIC_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH dotnet "$dll" "${1:-target/wasm/fixture_results.tsv}"
