# Copyright (c) 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""Run the Python examples on the worked examples page."""

import re
import runpy
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
HEADING = re.compile(r"^## (.+)$", re.MULTILINE)
PYTHON_BLOCK = re.compile(r"```python\n(.*?)```", re.DOTALL)
RUST_BLOCK = re.compile(r"```rust\n.*?```", re.DOTALL)
RESULT_BLOCK = re.compile(r"Printed result:\n\n```text\n(.*?)```", re.DOTALL)


def test_worked_examples_print_the_documented_results(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the worked examples page, each Python block prints its result."""
    docs = ROOT / "docs"
    if not docs.exists():
        pytest.skip("docs/ is absent from this package")
    page = docs / "pages" / "examples.md"
    if not page.is_file():
        pytest.fail("docs/ exists but docs/pages/examples.md is absent")

    text = page.read_text(encoding="utf-8")
    headings = list(HEADING.finditer(text))
    if not headings:
        pytest.fail("The worked examples page has no examples")

    for index, heading in enumerate(headings):
        end = headings[index + 1].start() if index + 1 < len(headings) else len(text)
        example = text[heading.end() : end]
        title = heading.group(1)
        python_blocks = PYTHON_BLOCK.findall(example)
        if RUST_BLOCK.search(example) and not python_blocks:
            pytest.fail(f"{title}: Rust block has no Python block")
        if len(python_blocks) != 1:
            pytest.fail(f"{title}: expected one Python block, found {len(python_blocks)}")
        result = RESULT_BLOCK.search(example)
        if result is None:
            pytest.fail(f"{title}: missing Printed result text block")

        script = tmp_path / f"worked_example_{index}.py"
        script.write_text(python_blocks[0], encoding="utf-8")
        try:
            runpy.run_path(str(script), run_name="__main__")
        except (
            ArithmeticError,
            AssertionError,
            AttributeError,
            ImportError,
            IndexError,
            KeyError,
            NameError,
            OSError,
            RuntimeError,
            SystemExit,
            TypeError,
            ValueError,
        ) as error:
            pytest.fail(f"{title}: Python block failed: {error}")
        actual = capsys.readouterr().out
        expected = result.group(1)
        if actual != expected:
            pytest.fail(f"{title}: printed {actual!r}, not {expected!r}")
