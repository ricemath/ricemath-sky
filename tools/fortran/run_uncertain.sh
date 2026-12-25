#!/usr/bin/env bash
# Builds the C library, then builds and runs ALL Fortran tests of fortran/test with fpm
# (test_replay, test_uncertain, test_functions). A missing gfortran or fpm fails the step (no SKIPPED).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v gfortran >/dev/null || { echo "gfortran is missing" >&2; exit 1; }
command -v fpm >/dev/null || { echo "fpm is missing" >&2; exit 1; }
cargo build --offline --locked --release -p ricemath-sky-capi
mkdir -p target/fortran
cargo run --offline --locked --quiet -p ricemath-sky-wasm --example fixture_results > target/fortran/fixture_results.tsv
cd fortran
export LIBRARY_PATH="$root/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_SKY_REFERENCE="$root/tests/data/uncertain_reference.tsv"
export RICEMATH_SKY_RESULTS="$root/target/fortran/fixture_results.tsv"
export RICEMATH_FIXTURES="$root/tests/fixtures"
fpm test --profile release --link-flag "-L$root/target/release"
