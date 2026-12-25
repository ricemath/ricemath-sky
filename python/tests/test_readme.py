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

FUNCTION_COUNT = 54
MIN_EXAMPLES = 29
MAX_DESCRIPTION = 120
PYTHON = Path(__file__).resolve().parents[1]
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
FUNCTION_PARTS = (
    "**In plain words:**",
    "**Call:**",
    "**Inputs:**",
    "**Result:**",
    "**Errors:**",
    "**Example:**",
    "**Method:**",
)
PAIR = re.compile(
    r"^```python\n((?:(?!```).*\n)*)```\n\n```text\n((?:(?!```).*\n)*)```$",
    re.MULTILINE,
)


def readme() -> str:
    """Return the text of python/README.md."""
    return (PYTHON / "README.md").read_text(encoding="utf-8")


def public_functions() -> list[str]:
    """Return the names of the functions in the type stub."""
    stub = (PYTHON / "pyrmathsky" / "__init__.pyi").read_text(encoding="utf-8")
    names = re.findall(r"^def ([a-z]\w*)\(", stub, re.MULTILINE)
    return list(dict.fromkeys(names))  # an uncertain overload repeats the name


def test_sections_are_in_the_new_order() -> None:
    """Given the readme, its level 2 headers are in the order of the task."""
    headers = re.findall(r"^## (.*)$", readme(), re.MULTILINE)
    if headers != SECTIONS:
        pytest.fail(f"Sections are {headers}, not {SECTIONS}")
    if not readme().startswith("# pyrmathsky\n\n**Languages:**"):
        pytest.fail("The page needs the title and then the Languages line")


def test_each_function_has_a_full_section() -> None:
    """Given the type stub, each public function has a section with the seven parts."""
    text = readme()
    names = public_functions()
    if len(names) != FUNCTION_COUNT:
        pytest.fail(f"The stub has {len(names)} functions, not {FUNCTION_COUNT}")
    for name in names:
        found = re.search(rf"^### `{name}`\n(.*?)(?=^#{{2,3}} |\Z)", text, re.MULTILINE | re.DOTALL)
        if found is None:
            pytest.fail(f"No section for {name}")
        missing = [part for part in FUNCTION_PARTS if part not in found.group(1)]
        if missing:
            pytest.fail(f"{name} lacks {missing}")
        if f"(#{name})" not in text:
            pytest.fail(f"The index has no link to {name}")


def test_examples_print_the_documented_output(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the readme, each python block that a text block follows prints that text block."""
    pairs = PAIR.findall(readme())
    if len(pairs) < MIN_EXAMPLES:
        pytest.fail(f"Found {len(pairs)} examples, fewer than {MIN_EXAMPLES}")
    for index, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{index}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script), run_name="__main__")
        actual = capsys.readouterr().out
        if actual != expected:
            pytest.fail(f"Example {index} printed {actual!r}, not {expected!r}")


def test_project_metadata_names_the_readme() -> None:
    """Given pyproject.toml, the readme is the file and the project links exist."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    if project["readme"] != "README.md":
        pytest.fail('pyproject.toml needs readme = "README.md"')
    missing = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} - set(
        project["urls"],
    )
    if missing:
        pytest.fail(f"Missing project links: {sorted(missing)}")
    if len(project["description"]) > MAX_DESCRIPTION:
        pytest.fail("The description is longer than 120 characters")
    if not project["keywords"]:
        pytest.fail("pyproject.toml needs keywords")


def test_readme_links_are_absolute() -> None:
    """Given the readme, every link target starts with https:// or is a # link in the page."""
    text = readme()
    targets = re.findall(r"\]\(([^)]*)\)", text)
    targets += re.findall(r"^\[[^\]]+\]:\s*(\S+)", text, re.MULTILINE)
    targets += re.findall(r"(?:href|src)=[\"']([^\"']*)", text)
    if not targets:
        pytest.fail("python/README.md has no link")
    relative = [t for t in targets if not (t.startswith(("https://", "#")))]
    if relative:
        pytest.fail(f"Links that PyPI cannot resolve: {relative}")
    anchors = {
        re.sub(r"[^a-z0-9_ -]", "", h.lower()).replace(" ", "-")
        for h in re.findall(r"^#{1,4} (.*)$", text, re.MULTILINE)
    }
    broken = [t for t in targets if t.startswith("#") and t[1:] not in anchors]
    if broken:
        pytest.fail(f"In-page links with no header: {broken}")


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, it holds no text about the work on the repository."""
    text = readme().lower()
    found = [word for word in ("factory-progress", "dev-0", "owner", "path/to/") if word in text]
    if found:
        pytest.fail(f"python/README.md holds: {found}")
    hidden = [word for word in ("ctypes", "pyo3") if word in text]
    if hidden:
        pytest.fail(f"python/README.md holds implementation words: {hidden}")
