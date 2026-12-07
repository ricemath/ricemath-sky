#!/usr/bin/env bash
# Builds the WebAssembly module and puts it and the licence files into wasm/js/ for npm pack.
# The copied files are git-ignored; a built .wasm is never committed.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build ${CARGO_OFFLINE:+--offline} --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_sky_wasm.wasm" wasm/js/sky.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/sky.wasm $(wc -c < wasm/js/sky.wasm) bytes, licence files copied"
