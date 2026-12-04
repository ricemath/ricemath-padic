#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json
cargo test --offline --locked $J --example validation_report

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-padic-capi
mkdir -p target/capi
step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi
step "C library: no_std static library for thumbv7em-none-eabihf"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-padic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_padic_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; no_std C library"
fi
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_padic_capi -lm -o target/capi/example-shared
  awk 'f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print} index($0,"<!-- expected output of capi/examples/example.c -->")==1 {f=1}' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example | diff -u target/capi/example.expected -
  LD_LIBRARY_PATH=target/release target/capi/example-shared | diff -u target/capi/example.expected -
else
  echo "SKIPPED: cc is not installed; C library example"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }
}
step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt -l and goimports -l print nothing"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }
step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
  case "$f" in
    *.pm)
      out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
      if printf '%s\n' "$out" | grep -q -E '(ERROR|WARNING)'; then printf '%s\n' "$out"; exit 1; fi ;;
  esac
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
bad=$(grep -n -E '##[[:space:]]*no critic' $(perl_files) | grep -v -E '## no critic \([A-Za-z:]+\) -- .+' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
if have perlcritic; then
  for f in $(perl_files); do perlcritic --profile perl/.perlcriticrc "$f"; done
fi
step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi
step "Perl: tests under prove"
if ! perl -MTest2::V0 -e1 2>/dev/null; then
  echo "SKIPPED: Perl module Test2::V0 is not installed"
else
  prove -I perl/lib -r perl/t
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly module"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host; WebAssembly module"
else
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-padic-wasm
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm target/wasm/padic.wasm
  node wasm/tests/check-types.mjs target/wasm/padic.wasm
  cargo run --offline --locked $J --quiet -p ricemath-padic-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/padic.wasm target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/padic.wasm > target/wasm/example.actual
  awk 'f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print} index($0,"<!-- expected output of wasm/js/example.mjs -->")==1 {f=1}' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml --select ALL python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-padic-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" RICEMATH_PADIC_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

step "MATLAB: generated files match the C header"
matlab_start=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(find matlab -name '*.m' -exec grep -n -E 'mh:ignore_style|pragma Justify' {} + | grep -v -E 'mh:ignore_style -- [^[:space:]]|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
for tool in mh_style mh_lint mh_metric; do
  if have "$tool"; then
    # Some released style/lint versions have no --ci flag; they fail on findings by default.
    if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab/; else "$tool" matlab/; fi
  fi
done
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  MATLAB_SYS=$(mkoctfile -p OCTINCLUDEDIR)
  if have gcc; then
    gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$MATLAB_SYS" -c matlab/src/mex_core.c -o /dev/null
  fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYS"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --include="$MATLAB_SYS/mex.h" matlab/src/mex_core.c; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-padic-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_padic_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-padic-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_PADIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
printf 'MATLAB steps: %s seconds\n' "$((SECONDS - matlab_start))"

printf '\nGATE GREEN\n'
