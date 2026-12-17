#!/usr/bin/env bash
# Build and run the COBOL tests and the example. Run from the repository root after
# cargo build --release -p ricemath-sky-capi.
set -euo pipefail
command -v cobc >/dev/null 2>&1 || { echo "required tool cobc is not installed" >&2; exit 1; }
version=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\..*/\1/p')
[ "${version:-0}" -ge 3 ] || { echo "cobc must be GnuCOBOL 3 or later" >&2; exit 1; }
out=target/cobol
mkdir -p "$out"
lib=target/release/libricemath_sky_capi.a
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -c cobol/tests/support.c -o "$out/support.o"
cobc -x -free -fstatic-call -I cobol/copy -o "$out/rmsky-test" cobol/tests/rmsky_test.cob cobol/tests/callbacks.cob "$out/support.o" "$lib" -ldl -lpthread -lm
"$out/rmsky-test"
if [ -f cobol/examples/example.cob ]; then
  cobc -x -free -fstatic-call -I cobol/copy -o "$out/example" cobol/examples/example.cob "$lib" -ldl -lpthread -lm
  "$out/example" > "$out/example.out"
  awk '/^<!-- expected output of cobol\/examples\/example.cob -->$/ { marker = 1; next }
       marker && /^```/ { if (block) exit; block = 1; next }
       block { print }' cobol/README.md > "$out/example.expected"
  diff -u "$out/example.expected" "$out/example.out"
fi
