#!/usr/bin/env bash
# Build the Ada AUnit tests in a new, empty folder and run them from ada/.
# Called by tools/gate.sh; run from anywhere. A missing gprbuild or AUnit, a build
# error, or a failed or crashed test makes this script exit non-zero and name the cause.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
fail() { printf 'ada tests: ERROR: %s\n' "$*" >&2; exit 1; }

# Keep the present GPR_PROJECT_PATH and add the default GPR folders that are not in it.
for dir in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
  case ":${GPR_PROJECT_PATH:-}:" in
    *":$dir:"*) ;;
    *) GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$dir" ;;
  esac
done
export GPR_PROJECT_PATH

command -v gprbuild >/dev/null 2>&1 || fail "required tool gprbuild is not installed"
aunit_found=0
IFS=: read -r -a gpr_dirs <<<"$GPR_PROJECT_PATH"
for dir in "${gpr_dirs[@]}"; do
  if [ -f "$dir/aunit.gpr" ]; then aunit_found=1; fi
done
[ "$aunit_found" = 1 ] || fail "required tool AUnit is not installed (no aunit.gpr on GPR_PROJECT_PATH)"

# A new empty folder: gprbuild does not rebuild when only a compiler switch changes.
mkdir -p "$root/target"
obj=$(mktemp -d "$root/target/ada-tests-XXXXXX")
mkdir -p "$obj/bin" "$obj/tests" "$obj/lib"
RICEMATH_ADA_OBJ="$obj" gprbuild -q -j2 -P "$root/ada/tests/ricemath_sky_tests.gpr" \
  || fail "gprbuild failed for ada/tests/ricemath_sky_tests.gpr"

# The fixtures are read from paths relative to ada/.
status=0
(cd "$root/ada" && "$obj/bin/test_main") || status=$?
if [ "$status" != 0 ]; then fail "Ada test program failed with exit status $status"; fi
printf 'Ada tests: all passed\n'
