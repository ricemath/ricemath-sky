#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Verify public typing, native version, and loader failures."""

import ast
import ctypes as ct
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_sky as sky
from ricemath_sky import _native


def test_public_stub() -> None:
    """Match all exports and function parameter names to the public stub."""
    tree = ast.parse(Path(sky.__file__).with_suffix(".pyi").read_text())
    declarations = {getattr(n, "name", "__version__"): n for n in tree.body}
    for name in vars(sky)["__all__"]:
        node = declarations[name]
        if isinstance(node, ast.FunctionDef) and list(
            inspect.signature(getattr(sky, name)).parameters,
        ) != [arg.arg for arg in node.args.args]:
            pytest.fail(f"Signature differs: {name}")
    root = Path(sky.__file__).resolve().parents[2]
    match = re.search(r'^version = "(.*?)"', (root / "Cargo.toml").read_text(), re.MULTILINE)
    if match is None:
        pytest.fail("Cargo.toml has no version")
    version = match[1]
    if sky.__version__ != version:
        pytest.fail("Python version differs from Cargo.toml")


def test_missing_library(tmp_path: Path) -> None:
    """Fail import for a missing explicit path despite the present fallback."""
    missing = tmp_path / "missing-library"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_sky"],
        env=os.environ | {"RICEMATH_SKY_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode == 0 or "LibraryNotFoundError" not in result.stderr:
        pytest.fail("Import did not report LibraryNotFoundError")
    if str(missing) not in result.stderr or "target" not in result.stderr:
        pytest.fail("Loader diagnostic omitted a candidate")


def test_native_metadata() -> None:
    """Retain ABI prototypes and generated function metadata for ctypes and inspection."""
    if _native.rm_sky_body_fn is not _native.TYPES["b"]:
        pytest.fail("Callback type differs from the ABI table")
    for line in _native.FUNCTIONS.split(";"):
        if line.strip():
            name, *parameters, marker, output = line.split()
            function = getattr(_native.LIB, "rm_sky_" + name)
            if len(function.argtypes) != len(parameters) + (2 if marker == ">" else 0):
                pytest.fail(f"Incorrect prototype: {name}")
            if function.restype is not (_native.TYPES[output] if marker == "=" else ct.c_int32):
                pytest.fail(f"Incorrect return type: {name}")
            if name in vars(sky)["__all__"]:
                bound = getattr(sky, name)
                if not bound.__doc__ or (
                    bound.__annotations__["return"] != bound.__signature__.return_annotation
                ):
                    pytest.fail(f"Missing binding metadata: {name}")
