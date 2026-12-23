#!/usr/bin/env bash
# Build the C# test program and run it against the C library in target/release.
# Run from the repository root after: cargo build --release --manifest-path capi/Cargo.toml
set -euo pipefail
cd "$(dirname "$0")/.."
dotnet build csharp/tests/RiceMath.Sky.Tests.csproj -nologo -v q --no-restore -warnaserror
export RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so"
dotnet target/csharp/bin/RiceMath.Sky.Tests/Debug/net10.0/RiceMath.Sky.Tests.dll
