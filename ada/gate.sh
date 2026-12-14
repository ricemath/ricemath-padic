#!/usr/bin/env bash
# Optional Ada checks. Run from the repository root.
set -euo pipefail
step() { printf "\n== %s\n" "$*"; }
fail() { printf "gate: ERROR: %s\n" "$*" >&2; exit 1; }
export RICEMATH_ADA_OBJ="$PWD/target/ada/obj"
step "Ada: build with warnings as errors, Float and Long_Float (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -q -p -j2 -P ada/ricemath_padic.gpr
else echo "SKIPPED: gprbuild"; fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_padic.gpr
else echo "SKIPPED: gnatformat"; fi
step "Ada: gnatcheck with ada/gnatcheck.rules"
if command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck -q -P ada/ricemath_padic.gpr -rules -from=ada/gnatcheck.rules
else echo "SKIPPED: gnatcheck"; fi
step "Ada: gnatprove level 2 (silver) on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_padic.gpr --level=2 --report=fail -j2
else echo "SKIPPED: gnatprove"; fi
step "Ada: AUnit tests"
if command -v gprbuild >/dev/null 2>&1 && gprls -P ada/tests/ricemath_padic_tests.gpr >/dev/null 2>&1; then
  gprbuild -q -p -j2 -P ada/tests/ricemath_padic_tests.gpr
  mkdir -p target/ada
  "$RICEMATH_ADA_OBJ/tests/test_runner" | tee target/ada/test.out
  grep -q 'Successful Tests' target/ada/test.out || fail "Ada tests did not report"
  if grep -q -E '(Failed Assertions|Unexpected Errors): *[1-9]' target/ada/test.out; then
    fail "Ada tests failed"
  fi
else echo "SKIPPED: aunit"; fi
step "Ada: the build left no file under ada/"
test -z "$(find ada \( -name '*.ali' -o -name '*.o' -o -name obj -o -name gnatprove -o -name '*.out' \) -print)"
