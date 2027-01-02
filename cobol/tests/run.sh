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
# The functions constellation_at, constellation_at_b1875 and local_solar_eclipse against the reference files.
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -c cobol/tests/rows.c -o "$out/rows.o"
cobc -x -free -fstatic-call -I cobol/copy -o "$out/functions-test" cobol/tests/functions_test.cob "$out/rows.o" "$out/support.o" "$lib" -ldl -lpthread -lm
"$out/functions-test" | tee "$out/functions-test.out"
grep -q "functions: all checks passed" "$out/functions-test.out"
# The batch calls: the bits equal the scalar calls for lengths 0, 1, 64 and 65, and one invalid element.
cobc -x -free -fstatic-call -I cobol/copy -o "$out/batch-test" cobol/tests/batch_test.cob "$lib" -ldl -lpthread -lm
"$out/batch-test" | tee "$out/batch-test.out"
grep -q "batch: all checks passed" "$out/batch-test.out"
# The -U programs (numbers with an uncertainty): the generated source is current, then the tests and the example.
python3 -I tools/gen_cobol_u.py >/dev/null
git diff --exit-code -- cobol/src/rmsky-u.cob >/dev/null || { echo "cobol/src/rmsky-u.cob is not current: run tools/gen_cobol_u.py" >&2; exit 1; }
usrc="cobol/src/rmsky-u.cob cobol/src/rmsky-u-finish.cob"
cobc -x -free -fstatic-call -I cobol/copy -o "$out/uncertain-test" cobol/tests/uncertain_test.cob $usrc "$out/support.o" "$lib" -ldl -lpthread -lm
"$out/uncertain-test" tests/data/uncertain_reference.tsv | tee "$out/uncertain-test.out"
grep -q "all checks passed" "$out/uncertain-test.out"
cobc -x -free -fstatic-call -I cobol/copy -o "$out/uncertain-example" cobol/examples/uncertain.cob $usrc "$lib" -ldl -lpthread -lm
"$out/uncertain-example" > "$out/uncertain-example.out"
awk '/^<!-- expected output of cobol\/examples\/uncertain.cob -->$/ { marker = 1; next }
     marker && /^```/ { if (block) exit; block = 1; next }
     block { print }' cobol/README.md > "$out/uncertain-example.expected"
diff -u "$out/uncertain-example.expected" "$out/uncertain-example.out"
# Coverage: each in-scope propagate call has a -U program.
for f in $(grep -o 'rm_sky_[a-z0-9_]*_propagate(' capi/include/ricemath_sky_uncertain.h | sed 's/rm_sky_//;s/_propagate(//' | sort -u); do
  grep -q "rm_sky_${f}_propagate\" using" cobol/src/rmsky-u.cob || { echo "no -U program for $f" >&2; exit 1; }
done
