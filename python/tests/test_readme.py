# Copyright (c) 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""Check the package readme that PyPI shows."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]


def readme() -> str:
    """Return the text of python/README.md."""
    return (PYTHON / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_documented_output(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the readme, its first Python block prints the text block after it."""
    found = re.search(
        r"^```python\n(.*?)^```$.*?^```text\n(.*?)^```$",
        readme(),
        re.MULTILINE | re.DOTALL,
    )
    if found is None:
        pytest.fail("python/README.md needs a python block and then a text block")
    code, expected = found.groups()
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script), run_name="__main__")
    actual = capsys.readouterr().out
    if actual != expected:
        pytest.fail(f"Readme example printed {actual!r}, not {expected!r}")


def test_project_metadata_names_the_readme() -> None:
    """Given pyproject.toml, the readme is the file and the project links exist."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    if project["readme"] != "README.md":
        pytest.fail('pyproject.toml needs readme = "README.md"')
    missing = {"Homepage", "Documentation", "Repository", "Issues"} - set(project["urls"])
    if missing:
        pytest.fail(f"Missing project links: {sorted(missing)}")


def test_readme_links_are_absolute() -> None:
    """Given the readme, every link target starts with https://."""
    text = readme()
    targets = re.findall(r"\]\(([^)]*)\)", text)
    targets += re.findall(r"^\[[^\]]+\]:\s*(\S+)", text, re.MULTILINE)
    targets += re.findall(r"(?:href|src)=[\"']([^\"']*)", text)
    if not targets:
        pytest.fail("python/README.md has no link")
    relative = [target for target in targets if not target.startswith("https://")]
    if relative:
        pytest.fail(f"Links that PyPI cannot resolve: {relative}")


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, it holds no text about the work on the repository."""
    text = readme().lower()
    found = [word for word in ("factory-progress", "dev-0", "owner", "path/to/") if word in text]
    if found:
        pytest.fail(f"python/README.md holds: {found}")
