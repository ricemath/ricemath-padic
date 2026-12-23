#!/usr/bin/env bash
# Offline jar for the host platform. Native library directory and output jar are arguments.
set -euo pipefail
native_dir="${1:?native library directory required}"
output="${2:?output jar required}"
os=$(uname -s)
arch=$(uname -m)
case "$os" in
  Linux) os=linux; file=libricemath_padic_capi.so ;;
  Darwin) os=macos; file=libricemath_padic_capi.dylib ;;
  MINGW*|MSYS*) os=windows; file=ricemath_padic_capi.dll ;;
  *) echo "Unsupported jar platform: $os-$arch" >&2; exit 1 ;;
esac
case "$arch" in amd64|x86_64) arch=x86_64 ;; arm64|aarch64) arch=aarch64 ;; esac
stage=$(mktemp -d target/java-jar-XXXXXXXX)
mkdir -p "$stage/classes" "$stage/resources/native/$os-$arch" "$stage/resources/META-INF"
javac --release 22 -Xlint:all -Werror -d "$stage/classes" java/src/main/java/com/ricemath/padic/*.java
cp "$native_dir/$file" "$stage/resources/native/$os-$arch/"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$stage/resources/META-INF/"
jar --create --file "$output" -C "$stage/classes" . -C "$stage/resources" .
