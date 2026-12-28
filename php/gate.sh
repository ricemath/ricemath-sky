#!/usr/bin/env bash
# Gate of the PHP package: generator check, build, syntax check, tests and the example of the page.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo 'PHP: extension_loaded("ffi") is false' >&2; exit 1; }

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-sky-capi
lib="$PWD/target/release/libricemath_sky_capi.so"
test -f "$lib"

# The replay data: the same program that the Java step uses, built and run here.
mkdir -p target/php
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/php/reference
target/php/reference > target/php/replay.tsv
test -s target/php/replay.tsv

for file in php/src/*.php php/tests/*.php; do php -l "$file" >/dev/null; done

run() { RICEMATH_SKY_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 "$@"; }
run php/tests/coverage.php
run php/tests/errors.php
run php/tests/loader.php
run php/tests/replay.php target/php/replay.tsv
run php/tests/page.php target/php
echo "PHP package tests passed"
