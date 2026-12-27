#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Copy LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root into python/ before `maturin build`.
# maturin takes these files from python/ for the wheel and gives no error when one is missing, so this
# script stops when a root file is missing. Run it from the repository root (it finds the root itself).
# Usage: tools/python/stage_licences.sh
set -euo pipefail
[ "$#" = 0 ] || { echo "usage: $0" >&2; exit 2; }
repo="$(cd "$(dirname "$0")/../.." && pwd)"
for n in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "$repo/$n" ] || { echo "stage_licences: ERROR: $n is missing in the repository root" >&2; exit 1; }
done
for n in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$repo/$n" "$repo/python/$n"
done
