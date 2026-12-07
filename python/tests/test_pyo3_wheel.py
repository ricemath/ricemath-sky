# Copyright (c) 2026 Kevin J. Rice
"""The pyrmsky wheel: compiled pyo3 module in use, ctypes fallback, packaging, workflow and docs."""

import inspect
import os
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

import pytest

import pyrmsky as sky

PYTHON = Path(__file__).resolve().parents[1]
REPO = PYTHON.parent
PLATFORMS = ["linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-arm64", "windows-amd64"]
ERRORS = ("SkyError", "InvalidInputError", "NoValueError", "NoConvergenceError")
# A child process that blocks pyrmsky._native_pyo3, imports pyrmsky and prints what it sees.
BLOCKED_IMPORT = """
import importlib.abc, sys
class Block(importlib.abc.MetaPathFinder):
    def find_spec(self, name, path=None, target=None):
        if name == "pyrmsky._native_pyo3":
            raise ImportError(name)
sys.meta_path.insert(0, Block())
import pyrmsky
missing = [n for n in pyrmsky.__all__ if not hasattr(pyrmsky, n)]
print(pyrmsky.BACKEND, "pyrmsky._native_pyo3" in sys.modules, missing)
"""


def _wheel() -> Path:
    path = os.environ.get("PYRMSKY_WHEEL")
    if not path:
        pytest.skip("PYRMSKY_WHEEL is not set; the gate wheel step sets it")
    return Path(path)


def test_installed_wheel_uses_the_compiled_module() -> None:
    """Scenario: installed wheel uses the compiled module."""
    if os.environ.get("PYRMSKY_EXPECT_BACKEND") != "pyo3":
        pytest.skip("not the installed wheel; the gate wheel step sets PYRMSKY_EXPECT_BACKEND")
    native = sys.modules.get("pyrmsky._native_pyo3")
    assert sky.BACKEND == "pyo3"
    assert native is not None
    assert native is sky._PYO3  # noqa: SLF001 - the module in use
    assert re.search(r"_native_pyo3\.(abi3\.so|pyd)$", str(native.__file__))
    assert sky.SkyError is native.SkyError


def test_fallback_to_the_ctypes_layer() -> None:
    """Scenario: fallback to the ctypes layer."""
    out = subprocess.run(  # noqa: S603 - this interpreter with a fixed script
        [sys.executable, "-c", BLOCKED_IMPORT],
        capture_output=True,
        check=True,
        text=True,
        timeout=50,
    ).stdout.split(maxsplit=2)
    assert out == ["ctypes", "False", "[]"]


def test_public_names_match_in_both_layers() -> None:
    """Each public function has the ctypes signature, and the error classes have the same names."""
    for name in sky.__all__:
        public = getattr(sky, name)
        if inspect.isfunction(public):
            ctypes_function = sky._backend_function("ctypes", name)  # noqa: SLF001
            assert inspect.signature(public) == inspect.signature(ctypes_function), name
    for name in ERRORS:
        assert getattr(sky, name).__name__ == getattr(sky._errors, name).__name__  # noqa: SLF001
    assert issubclass(sky.InvalidInputError, (sky.SkyError, ValueError))


def test_wheel_holds_both_layers() -> None:
    """Scenario: wheel holds both layers."""
    wheel = _wheel()
    names = zipfile.ZipFile(wheel).namelist()
    assert "-abi3-" in wheel.name
    assert [n for n in names if re.fullmatch(r"pyrmsky/_native_pyo3\.(abi3\.so|pyd)", n)]
    for name in ("__init__.py", "_native.py", "_errors.py", "_events.py", "_positions.py"):
        assert f"pyrmsky/{name}" in names, name
    assert [n for n in names if re.fullmatch(r"pyrmsky/_lib/\w*ricemath_sky_capi\.\w+", n)]


def test_pyproject_builds_with_maturin() -> None:
    """Scenario: pyproject builds with maturin."""
    data = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmsky._native_pyo3"
    assert "pyo3/abi3-py311" in maturin["features"]
    cargo = (PYTHON / maturin["manifest-path"]).read_text(encoding="utf-8")
    assert '"abi3-py311"' in cargo


def test_wheel_workflow_has_no_publish_step_and_no_secret() -> None:
    """Scenario: wheel workflow has no publish step and no secret."""
    text = (REPO / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert "PyO3/maturin-action@" in text
    assert "cibuildwheel" not in text
    assert re.findall(r"\{name: ([\w-]+),", text) == PLATFORMS
    assert "secrets." not in text
    for word in ("publish", "twine", "pypi-publish", "maturin upload"):
        assert not re.search(rf"^\s*(-\s*)?(uses|run|command):.*{word}", text, re.MULTILINE), word


def test_docs_name_the_compiled_module() -> None:
    """Scenario: docs name the compiled module."""
    text = (REPO / "docs" / "python.md").read_text(encoding="utf-8")
    assert "The wheel uses the compiled pyo3 module `pyrmsky._native_pyo3`" in text
    assert re.search(r"^## ctypes vs pyo3 call overhead$", text, re.MULTILINE)
