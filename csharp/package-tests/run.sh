#!/usr/bin/env bash
# Replay the C# tests against the packed package. Run from the repository root.
# Needs target/nupkg/RiceMath.Sky.<version>.nupkg (dotnet pack). No other package source, no library variable.
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
project=csharp/package-tests/RiceMath.Sky.PackageTests.csproj
test -s "target/nupkg/RiceMath.Sky.$version.nupkg"
rm -rf target/csharp/packages
dotnet restore "$project" -nologo -v q -p:SkyVersion="$version" \
  -p:RestoreSources="$PWD/target/nupkg" -p:RestorePackagesPath="$PWD/target/csharp/packages"
dotnet build "$project" -nologo -v q --no-restore -warnaserror -p:SkyVersion="$version"
unset RICEMATH_SKY_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH
dotnet target/csharp/bin/RiceMath.Sky.PackageTests/Debug/net10.0/RiceMath.Sky.PackageTests.dll
