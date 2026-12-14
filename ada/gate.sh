#!/usr/bin/env bash
# Run from the repository root. The project gate sources this file.
set -euo pipefail

# ADA GATE BEGIN
step "Ada: build with warnings as errors"
export ADA_BUILD_ROOT="$PWD/target/ada"
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_cubic_eos.gpr
else
  echo "SKIPPED: gprbuild"
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --no-project --check ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  echo "SKIPPED: gnatformat"
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  nice -n 10 gnatcheck -P ada/ricemath_cubic_eos.gpr -U -o=target/ada/gnatcheck.out -rules -from=ada/gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi

step "Ada: SPARK silver proof, level 2"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_cubic_eos.gpr -j2 --level=2 --mode=silver \
    --warnings=error --checks-as-errors=on --no-subprojects -U
else
  echo "SKIPPED: gnatprove"
fi

step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1 && command -v gprls >/dev/null 2>&1 && \
    gprls -P ada/tests/ada_tests.gpr >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/tests/ada_tests.gpr
  timeout 60 target/ada/bin/run_tests
else
  echo "SKIPPED: AUnit"
fi
# ADA GATE END
