#!/usr/bin/env bash
# Optional Ada checks. Run from the repository root.
set -euo pipefail
step() { printf "\n== %s\n" "$*"; }
fail() { printf "gate: ERROR: %s\n" "$*" >&2; exit 1; }
export RICEMATH_ADA_OBJ="$PWD/target/ada/obj"
export RICEMATH_PADIC_BUILD=development
step "Ada: build with warnings as errors, Float and Long_Float (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -q -p -j2 -P ada/ricemath_padic.gpr
  step "Ada: a user program without compiler switches builds and runs"
  RICEMATH_PADIC_BUILD=release RICEMATH_ADA_OBJ="$PWD/target/ada/user" \
    gprbuild -q -p -j2 -P ada/tests/consumer/consumer.gpr
  "$PWD/target/ada/user/consumer/consumer_main"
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
  gnatprove -P ada/ricemath_padic.gpr --level=2 --checks-as-errors=on --report=fail -j2
else echo "SKIPPED: gnatprove"; fi
step "Ada: AUnit tests"
aunit_found() {
  mkdir -p target/ada/probe
  printf 'with "aunit";\nproject Probe is\n   for Source_Files use ();\nend Probe;\n' > target/ada/probe/probe.gpr
  # gprls also fails for an AUnit that is not built yet; gprbuild builds it. Skip only when there is no AUnit.
  case "$(gprls -P target/ada/probe/probe.gpr 2>&1)" in
    *'project file "aunit" not found'*) return 1 ;;
  esac
}
if command -v gprbuild >/dev/null 2>&1 && aunit_found; then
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
