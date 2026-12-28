#!/usr/bin/env bash
# Gate of the Swift package: generated files, build, tests, example and page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

root=$PWD
flags=(--package-path swift --scratch-path "$root/target/swift"
  -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$root/target/release" -Xlinker -rpath -Xlinker "$root/target/release")

echo "Swift: generated files are current"
python3 -I tools/gen_swift.py --check

echo "Swift: C library"
nice -n 10 cargo build --release --offline --locked -p ricemath-sky-capi
test -f target/release/libricemath_sky_capi.so

echo "Swift: replay data from the C reference program"
mkdir -p target/swift
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/swift/reference
target/swift/reference > target/swift/replay.tsv
test -s target/swift/replay.tsv

echo "Swift: swift test"
out=$(RICEMATH_SKY_REPLAY="$root/target/swift/replay.tsv" nice -n 10 swift test "${flags[@]}" 2>&1) || {
  printf '%s\n' "$out"
  echo "Swift: swift test failed" >&2
  exit 1
}
printf '%s\n' "$out"
count=$(printf '%s\n' "$out" | sed -n 's/^.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*$/\1/p' | tail -n 1)
if [ -z "$count" ] || [ "$count" -eq 0 ]; then
  echo "Swift: no XCTest test was executed" >&2
  exit 1
fi
if printf '%s\n' "$out" | grep -Eqi 'skipped|warning:'; then
  echo "Swift: a test was skipped or the build gave a warning" >&2
  exit 1
fi
echo "Swift: $count XCTest tests executed"

echo "Swift: example of the page"
nice -n 10 swift build "${flags[@]}" --product RiceMathSkyExample
python3 -I - "$root" <<'PY'
import pathlib
import re
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
page = (root / "swift/README.md").read_text(encoding="utf-8")
section = page.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", section, re.DOTALL)
want = re.search(r"```text\n(.*?)```", section, re.DOTALL)
if code is None or want is None:
    sys.exit("Swift: the page has no example or no output block")
source = (root / "swift/Sources/RiceMathSkyExample/main.swift").read_text(encoding="utf-8")
if source != code.group(1):
    sys.exit("Swift: the example of the page differs from RiceMathSkyExample/main.swift")
run = subprocess.run(
    [str(root / "target/swift/debug/RiceMathSkyExample")],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0 or run.stdout != want.group(1):
    sys.exit("Swift: the output of the example differs from the page:\n" + run.stdout + run.stderr)
print("Swift: the example runs and its output equals the page")
PY
echo "Swift: gate done"
