"""Check the packed RiceMath.Sky package: Cargo.toml version, metadata, readme, native files.

Usage: python3 -I csharp/pack-check.py <rid>... (each rid must have its library in the package)
"""
import re
import sys
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = {
    "linux": "libricemath_sky_capi.so",
    "osx": "libricemath_sky_capi.dylib",
    "win": "ricemath_sky_capi.dll",
}


def main(rids: list[str]) -> int:
    """Check the NuGet package for the native library of each runtime identifier."""
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    path = ROOT / "target" / "nupkg" / f"RiceMath.Sky.{version}.nupkg"
    if not path.is_file():
        print(f"pack-check: missing {path}")
        return 1
    errors = []
    with zipfile.ZipFile(path) as package:
        names = package.namelist()
        spec = package.read("RiceMath.Sky.nuspec").decode()
        for field, pattern in {
            "id": r"<id>RiceMath\.Sky</id>",
            "version": rf"<version>{re.escape(version)}</version>",
            "license": r'<license type="expression">MIT OR Apache-2\.0</license>',
            "readme": r"<readme>README\.md</readme>",
            "repository": r'<repository [^>]*url="https://github\.com/ricemath/ricemath-sky"',
            "project url": r"<projectUrl>https://ricemath\.com/?</projectUrl>",
        }.items():
            if not re.search(pattern, spec):
                errors.append(f"nuspec has no {field}")
        if "<dependency " in spec:
            errors.append("nuspec has a package dependency")
        if "README.md" not in names:
            errors.append("README.md is not in the package")
        if "lib/net10.0/RiceMath.Sky.xml" not in names:
            errors.append("XML documentation is not in the package")
        for rid in rids:
            native = f"runtimes/{rid}/native/{FILES[rid.split('-')[0]]}"
            if native not in names:
                errors.append(f"{native} is not in the package")
    for error in errors:
        print(f"pack-check: {error}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
