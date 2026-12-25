#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""The pyrmathsky wheel: pyo3 module in use, ctypes fallback, packaging, workflow and docs."""

import asyncio
import inspect
import os
import re
import sys
import tomllib
import zipfile
from pathlib import Path

import pytest

# The split below keeps one order that both ruff configs accept.
# isort: split
import pyrmathsky as sky

PYTHON = Path(__file__).resolve().parents[1]
REPO = PYTHON.parent
PLATFORMS = [
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
]
ERRORS = ("SkyError", "InvalidInputError", "NoValueError", "NoConvergenceError")
# A child process that blocks pyrmathsky._native_pyo3, imports pyrmathsky and prints what it sees.
BLOCKED_IMPORT = """
import importlib.abc, sys
class Block(importlib.abc.MetaPathFinder):
    def find_spec(self, name, path=None, target=None):
        if name == "pyrmathsky._native_pyo3":
            raise ImportError(name)
sys.meta_path.insert(0, Block())
import pyrmathsky
missing = [n for n in pyrmathsky.__all__ if not hasattr(pyrmathsky, n)]
print(pyrmathsky.BACKEND, "pyrmathsky._native_pyo3" in sys.modules, missing)
"""
# The package namespace, so the test reaches the internal layer helpers by name.
PACKAGE = vars(sky)


async def _blocked_import_output() -> str:
    """Run BLOCKED_IMPORT in a child interpreter (fixed argv, no shell) and return its stdout."""
    child = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        BLOCKED_IMPORT,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await asyncio.wait_for(child.communicate(), timeout=50)
    if child.returncode != 0:
        pytest.fail(f"child exit {child.returncode}: {stderr.decode()}")
    return stdout.decode()


def _check(ok: object, message: str) -> None:
    if not ok:
        pytest.fail(message)


def _wheel() -> Path:
    path = os.environ.get("PYRMATHSKY_WHEEL")
    if not path:
        pytest.skip("PYRMATHSKY_WHEEL is not set; the gate wheel step sets it")
    return Path(path)


def test_installed_wheel_uses_the_compiled_module() -> None:
    """Scenario: installed wheel uses the compiled module."""
    if os.environ.get("PYRMATHSKY_EXPECT_BACKEND") != "pyo3":
        pytest.skip("not the installed wheel; the gate wheel step sets PYRMATHSKY_EXPECT_BACKEND")
    native = sys.modules.get("pyrmathsky._native_pyo3")
    _check(sky.BACKEND == "pyo3", 'sky.BACKEND == "pyo3"')
    _check(native is not None, "native is not None")
    _check(native is PACKAGE["_PYO3"], "native is sky._PYO3")
    _check(
        re.search(r"_native_pyo3\.(abi3\.so|pyd)$", str(native.__file__)),
        're.search(r"_native_pyo3\\.(abi3\\.so|pyd)$", str(native.__fil',
    )
    _check(sky.SkyError is native.SkyError, "sky.SkyError is native.SkyError")


def test_fallback_to_the_ctypes_layer() -> None:
    """Scenario: fallback to the ctypes layer."""
    out = asyncio.run(_blocked_import_output()).strip().split(maxsplit=2)
    _check(out == ["ctypes", "False", "[]"], 'out == ["ctypes", "False", "[]"]')


def test_public_names_match_in_both_layers() -> None:
    """Each public function has the ctypes signature, and the error classes have the same names."""
    for name in sky.__all__:
        public = getattr(sky, name)
        if inspect.isfunction(public):
            ctypes_function = PACKAGE["_backend_function"]("ctypes", name)
            _check(inspect.signature(public) == inspect.signature(ctypes_function), name)
    for name in ERRORS:
        ctypes_error = getattr(PACKAGE["_errors"], name)
        _check(getattr(sky, name).__name__ == ctypes_error.__name__, name)
    _check(
        issubclass(sky.InvalidInputError, (sky.SkyError, ValueError)),
        "issubclass(sky.InvalidInputError, (sky.SkyError, ValueError)",
    )


def test_wheel_holds_both_layers() -> None:
    """Scenario: wheel holds both layers."""
    wheel = _wheel()
    names = zipfile.ZipFile(wheel).namelist()
    _check("-abi3-" in wheel.name, '"-abi3-" in wheel.name')
    _check(
        [n for n in names if re.fullmatch(r"pyrmathsky/_native_pyo3\.(abi3\.so|pyd)", n)],
        '[n for n in names if re.fullmatch(r"pyrmathsky/_native_pyo3\\.(a',
    )
    for name in ("__init__.py", "_native.py", "_errors.py", "_events.py", "_positions.py"):
        _check(f"pyrmathsky/{name}" in names, name)
    _check(
        [n for n in names if re.fullmatch(r"pyrmathsky/_lib/\w*ricemath_sky_capi\.\w+", n)],
        '[n for n in names if re.fullmatch(r"pyrmathsky/_lib/\\w*ricemath',
    )


def test_pyproject_builds_with_maturin() -> None:
    """Scenario: pyproject builds with maturin."""
    data = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))
    _check(
        data["build-system"]["build-backend"] == "maturin",
        'data["build-system"]["build-backend"] == "maturin"',
    )
    maturin = data["tool"]["maturin"]
    _check(maturin["bindings"] == "pyo3", 'maturin["bindings"] == "pyo3"')
    _check(
        maturin["module-name"] == "pyrmathsky._native_pyo3",
        'maturin["module-name"] == "pyrmathsky._native_pyo3"',
    )
    cargo = (PYTHON / maturin["manifest-path"]).read_text(encoding="utf-8")
    _check('abi3 = ["pyo3/abi3-py311"]' in cargo, "abi3 feature turns on pyo3/abi3-py311")
    _check('default = ["abi3"]' in cargo, "abi3 is a default feature")


def test_wheel_workflow_has_no_publish_step_and_no_secret() -> None:
    """Scenario: wheel workflow has no publish step and no secret."""
    text = (REPO / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    _check("maturin build --release --locked" in text, '"maturin build --release --locked" in text')
    _check("cibuildwheel" not in text, '"cibuildwheel" not in text')
    _check(
        re.findall(r"\{\s*name: ([\w-]+),", text) == PLATFORMS,
        're.findall(r"\\(\\s*name: ([\\w-]+),", text) == PLATFORMS',
    )
    _check("secrets." not in text, '"secrets." not in text')
    for word in ("twine", "maturin upload"):
        _check(not re.search(rf"^\s*(-\s*)?(uses|run|command):.*{word}", text, re.MULTILINE), word)
    # The only upload is the publish job: PyPI trusted publishing, pinned, id-token only there.
    _check("\njobs:\n" in text, '"\\njobs:\\n" in text')
    build, publish = text.split("\n  publish:\n", 1)
    _check("pypa/gh-action-pypi-publish@" not in build, "upload action only in publish job")
    _check(
        re.search(
            r"^\s*-?\s*uses: pypa/gh-action-pypi-publish@[0-9a-f]{40} # v",
            publish,
            re.MULTILINE,
        ),
        "publish job uses pinned pypa/gh-action-pypi-publish",
    )
    _check("id-token" not in build, "no id-token outside publish job")
    _check("id-token: write" in publish, "publish job has id-token: write")


def test_docs_name_the_compiled_module() -> None:
    """Scenario: docs name the compiled module."""
    text = (REPO / "docs" / "python.md").read_text(encoding="utf-8")
    _check(
        "The wheel uses the compiled pyo3 module `pyrmathsky._native_pyo3`" in text,
        '"The wheel uses the compiled pyo3 module `pyrmathsky._native_py',
    )
    _check(
        re.search(r"^## ctypes vs pyo3 call overhead$", text, re.MULTILINE),
        're.search(r"^## ctypes vs pyo3 call overhead$", text, re.MUL',
    )
