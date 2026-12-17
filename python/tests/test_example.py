#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the Python example output and public API documentation."""

import subprocess
import sys
from pathlib import Path

import pytest

# isort: split
import pyrmathsky as sky

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the first text block following the exact example marker."""
    marker = f"<!-- expected output of {example} -->"
    marked = False
    block = False
    lines = []
    for line in document.splitlines():
        if line == marker:
            marked = True
            continue
        if marked and line == "```text":
            block, marked = True, False
            continue
        if block and line == "```":
            break
        if block:
            lines.append(line)
    if not lines:
        pytest.fail(f"Missing or empty output block for {example}")
    return "\n".join(lines) + "\n"


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, its subprocess output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    actual = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    if actual.stdout != expected:
        pytest.fail("Example output differs from docs/python.md")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    if expected != expected_output(c_document, "capi/examples/example.c"):
        pytest.fail("Python and C documented output differ")


def test_document_covers_sections_and_public_api() -> None:
    """Given the Python guide, require all sections and every export in API tables."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    sections = ("Status", "Why ctypes", "Setup", "API", "Units", "Threads", "Equal bits", "Example")
    for section in sections:
        if f"## {section}\n" not in document:
            pytest.fail(f"Missing document section: {section}")
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table_cells = {
        cell.strip()
        for line in api.splitlines()
        if line.startswith("|")
        for cell in line.split("|")
    }
    for name in vars(sky)["__all__"]:
        if f"`{name}`" not in table_cells:
            pytest.fail(f"Missing API table entry: {name}")
