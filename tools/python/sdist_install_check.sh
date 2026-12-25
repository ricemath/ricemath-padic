#!/usr/bin/env bash
# Copyright 2026 Kevin J. Rice
# Install the Python source package into a new virtual environment with no built C library, check
# that the ctypes layer loads the pyo3 module file, and run the replay test on that install.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
fail() { printf 'sdist_install_check: ERROR: %s\n' "$*" >&2; exit 1; }
[ "$#" -eq 2 ] || fail "usage: sdist_install_check.sh <folder with the .tar.gz> <results file>"
repo=$(cd "${0%/*}/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -s "$results" ] || fail "results file $2 is missing or empty"
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || fail "expected one .tar.gz in $sdist_dir"
archive=${archives[0]}
unset RICEMATH_PADIC_LIB PYTHONPATH
work=$(mktemp -d)
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
vpy="$work/venv/bin/python"
[ -x "$vpy" ] || vpy="$work/venv/Scripts/python.exe"
if "$vpy" -c 'import maturin' >/dev/null 2>&1; then
  "$vpy" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is a program here, not a Python module: build the wheel from the unpacked archive.
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "$archive" "$work/src"
  (cd "$work"/src/*/ && maturin build --quiet --release --offline --out "$work/wheelhouse")
  "$vpy" -m pip install --quiet --no-deps --no-index "$work"/wheelhouse/*.whl
fi
site=$("$vpy" -c 'import pathlib, pyrmathpadic; print(pathlib.Path(pyrmathpadic.__file__).resolve().parent)' 2>&1 \
  || true)
case "$site" in "$work"/*) ;; *) fail "pyrmathpadic does not load from the new environment: $site" ;; esac
[ ! -e "$site/_lib" ] || fail "the install holds _lib/: $site/_lib"
mkdir -p "$work/run"
cd "$work/run"
"$vpy" -c '
import importlib.util, pyrmathpadic
from pyrmathpadic import _native
origin = importlib.util.find_spec("pyrmathpadic._native_pyo3").origin
assert _native.LIB._name == origin, (_native.LIB._name, origin)
assert pyrmathpadic._COMPILED is not None
print("ctypes layer loaded", origin)
'
PYTHONDONTWRITEBYTECODE=1 RICEMATH_PADIC_RESULTS="$results" "$vpy" -m pytest -q -p no:cacheprovider --rootdir . "$repo/python/tests/test_replay.py"
printf 'sdist_install_check: OK\n'
