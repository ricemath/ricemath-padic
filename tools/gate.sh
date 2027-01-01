#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Every tool folder this gate adds, once, before any build.
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${0%/*}/.."
# Keep tool caches in the build tree for restricted hosts.
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/cache}"
export STATICCHECK_CACHE="${STATICCHECK_CACHE:-$PWD/target/cache/staticcheck}"
export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$PWD/target/cache/golangci-lint}"
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# Check every prerequisite before building, and report all missing items together.
require_tools() {
  local name missing=0 targets="" line found module
  for name in "$@"; do
    if ! command -v "$name" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$name" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if ! targets=$(rustup target list --installed); then
      printf 'MISSING TOOL: rustup (cannot list installed Rust targets)\n' >&2
      missing=1
    else
      for name in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
        found=0
        while IFS= read -r line; do
          if [ "$line" = "$name" ]; then found=1; fi
        done <<<"$targets"
        if [ "$found" -eq 0 ]; then
          printf 'MISSING TOOL: %s\n' "$name" >&2
          missing=1
        fi
      done
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    for name in rustfmt clippy; do
      module=fmt
      if [ "$name" = clippy ]; then module=clippy; fi
      if ! cargo "$module" --version >/dev/null 2>&1; then
        printf 'MISSING TOOL: %s\n' "$name" >&2
        missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for name in pytest pip venv; do
      if ! python3 -c "import $name" >/dev/null 2>&1; then
        printf 'MISSING TOOL: Python module %s\n' "$name" >&2
        missing=1
      fi
    done
    if [ "$(python3 -c 'import mpmath; print(mpmath.__version__)' 2>/dev/null)" != 1.3.0 ]; then
      printf 'MISSING TOOL: mpmath (version 1.3.0)\n' >&2
      missing=1
    fi
  fi
  if command -v perl >/dev/null 2>&1 && ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
    printf 'MISSING TOOL: Perl module Test2::V0\n' >&2
    missing=1
  fi
  R_BIN=""
  if command -v Rscript >/dev/null 2>&1; then
    if ! Rscript -e 'library(testthat); library(codetools)' >/dev/null 2>&1 &&
       "$HOME/.local/rlang/bin/Rscript" -e 'library(testthat); library(codetools)' >/dev/null 2>&1; then
      R_BIN="$HOME/.local/rlang/bin/"
    fi
    for name in testthat codetools; do
      if ! "${R_BIN}Rscript" -e "library($name)" >/dev/null 2>&1; then
        printf 'MISSING TOOL: R package %s\n' "$name" >&2
        missing=1
      fi
    done
  fi
  for name in @types/node typescript-eslint eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$name" ]; then
      printf 'MISSING TOOL: Node package %s\n' "$name" >&2
      missing=1
    fi
  done
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);' >/dev/null 2>&1; then
    printf 'MISSING TOOL: PHP extension ffi\n' >&2
    missing=1
  fi
  [ "$missing" -eq 0 ] || exit 1
}
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
require_tools c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 R Rscript ruff rustup staticcheck tsc java javac javadoc jar dotnet pyright maturin x86_64-w64-mingw32-gcc wine gprbuild gprls gnatformat gnatcheck gnatprove fpm gfortran cobc kotlinc php swift swiftc make podchecker gofmt pkg-config bash sh git find sort grep sed awk diff cmp cp mkdir mktemp readlink dirname basename cat tail head tee touch cut ln env tar

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows

step "workflow action pins: no known bad pin, every uses ref is a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm.yml: tag publish only from environment npm, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml: py-v* trigger, publish job with trusted publishing, id-token only in publish"
python3 -I - <<'PY'
import pathlib
import re

def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: {message}")

text = pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
head, _, rest = text.partition("\njobs:\n")
require(rest, "wheels.yml has no jobs")
require(re.search(r"^  push:\n    tags: \['py-v\*'\]\n", head, re.MULTILINE) is not None,
        "wheels.yml must trigger on tags py-v*")
require(re.search(r"^  workflow_dispatch:\n", head, re.MULTILINE) is not None,
        "wheels.yml must keep workflow_dispatch")
require(re.search(r"tags:.*'v\*'|tags:.*\"v\*\"|tags:\s*\n\s*-\s*'?v\*", head) is None,
        "wheels.yml must not trigger on a v* tag")
jobs = {}
for match in re.finditer(r"^  ([A-Za-z0-9_-]+):\n", rest, re.MULTILINE):
    jobs[match.group(1)] = match.start()
names = list(jobs)
bodies = {}
for i, name in enumerate(names):
    end = jobs[names[i + 1]] if i + 1 < len(names) else len(rest)
    bodies[name] = rest[jobs[name]:end]
require("publish" in bodies, "wheels.yml has no publish job")
publish = bodies["publish"]
build_jobs = [name for name in bodies
              if name != "publish" and "name: extra-" not in bodies[name]]
require(build_jobs, "wheels.yml has no build job")
for name in build_jobs:
    require("id-token" not in bodies[name], f"job {name} must not have id-token")
require(publish.count("id-token: write") == 1, "publish must have id-token: write")
require("contents: read" in publish, "publish must have contents: read")
require(re.search(r"needs: \[([^\]]*)\]", publish) and all(
    job in re.search(r"needs: \[([^\]]*)\]", publish).group(1) for job in build_jobs),
    "publish must need every build job")
require("runs-on: ubuntu-24.04" in publish, "publish must run on ubuntu-24.04")
require("startsWith(github.ref, 'refs/tags/py-v')" in publish, "publish must run only on a py-v tag")
require("name: pypi" in publish, "publish must use environment pypi")
require("url: https://pypi.org/p/pyrmathpadic" in publish, "publish environment url must name pyrmathpadic")
require("pattern: wheels-*" in publish and "merge-multiple: true" in publish,
        "publish must download the wheels-* artifacts")
require("python/pyproject.toml" in publish and "GITHUB_REF_NAME" in publish,
        "publish must check the version against the tag")
require("pyrmathpadic-" in publish, "publish must check the wheel names")
require("uses: pypa/gh-action-pypi-publish@" in publish and "packages-dir: dist" in publish,
        "publish must publish with pypa/gh-action-pypi-publish from dist")
print("wheels.yml: publish job and py-v* trigger present")
PY

step "third-party compiled crate licence notices"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import pathlib
import re

def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: {message}")

citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))

def citation_field(name):
    values = re.findall(rf"^{re.escape(name)}: (.+)$", citation, re.MULTILINE)
    require(len(values) == 1, f"CITATION.cff requires one {name}")
    value = values[0]
    return json.loads(value) if value.startswith('"') else value

require(citation_field("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = citation_field("title")
require(isinstance(title, str) and title.strip(), "CITATION.cff title must be nonempty")
require(citation_field("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
for field, value in re.findall(r'^\s*(?:-\s*)?(orcid|doi|date-released)\s*:\s*([^\n]*)$', citation, re.MULTILINE):
    require(value.strip() == '""', f"CITATION.cff {field} must be absent or an empty string")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for field in ("doi", "publication_date"):
    require(zenodo.get(field) == "", f".zenodo.json {field} must be an empty string")
creators = zenodo.get("creators")
require(isinstance(creators, list) and creators, ".zenodo.json requires creators")
for creator in creators:
    require(creator.get("orcid") == "", ".zenodo.json creator orcid must be an empty string")
PY

step "Python package version equals the crate version"
python3 -I - <<'PY'
import pathlib
import tomllib

def version(path, table):
    return tomllib.loads(pathlib.Path(path).read_text(encoding="utf-8"))[table]["version"]

crate = version("Cargo.toml", "package")
python = version("python/pyproject.toml", "project")
if python != crate:
    raise SystemExit(f"gate: ERROR: python/pyproject.toml version {python} differs from Cargo.toml version {crate}")
print(f"version: crate and Python package are {crate}")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import pathlib
import subprocess
import tarfile
import tempfile

def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: {message}")

# Paths outside src/, tests/ and examples/ that a test reads (Cargo.toml, key include).
# A path that ends with "/" allows each path under it.
EXTRA = ()
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000

def allowed(name):
    if name in FILES or name.startswith(FOLDERS):
        return True
    return any(name == extra or (extra.endswith("/") and name.startswith(extra)) for extra in EXTRA)

run = subprocess.run(
    [
        "cargo", "package", "--list", "--allow-dirty", "--offline",
        "--config", f"patch.crates-io.ricemath-core.path='{pathlib.Path.cwd() / 'vendor/generated/num-core'}'",
    ],
    capture_output=True, text=True, check=False,
)
require(run.returncode == 0, f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
names = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for name in names:
    require(allowed(name), f"crates.io package: path {name} is not allowed (Cargo.toml include)")
for name in REQUIRED:
    require(name in names, f"crates.io package: required file {name} is not in the list")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for name in names:
            if pathlib.Path(name).is_file():
                tar.add(name)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
require(size <= LIMIT, f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(names)} files, archive {size} bytes")
PY

step "crates.io package: unpack the .crate file and run its tests with no python3, node or git"
python3 -I - <<'PY'
import glob
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: {message}")

repo = pathlib.Path.cwd()
for old in glob.glob("target/package/ricemath-padic-*.crate"):
    os.remove(old)
built = subprocess.run(
    [
        "cargo", "package", "--no-verify", "--allow-dirty", "--offline",
        "--config", f"patch.crates-io.ricemath-core.path='{repo / 'vendor/generated/num-core'}'",
    ],
    capture_output=True, text=True, check=False,
)
require(built.returncode == 0, f"cargo package failed (exit {built.returncode}): {built.stderr.strip()}")
crates = glob.glob("target/package/ricemath-padic-*.crate")
require(len(crates) == 1, f"expected exactly one .crate file, found {crates}")
work = pathlib.Path(tempfile.mkdtemp(prefix="padic-package-"))
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work, filter="data")
    folders = [d for d in work.iterdir() if d.is_dir()]
    require(len(folders) == 1, "the .crate file has not exactly one folder")
    bin_dir = work / "bin"
    bin_dir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, bin_dir / tool)
    for tool in ("python3", "node", "git"):
        script = bin_dir / tool
        script.write_text(f"#!/bin/sh\necho '{tool} is not available in this test' >&2\nexit 127\n")
        script.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(bin_dir)
    # Tests embed CARGO_MANIFEST_DIR at build time: a binary kept from an earlier unpack points
    # into a deleted folder, so each run builds in a clean target folder.
    shutil.rmtree(repo / "target" / "package-test", ignore_errors=True)
    env["CARGO_TARGET_DIR"] = str(repo / "target" / "package-test")
    env["CARGO_HOME"] = os.environ.get("CARGO_HOME", str(pathlib.Path.home() / ".cargo"))
    env["RUSTUP_HOME"] = os.environ.get("RUSTUP_HOME", str(pathlib.Path.home() / ".rustup"))
    run = subprocess.run(
        [
            "cargo", "test", "--offline", "--config",
            f"patch.crates-io.ricemath-core.path='{repo / 'vendor/generated/num-core'}'",
        ], cwd=folders[0], env=env,
        capture_output=True, text=True, check=False,
    )
    if run.returncode != 0:
        print(run.stdout)
        print(run.stderr, file=sys.stderr)
    require(run.returncode == 0, f"cargo test in the unpacked package failed (exit {run.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package tests: {total} passed")
    require(total > 0, "no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "source register: every public function has its entry and method section (standard-library check)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "user pages: function sections, plain words, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "Python: public names have complete types (pyright --verifytypes, must be 100 percent)"
PYTHONPATH=python pyright --verifytypes pyrmathpadic --ignoreexternal
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1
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
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-padic-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-padic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_padic_capi.a
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_padic_capi -lm -o target/capi/example-shared
awk 'f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print} index($0,"<!-- expected output of capi/examples/example.c -->")==1 {f=1}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example | diff -u target/capi/example.expected -
LD_LIBRARY_PATH=target/release target/capi/example-shared | diff -u target/capi/example.expected -

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi --allow-parallel-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/padic \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "Ada: gate regression tests"
node --test ada/tests/gate.mjs
bash ada/gate.sh

bash fortran/gate.sh

bash cobol/gate.sh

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
for f in $(perl_files); do perlcritic --profile perl/.perlcriticrc "$f"; done
step "Perl: perltidy -st shows no change"
for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball (distcheck, dist, unpack outside the repository, make test)"
tmp_src=$(mktemp -d)
tmp_out=$(mktemp -d)
cp -R perl/. "$tmp_src/"
(cd "$tmp_src" && perl Makefile.PL && make distcheck && make dist)
test -f "$tmp_src/Math-RiceMath-Padic-v0.1.2.tar.gz"
tar -xzf "$tmp_src/Math-RiceMath-Padic-v0.1.2.tar.gz" -C "$tmp_out"
(cd "$tmp_out/Math-RiceMath-Padic-v0.1.2" && perl Makefile.PL && make test)
rm -rf "$tmp_src" "$tmp_out"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-padic-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_padic_wasm.wasm target/wasm/padic.wasm
node wasm/tests/check-types.mjs target/wasm/padic.wasm
cargo run --offline --locked $J --quiet -p ricemath-padic-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/padic.wasm target/wasm/fixture_results.tsv

step "Java: release 22 FFM, exact replay, coverage, errors, threads, loader and user page"
mkdir -p target/java target/java-doc
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/padic/*.java java/src/test/java/com/ricemath/padic/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc java/src/main/java/com/ricemath/padic/*.java
for test in CoverageTest BehaviorTest LoaderTest PageTest PackagingTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.padic.lib="$PWD/target/release/libricemath_padic_capi.so" -cp target/java "com.ricemath.padic.$test"
done
java --enable-native-access=ALL-UNNAMED -Dricemath.padic.lib="$PWD/target/release/libricemath_padic_capi.so" -cp target/java com.ricemath.padic.ReplayTest target/wasm/fixture_results.tsv

step "Java: jar with this platform native library, replay without loader overrides"
node --test java/workflow.test.mjs java/publish.test.mjs
bash java/build-jar.sh target/release target/ricemath-padic.jar
# Keep the replay harness separate: the product classes must come only from the jar.
mkdir -p target/java-replay
javac --release 22 -Xlint:all -Werror -cp target/ricemath-padic.jar -d target/java-replay java/src/test/java/com/ricemath/padic/ReplayTest.java
env -u RICEMATH_PADIC_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp target/ricemath-padic.jar:target/java-replay com.ricemath.padic.ReplayTest target/wasm/fixture_results.tsv

step "C#: offline build, format, header coverage, exact replay, errors, threads, loader and user page"
export DOTNET_CLI_HOME="$PWD/target/dotnet" DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
mkdir -p target/csharp
# csharp/nuget.config clears every package source, so the restore needs no network.
dotnet build csharp/tests/RiceMath.Padic.Tests.csproj -nologo -v q -warnaserror
dotnet format csharp/tests/RiceMath.Padic.Tests.csproj --verify-no-changes --no-restore
RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" \
  dotnet target/csharp/bin/RiceMath.Padic.Tests/Debug/net10.0/RiceMath.Padic.Tests.dll target/wasm/fixture_results.tsv

step "C#: NuGet package with the C library, version of Cargo.toml, replay from the local package"
bash csharp/pack.sh target/release/libricemath_padic_capi.so
cargo_version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
test -s "target/csharp/pkg/RiceMath.Padic.$cargo_version.nupkg"
nuspec=$(unzip -p "target/csharp/pkg/RiceMath.Padic.$cargo_version.nupkg" RiceMath.Padic.nuspec)
for field in "<id>RiceMath.Padic</id>" "<version>$cargo_version</version>" '<license type="expression">MIT OR Apache-2.0</license>' "<readme>README.md</readme>" "<repository type=\"git\" url=\"https://github.com/ricemath/ricemath-padic\"" "<projectUrl>https://ricemath.com"; do
  grep -qF -- "$field" <<<"$nuspec" || { echo "nuspec lacks $field" >&2; exit 1; }
done
! grep -q '<dependency ' <<<"$nuspec"
# The listing goes to a file first: grep -q in a pipe would close it early and unzip would die of SIGPIPE.
unzip -l "target/csharp/pkg/RiceMath.Padic.$cargo_version.nupkg" > target/csharp/pkg/nupkg.listing
grep -q 'runtimes/linux-x64/native/libricemath_padic_capi.so' target/csharp/pkg/nupkg.listing
bash csharp/replay/run.sh target/wasm/fixture_results.tsv
# nuget.yml: publishes nothing (no key, no push, no environment), starts on nuget/** too, uploads nuget-package,
# every action has a full commit id, no workflow of another repository.
! grep -E '^\s*-?\s*uses:' .github/workflows/nuget.yml | grep -vE 'uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+@[0-9a-f]{40}( |$)'
! grep -qE 'uses:\s*ricemath/' .github/workflows/nuget.yml
! grep -qE 'NUGET_API_KEY|dotnet nuget push|environment: nuget|secrets\.' .github/workflows/nuget.yml
grep -qF "branches: ['nuget/**']" .github/workflows/nuget.yml
grep -qF 'name: nuget-package' .github/workflows/nuget.yml
! grep -qF 'refs/tags/v' .github/workflows/nuget.yml

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/padic.wasm > target/wasm/example.actual
awk 'f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print} index($0,"<!-- expected output of wasm/js/example.mjs -->")==1 {f=1}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: README of the npm package (example, sections, links)"
node --test wasm/tests/readme.mjs

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyright --verifytypes reports 100 percent (the py.typed package is complete)"
mkdir -p target/python
PYTHONPATH=python pyright --verifytypes pyrmathpadic --ignoreexternal >target/python/verifytypes.txt 2>&1 || {
  cat target/python/verifytypes.txt
  fail "pyright --verifytypes pyrmathpadic failed"
}
tail -n 3 target/python/verifytypes.txt
grep -q '^Type completeness score: 100%$' target/python/verifytypes.txt || fail "pyright --verifytypes: completeness is below 100 percent"
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-padic-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" RICEMATH_PADIC_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider --ignore=python/tests/test_pyo3_parity.py python/tests
step "Python: pyo3 module pyrmathpadic._native_pyo3 (python/pyo3): fmt, clippy, build, tests under pytest"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" RICEMATH_PADIC_PYO3="$PWD/python/pyo3/target/debug/lib_native_pyo3.so" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests python/tests/test_pyo3_parity.py
step "Python: wheel build, install and replay"
# The wheel is built by maturin (python/pyproject.toml): the pyo3 module and the ctypes layer.
command -v maturin >/dev/null 2>&1 || { echo "MISSING TOOL: maturin" >&2; exit 1; }
  find target/wheels -name 'pyrmathpadic-*.whl' -delete 2>/dev/null || true
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  (cd python && maturin build --quiet --release --locked --offline -o ../target/wheels)
  wheels=$(find target/wheels -name 'pyrmathpadic-0.1.2-cp311-abi3-*.whl')
  [ "$(printf '%s\n' "$wheels" | grep -c .)" -eq 1 ] || fail "expected exactly one abi3 pyrmathpadic wheel, found: $wheels"
  # The listing is read in full first: grep -q in a pipe would close it early and zipfile would die of SIGPIPE.
  wheel_listing=$(python3 -m zipfile -l "$wheels")
  grep -q 'pyrmathpadic/_native_pyo3\.abi3\.so' <<<"$wheel_listing" || fail "the wheel holds no pyo3 module"
  grep -q 'pyrmathpadic/_native\.py' <<<"$wheel_listing" || fail "the wheel holds no ctypes layer"
  python3 -I - "$wheels" <<'PYWHEEL'
import pathlib
import sys
import zipfile

wheel = pathlib.Path(sys.argv[1])
with zipfile.ZipFile(wheel) as archive:
    files = {pathlib.Path(name).name: archive.read(name) for name in archive.namelist()
             if name.endswith(("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"))}
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if files.get(name) != pathlib.Path(name).read_bytes():
        raise SystemExit(f"wheel licence file missing or differs from root: {name}")
print("wheel licence files match the repository root")
PYWHEEL
  # A fresh virtual environment each run; the system site gives pytest only.
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --force-reinstall --no-deps --no-index "$wheels"
  wheel_python="$PWD/target/wheel-venv/bin/python"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_PADIC_LIB PYTHONPATH
    "$wheel_python" -c 'import pathlib, pyrmathpadic; assert "wheel-venv" in pathlib.Path(pyrmathpadic.__file__).parts, pyrmathpadic.__file__; assert pyrmathpadic._COMPILED.__name__ == "pyrmathpadic._native_pyo3", pyrmathpadic._COMPILED'
    # No C library here: the replay can only pass through the pyo3 module.
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_PADIC_RESULTS="$OLDPWD/target/python/fixture_results.tsv" "$wheel_python" -m pytest -q -p no:cacheprovider --rootdir . "$OLDPWD/python/tests/test_replay.py"
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_PADIC_EXPECT_PYO3=1 RICEMATH_PADIC_LIB="$OLDPWD/target/release/libricemath_padic_capi.so" "$wheel_python" -m pytest -q -p no:cacheprovider --rootdir . "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )


step "Python: keep.rs matches the C header, free-threaded feature checks"
python3 -I tools/gen_keep.py --check
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded
step "Python: source package contents, install without a C library, replay"
command -v maturin >/dev/null 2>&1 || { echo "MISSING TOOL: maturin" >&2; exit 1; }
  rm -rf target/sdist-out
  (cd python && maturin sdist --out ../target/sdist-out)
  python3 -I - <<'PY'
import glob
import tarfile

archives = glob.glob("target/sdist-out/*.tar.gz")
if len(archives) != 1:
    raise SystemExit(f"gate: ERROR: expected one source package, found {archives}")
names = tarfile.open(archives[0]).getnames()
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    raise SystemExit(f"gate: ERROR: source package holds built files: {bad}")
for need in ("python/pyo3/src/lib.rs", "python/pyo3/Cargo.lock", "capi/src/lib.rs", "src/lib.rs", "LICENSE-MIT", "LICENSE-APACHE"):
    if not any(n.endswith("/" + need) or n.endswith(need) for n in names):
        raise SystemExit(f"gate: ERROR: source package lacks {need}")
print("source package: contents ok")
PY
  bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv


step "MATLAB: generated files match the C header"
matlab_start=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(find matlab -name '*.m' -exec grep -n -E 'mh:ignore_style|pragma Justify' {} + | grep -v -E 'mh:ignore_style -- [^[:space:]]|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
for tool in mh_style mh_lint mh_metric; do
  # Some released style/lint versions lack --ci; they fail on findings by default.
  if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_SYS=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$MATLAB_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC -I"$MATLAB_SYS" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-padic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_padic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_padic_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-padic-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_PADIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB steps: %s seconds\n' "$((SECONDS - matlab_start))"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
excel_start=$SECONDS
excel_tool() { command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }; }
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if excel_tool node; then node excel/tools/addin.mjs functions-json --check; fi
else echo "No file: excel/tools/addin.mjs is missing"; fi
step "Excel: tsc --strict --noEmit"
if excel_tool tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else fail "MISSING TOOL: Node package @types/node"; fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
find excel -type f \( -name '*.ts' -o -name '*.mjs' -o -name '*.js' \) -exec awk '
  /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line [@A-Za-z0-9_/-]+(, [@A-Za-z0-9_/-]+)* -- [^[:space:]].*$/ {
    printf "%s:%d: eslint-disable requires named rules and -- <reason>\n", FILENAME, FNR; bad=1
  }
  END { if (bad) exit 1 }
' {} +
if excel_tool eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else fail "MISSING TOOL: Node package typescript-eslint"; fi
fi
if excel_tool prettier; then prettier --config excel/package.json --check excel; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if excel_tool node; then node excel/tools/addin.mjs check-manifest; fi
else echo "No file: excel/manifest.xml is missing"; fi
step "Excel: custom functions under Node over the wasm module"
if excel_tool node; then
  if [ -f target/wasm/padic.wasm ]; then
    RICEMATH_PADIC_WASM="$PWD/target/wasm/padic.wasm" RICEMATH_PADIC_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
  else fail "target/wasm/padic.wasm is missing"; fi
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if excel_tool node && excel_tool tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else echo "No file: excel/tools/addin.mjs is missing"; fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"

# Native Excel add-in: required Windows toolchain; no downloads.
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
xll_start=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-padic-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
native_output=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-padic-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$native_output"; exit 1; }
NATIVE=$(printf '%s\n' "$native_output" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_padic_capi.a"
# Keep the GCC runtime in both artifacts so a clean host needs no MinGW DLLs.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_padic.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$(dirname "$($XLL_CC -print-file-name=libmingw32.a)")/include
clang-tidy --config-file=excel-xll/.clang-tidy excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-padic-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_padic.xll target/xll/fixture_results.tsv tests/fixtures
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"

step "R: build the package, run the testthat replay (r/)"
cargo build --offline --locked $J --release -p ricemath-padic-capi
mkdir -p target/rlib
"${R_BIN}R" CMD INSTALL --preclean --no-docs -l "$PWD/target/rlib" r
R_LIBS="$PWD/target/rlib" RICEMATH_PADIC_FIXTURES="$PWD/tests/fixtures/exact.tsv" "${R_BIN}Rscript" -e 'library(testthat); library(ricemathpadic); test_dir("r/tests/testthat", stop_on_failure = TRUE)'

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
