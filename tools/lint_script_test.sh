#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/repo/tools" "$work/repo/wasm" "$work/repo/java" "$work/bin"
cp "$here/tools/lint.sh" "$work/repo/tools/lint.sh"
# A false node and javac: the first checks only the word BAD in the file, the second needs no file.
printf '#!/bin/sh\nfor a; do case "$a" in -*) ;; *) grep -q BAD "$a" && exit 1;; esac; done\nexit 0\n' > "$work/bin/node"
printf '#!/bin/sh\nexit 0\n' > "$work/bin/javac"
chmod +x "$work/bin/node" "$work/bin/javac"
cd "$work/repo"
echo ok > wasm/a.js
echo ok > java/readme.txt
git init -q . && git add -A
git -c user.name=t -c user.email=t@t commit -q -m base
run() { PATH="$work/bin:$PATH" HOME="$work/home" sh tools/lint.sh "$@" 2>&1; }
# Given a clean branch, no language is named.
out=$(run) || { echo "clean branch must pass"; exit 1; }
test -z "$out" || { echo "clean branch must name no language: $out"; exit 1; }
# Given a new file that is not in git, only its language is linted.
mkdir -p wasm; echo ok > wasm/b.js
out=$(run) || { echo "new file must pass: $out"; exit 1; }
test "$out" = "lint: wasm is done" || { echo "only wasm expected: $out"; exit 1; }
# Given a finding, exit 1 and the language is named.
git add -A; echo BAD > wasm/b.js; git add -A
if out=$(run --all); then echo "finding must fail"; exit 1; fi
case "$out" in *"lint: wasm has findings"*) ;; *) echo "language not named: $out"; exit 1;; esac
# Given a tool that is not installed, the script fails.
echo ok > wasm/b.js; git add -A
if out=$(PATH="/nonexistent:/usr/bin:/bin" HOME="$work/home" sh tools/lint.sh wasm 2>&1) && ! command -v node >/dev/null 2>&1; then echo "missing tool must fail"; exit 1; fi
echo "lint script test passed"
