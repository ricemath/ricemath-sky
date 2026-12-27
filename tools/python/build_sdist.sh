#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Build the pyrmathsky source package into OUT_FOLDER. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE
# from the root crate and stops when python/ has copies of them. This script moves any such copies out of
# python/ for the build and puts them back on exit, also after a failure.
# Usage: tools/python/build_sdist.sh OUT_FOLDER
set -euo pipefail
[ "$#" = 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
repo="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
stash="$(mktemp -d)"
names=(LICENSE-MIT LICENSE-APACHE NOTICE)
restore() {
  for n in "${names[@]}"; do
    if [ -e "$stash/$n" ]; then mv -f "$stash/$n" "$repo/python/$n"; fi
  done
  rmdir "$stash" 2>/dev/null || true
}
trap restore EXIT
for n in "${names[@]}"; do
  if [ -e "$repo/python/$n" ]; then mv "$repo/python/$n" "$stash/$n"; fi
done
# MATURIN may hold a command with arguments, such as "python -m maturin".
read -r -a tool <<< "${MATURIN:-maturin}"
(cd "$repo/python" && "${tool[@]}" sdist --out "$out")
