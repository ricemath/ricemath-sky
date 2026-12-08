# Copyright (c) 2026 Kevin J. Rice
"""Build the pyrmathsky platform wheel with the ricemath-sky C library inside."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE")


def library_name() -> str:
    """Return the shared C library file name for this platform."""
    if sys.platform == "win32":
        return "ricemath_sky_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_sky_capi.dylib"
    return "libricemath_sky_capi.so"


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of pyrmathsky/_lib/."""

    def run(self) -> None:
        """Run cargo in the repository root, then copy the shared library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmathsky wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        flags = ["--release", "--locked", "--manifest-path", manifest]
        self.spawn([cargo, "build", *flags, "-p", "ricemath-sky-capi"])
        triple = os.environ.get("CARGO_BUILD_TARGET", "")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        library = release / library_name()
        if not library.is_file():
            message = f"cargo did not produce {library}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmathsky" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / library.name)


class PlatformDistribution(Distribution):
    """Mark the wheel as platform specific: py3-none-<platform>, never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part, the bundled C library."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use py3 and none for Python and ABI."""
        return ("py3", "none", super().get_tag()[2])


for _name in LICENCES:
    if (ROOT / _name).is_file():
        shutil.copy2(ROOT / _name, HERE / _name)

setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    # Keep the build copy of pyrmathsky out of python/: a second pyrmathsky tree there
    # makes linters that scan python/ see a duplicate module.
    options={"build": {"build_base": str(ROOT / "target" / "python-build")}},
)
