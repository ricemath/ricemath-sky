#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Verify public typing, native version, and loader failures."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_sky as sky


def test_public_stub() -> None:
    """Match all exports and function parameter names to the public stub."""
    tree = ast.parse(Path(sky.__file__).with_suffix(".pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    declarations.update(
        {node.target.id: node for node in tree.body if isinstance(node, ast.AnnAssign)},
    )
    for name in sky.__all__:
        if name not in declarations:
            pytest.fail(f"Missing stub: {name}")
        node = declarations[name]
        if isinstance(node, ast.FunctionDef) and list(
            inspect.signature(getattr(sky, name)).parameters,
        ) != [arg.arg for arg in node.args.args]:
            pytest.fail(f"Signature differs: {name}")


def test_version() -> None:
    """Match the native version to the root Cargo package version."""
    root = Path(sky.__file__).resolve().parents[2]
    version = next(
        line.split('"')[1]
        for line in (root / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    )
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
