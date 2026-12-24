#!/usr/bin/env bash
# Install the R package into target/rlib and run its testthat tests. Run from the repository root.
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
lib="$PWD/target/rlib"
mkdir -p "$lib"
R CMD INSTALL --no-docs -l "$lib" r
R_LIBS="$lib" RICEMATH_PADIC_FIXTURES="$PWD/tests/fixtures/exact.tsv" RICEMATH_PADIC_DATA="$PWD/tests/data" \
  Rscript -e 'library(testthat); library(ricemathpadic); test_dir("r/tests/testthat", stop_on_failure = TRUE)'
