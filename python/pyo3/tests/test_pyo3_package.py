# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 package python/pyo3: manifest, build and exception classes."""

import importlib
import json
import shutil
import subprocess
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[3]
CRATE = ROOT / "python" / "pyo3"
CLASS_NAMES = ("SkyError", "InvalidInputError", "NoValueError", "NoConvergenceError")
FIELDS = ("code", "kind", "kind_name", "position", "field", "reason")


def _native() -> object:
    return importlib.import_module("pyrmsky._native_pyo3")


def _errors() -> object:
    return importlib.import_module("pyrmsky._errors")


def test_pyo3_crate_is_outside_the_root_workspace() -> None:
    """Scenario: pyo3 crate is outside the root workspace."""
    cargo = shutil.which("cargo")
    assert cargo is not None
    out = subprocess.run(  # noqa: S603
        [cargo, "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
    ).stdout
    meta = json.loads(out)
    names = {p["name"] for p in meta["packages"]}
    assert "pyrmsky-pyo3" not in names
    assert all("python/pyo3" not in m for m in meta["workspace_members"])
    assert (CRATE / "Cargo.lock").is_file()


def test_pyo3_manifest_is_pinned_and_linted() -> None:
    """Scenario: pyo3 manifest is pinned and linted."""
    crate = tomllib.loads((CRATE / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert crate["lib"]["crate-type"] == ["cdylib"]
    pyo3 = crate["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert pyo3["version"].count(".") == 2  # noqa: PLR2004
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    deps = set(crate["dependencies"]) | set(crate.get("dev-dependencies", {}))
    assert not any("numpy" in d for d in deps)
    assert crate["lints"] == root["workspace"]["lints"]
    assert "#![forbid(unsafe_code)]" in (CRATE / "src" / "lib.rs").read_text(encoding="utf-8")


def test_compiled_module_imports() -> None:
    """Scenario: compiled module imports."""
    native = _native()
    assert native.__name__ == "pyrmsky._native_pyo3"
    name = Path(native.__file__).name
    assert name.endswith((".abi3.so", ".pyd")), name


def test_error_classes_match_the_ctypes_layer() -> None:
    """Scenario: error classes match the ctypes layer."""
    native, errors = _native(), _errors()
    status_of = {cls.__name__: s for s, cls in errors._KINDS.items()}  # noqa: SLF001
    for name in CLASS_NAMES:
        ours, theirs = getattr(native, name), getattr(errors, name)
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert getattr(ours, "status", None) == status_of.get(name)
    for kind in (1, 2, 3):
        with pytest.raises(native.SkyError) as caught:
            native._raise_rust_error(kind)  # noqa: SLF001
        exc = caught.value
        assert all(hasattr(exc, f) for f in FIELDS)
        assert exc.kind == kind
        assert exc.code & 255 == kind
        assert str(exc) == f"{exc.kind_name}: {exc.field}: {exc.reason}"


def test_status_maps_to_the_same_class() -> None:
    """Scenario: status maps to the same class."""
    native, errors = _native(), _errors()
    for status in range(8):
        ctypes_class = errors._KINDS.get(status, errors.SkyError)  # noqa: SLF001
        assert native._class_for_status(status).__name__ == ctypes_class.__name__  # noqa: SLF001
    for kind, cls in errors._KINDS.items():  # noqa: SLF001
        with pytest.raises(getattr(native, cls.__name__)) as caught:
            native._raise_rust_error(kind)  # noqa: SLF001
        assert type(caught.value).__name__ == cls.__name__
    with pytest.raises(native.InvalidInputError) as caught:
        native._raise_rust_error(1)  # noqa: SLF001
    assert (caught.value.field, caught.value.position) == ("latitude", 1)
    assert caught.value.kind_name == "invalid_input"
