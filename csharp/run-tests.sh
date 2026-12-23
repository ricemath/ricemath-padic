#!/usr/bin/env bash
# Build the C# binding offline, check the format and run the console tests.
# Run from the repository root. The native library must be built: cargo build --release -p ricemath-padic-capi
set -euo pipefail
cd "${0%/*}/.."
command -v dotnet >/dev/null 2>&1 || { echo "csharp: dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_HOME="$PWD/target/dotnet" DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
export DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
mkdir -p target/csharp
# The nuget.config of csharp/ clears every package source, so the restore needs no network.
dotnet build csharp/tests/RiceMath.Padic.Tests.csproj -nologo -v q -warnaserror
dotnet format csharp/tests/RiceMath.Padic.Tests.csproj --verify-no-changes --no-restore
LIB="${RICEMATH_PADIC_LIB:-$PWD/target/release/libricemath_padic_capi.so}"
RICEMATH_PADIC_LIB="$LIB" dotnet target/csharp/bin/RiceMath.Padic.Tests/Debug/net10.0/RiceMath.Padic.Tests.dll "${1:-target/wasm/fixture_results.tsv}"
