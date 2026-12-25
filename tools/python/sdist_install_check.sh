#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Install the pyrmathsky source package in a new virtual environment with no built C library,
# then run the replay test on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
[ "$#" = 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo="$(cd "$(dirname "$0")/../.." && pwd)"
folder="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
archives=("$folder"/*.tar.gz)
[ "${#archives[@]}" = 1 ] && [ -f "${archives[0]}" ] || { echo "expected one .tar.gz in $folder" >&2; exit 1; }
archive="${archives[0]}"
work="$(mktemp -d)"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_SKY_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/unpacked"
  tar -xzf "$archive" -C "$work/unpacked"
  top=("$work/unpacked"/*/)
  (cd "${top[0]}" && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$work/wheels" pyrmathsky
fi
mkdir "$work/run"
cd "$work/run"
site="$("$py" -c 'import importlib.util, pathlib; print(pathlib.Path(importlib.util.find_spec("pyrmathsky").origin).parent)')"
case "$site" in "$work"/venv/*) ;; *) echo "pyrmathsky is not installed in the new environment: $site" >&2; exit 1 ;; esac
if [ -e "$site/_lib" ]; then echo "the install holds _lib/: $site/_lib" >&2; exit 1; fi
"$py" -I - "$site" <<'PY'
import importlib.util
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(sys.argv[1]).parent))
module = importlib.util.find_spec("pyrmathsky._native_pyo3").origin
from pyrmathsky import _native

loaded = getattr(_native.LIB, "_name", None)
if loaded != module:
    sys.exit(f"the ctypes layer loaded {loaded!r}, not the module file {module!r}")
PY
RICEMATH_SKY_RESULTS="$results" PYRMATHSKY_EXPECT_BACKEND=pyo3 PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
echo "sdist install check passed"
