#!/usr/bin/env bash
# Builds the C library, then builds and runs the Fortran tests with fpm. A missing gfortran or fpm
# fails the step (a missing tool is an error).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
command -v gfortran >/dev/null || { echo "gfortran is missing" >&2; exit 1; }
command -v fpm >/dev/null || { echo "fpm is missing" >&2; exit 1; }
cargo build --offline --locked --release -p ricemath-sky-capi
cd fortran
export LD_LIBRARY_PATH="$root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_SKY_REFERENCE="$root/tests/data/uncertain_reference.tsv"
fpm test --link-flag "-L$root/target/release" test_uncertain
