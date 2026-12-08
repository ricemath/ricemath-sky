# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 package python/pyo3: manifest, build and exception classes."""

import importlib
import json
import shutil
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import cast

import pytest

ROOT = Path(__file__).resolve().parents[3]
CRATE = ROOT / "python" / "pyo3"
CLASS_NAMES = ("SkyError", "InvalidInputError", "NoValueError", "NoConvergenceError")
EXACT_VERSION_DOTS = 2
# Names of private test hooks (read with getattr, so no private-member access).
KINDS = "_KINDS"
RAISE_RUST_ERROR = "_raise_rust_error"
CLASS_FOR_STATUS = "_class_for_status"
FIELDS = ("code", "kind", "kind_name", "position", "field", "reason")
# requires-python in python/pyproject.toml is 3.10, so isort cannot place tomllib (3.11+);
# importlib keeps the import order the same under each ruff target version.
tomllib = importlib.import_module("tomllib")


def _check(ok: object, message: str) -> None:
    if not ok:
        pytest.fail(message)


def _native() -> ModuleType:
    return importlib.import_module("pyrmathsky._native_pyo3")


def _errors() -> ModuleType:
    return importlib.import_module("pyrmathsky._errors")


def _kinds(module: object) -> dict[int, type[Exception]]:
    """Return the private status-to-class table `_KINDS` of the ctypes layer."""
    return cast("dict[int, type[Exception]]", getattr(module, KINDS))


def _raise_rust_error(module: object) -> Callable[[int], object]:
    """Return the private test hook `_raise_rust_error` of the pyo3 module."""
    return cast("Callable[[int], object]", getattr(module, RAISE_RUST_ERROR))


def _class_for_status(module: object) -> Callable[[int], type[Exception]]:
    """Return the private test hook `_class_for_status` of the pyo3 module."""
    return cast("Callable[[int], type[Exception]]", getattr(module, CLASS_FOR_STATUS))


def test_pyo3_crate_is_outside_the_root_workspace() -> None:
    """Scenario: pyo3 crate is outside the root workspace."""
    cargo = shutil.which("cargo")
    _check(cargo is not None, "cargo is not None")
    out = subprocess.run(
        [
            sys.executable,
            "-c",
            # The child interpreter runs cargo (found on PATH) with argv[1:].
            (
                "import shutil, subprocess, sys; "
                "sys.exit(subprocess.run([shutil.which('cargo'), *sys.argv[1:]]).returncode)"
            ),
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ],
        cwd=ROOT,
        capture_output=True,
        check=True,
        text=True,
    ).stdout
    meta = json.loads(out)
    names = {p["name"] for p in meta["packages"]}
    _check("pyrmathsky-pyo3" not in names, '"pyrmathsky-pyo3" not in names')
    _check(
        all("python/pyo3" not in m for m in meta["workspace_members"]),
        'all("python/pyo3" not in m for m in meta["workspace_members"])',
    )
    _check((CRATE / "Cargo.lock").is_file(), '(CRATE / "Cargo.lock").is_file()')


def test_pyo3_manifest_is_pinned_and_linted() -> None:
    """Scenario: pyo3 manifest is pinned and linted."""
    crate = tomllib.loads((CRATE / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    _check(crate["lib"]["crate-type"] == ["cdylib"], 'crate["lib"]["crate-type"] == ["cdylib"]')
    pyo3 = crate["dependencies"]["pyo3"]
    _check(pyo3["version"].startswith("="), 'pyo3["version"].startswith("=")')
    _check(pyo3["version"].count(".") == EXACT_VERSION_DOTS, "pyo3 version has three parts")
    _check(
        set(pyo3["features"]) == {"abi3-py311", "extension-module"},
        'set(pyo3["features"]) == {"abi3-py311", "extension-module"}',
    )
    deps = set(crate["dependencies"]) | set(crate.get("dev-dependencies", {}))
    _check(not any("numpy" in d for d in deps), 'not any("numpy" in d for d in deps)')
    _check(crate["lints"] == {"workspace": True}, 'crate["lints"] == {"workspace": True}')
    _check(
        crate["workspace"]["lints"] == root["workspace"]["lints"],
        "lint tables differ from the root",
    )
    _check(
        "#![forbid(unsafe_code)]" in (CRATE / "src" / "lib.rs").read_text(encoding="utf-8"),
        '"#![forbid(unsafe_code)]" in (CRATE / "src" / "lib.rs").read_text(encoding="utf-8")',
    )


def test_compiled_module_imports() -> None:
    """Scenario: compiled module imports."""
    native = _native()
    _check(
        native.__name__ == "pyrmathsky._native_pyo3",
        'native.__name__ == "pyrmathsky._native_pyo3"',
    )
    file = native.__file__
    _check(file is not None, "native.__file__ is not None")
    name = Path(str(file)).name
    _check(name.endswith((".abi3.so", ".pyd")), name)


def test_error_classes_match_the_ctypes_layer() -> None:
    """Scenario: error classes match the ctypes layer."""
    native, errors = _native(), _errors()
    status_of = {cls.__name__: s for s, cls in _kinds(errors).items()}
    for name in CLASS_NAMES:
        ours, theirs = getattr(native, name), getattr(errors, name)
        _check(
            [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__],
            "[b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]",
        )
        _check(
            getattr(ours, "status", None) == status_of.get(name),
            'getattr(ours, "status", None) == status_of.get(name)',
        )
    for kind in (1, 2, 3):
        with pytest.raises(native.SkyError) as caught:
            _raise_rust_error(native)(kind)
        exc = caught.value
        _check(all(hasattr(exc, f) for f in FIELDS), "all(hasattr(exc, f) for f in FIELDS)")
        _check(exc.kind == kind, "exc.kind == kind")
        _check(exc.code & 255 == kind, "exc.code & 255 == kind")
        _check(
            str(exc) == f"{exc.kind_name}: {exc.field}: {exc.reason}",
            'str(exc) == f"{exc.kind_name}: {exc.field}: {exc.reason}"',
        )


def test_status_maps_to_the_same_class() -> None:
    """Scenario: status maps to the same class."""
    native, errors = _native(), _errors()
    for status in range(8):
        sky_error: type[Exception] = errors.SkyError
        ctypes_class = _kinds(errors).get(status, sky_error)
        _check(
            _class_for_status(native)(status).__name__ == ctypes_class.__name__,
            f"status {status}",
        )
    for kind, cls in _kinds(errors).items():
        with pytest.raises(getattr(native, cls.__name__)) as caught:
            _raise_rust_error(native)(kind)
        _check(
            type(caught.value).__name__ == cls.__name__,
            "type(caught.value).__name__ == cls.__name__",
        )
    with pytest.raises(native.InvalidInputError) as caught:
        _raise_rust_error(native)(1)
    _check(
        (caught.value.field, caught.value.position) == ("latitude", 1),
        '(caught.value.field, caught.value.position) == ("latitude", 1)',
    )
    _check(caught.value.kind_name == "invalid_input", 'caught.value.kind_name == "invalid_input"')
