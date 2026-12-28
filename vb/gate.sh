#!/usr/bin/env bash
# Gate of the Visual Basic package: build the C library, build the example and the test program
# with no package source and with warnings as errors, run both, and compare the page example.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."

cargo build --release --offline --locked -p ricemath-sky-capi
lib="$PWD/target/release/libricemath_sky_capi.so"
test -f "$lib"

rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
nosrc="$PWD/target/vb/nosrc"
for project in vb/example/Example.vbproj vb/tests/RiceMath.Sky.Vb.Tests.vbproj; do
  dotnet restore "$project" -nologo -v q -p:RestoreSources="$nosrc"
  dotnet build "$project" -c Release -nologo -v q --no-restore -warnaserror
done

export RICEMATH_SKY_LIB="$lib"
dotnet target/vb/bin/RiceMath.Sky.Vb.Tests/Release/net10.0/RiceMath.Sky.Vb.Tests.dll

dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example.out
python3 -I - vb/README.md vb/example/Program.vb target/vb/example.out <<'PY'
import re
import sys

page, source, out = (open(p, encoding="utf-8").read() for p in sys.argv[1:4])
example = page.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", example, re.S)
shown = re.search(r"Output:\n\n```text\n(.*?)```", example, re.S)
if not code or not shown:
    sys.exit("vb/gate.sh: the page has no example or no output")
if code.group(1).strip() != source.strip():
    sys.exit("vb/gate.sh: the example on the page differs from vb/example/Program.vb")
if shown.group(1) != out:
    sys.exit("vb/gate.sh: the output on the page differs from the output of the example:\n" + out)
print("vb: page example and output match")
PY
echo "vb gate: ok"
