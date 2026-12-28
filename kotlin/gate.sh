#!/usr/bin/env bash
# Gate of the Kotlin package: build, test and run the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "kotlin gate: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "kotlin gate: java is not installed" >&2; exit 1; }
kotlinc_real=$(readlink -f "$(command -v kotlinc)")
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "kotlin gate: kotlin-stdlib.jar is not in $(dirname "$kotlinc_real")/../lib" >&2; exit 1; }
stdlib=$(readlink -f "$stdlib")

python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-sky-capi

out=target/kotlin
mkdir -p "$out/java" "$out/classes" "$out/test"
# The replay data: the C reference program of the Java step, built here from the same source.
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c \
  target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o "$out/reference"
javac -J-XX:-UsePerfData --release 22 -d "$out/java" java/src/main/java/com/ricemath/sky/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/sky/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/classes:$out/java" -d "$out/test" \
  kotlin/src/test/kotlin/TestMain.kt

export KOTLINC="$kotlinc_real"
for test in coverage replay errors page; do
  java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
    -Dricemath.sky.lib="$PWD/target/release/libricemath_sky_capi.so" \
    -cp "$out/test:$out/classes:$out/java:$stdlib" com.ricemath.sky.kotlin.TestMainKt "$test"
done
echo "kotlin gate: passed"
