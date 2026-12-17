#!/usr/bin/env bash
# Install the R package into target/r/lib and run its testthat tests.
# Needs target/release/libricemath_sky_capi.so (cargo build --release -p ricemath-sky-capi) and,
# for the fixture replay, RICEMATH_SKY_RESULTS (the output of the fixture_results example).
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root="$(cd "$(dirname "$0")/../.." && pwd)"
lib="$root/target/r/lib"
mkdir -p "$lib"
export RICEMATH_SKY_LIB_DIR="$root/target/release"
export RICEMATH_SKY_INCLUDE_DIR="$root/capi/include"
R CMD INSTALL --no-docs -l "$lib" "$root/r"
export R_LIBS="$lib" RICEMATH_SKY_ROOT="$root"
Rscript -e 'library(testthat); library(ricemathsky); res <- as.data.frame(test_dir(file.path(Sys.getenv("RICEMATH_SKY_ROOT"), "r/tests/testthat"), reporter = "summary", stop_on_failure = FALSE)); if (sum(res$failed) > 0 || any(res$error)) quit(status = 1)'
