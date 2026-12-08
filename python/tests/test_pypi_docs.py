# Copyright (c) 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""Check the install guide, the wheel notes and the Python notes that PyPI links."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = {
    "Install": ROOT / "docs" / "python-install.md",
    "Wheels": ROOT / "docs" / "python-wheels.md",
    "Python notes": ROOT / "docs" / "python-notes.md",
}
BASE = "https://github.com/ricemath/ricemath-sky/blob/main/"
RUN_DOCS = (DOCS["Install"], DOCS["Python notes"])
WORK_WORDS = ("factory-progress", "dev-0", "owner", "path/to/")


def text(path: Path) -> str:
    """Return the text of one file."""
    return path.read_text(encoding="utf-8")


def python_blocks(path: Path) -> list[str]:
    """Return the python code blocks of a Markdown file, except blocks marked '# not run'."""
    blocks = re.findall(r"^```python\n(.*?)^```$", text(path), re.MULTILINE | re.DOTALL)
    return [block for block in blocks if not block.startswith("# not run")]


def test_documents_exist_with_a_title() -> None:
    """Given the three documents, each exists and starts with a level-1 heading."""
    for path in DOCS.values():
        if not path.is_file() or not text(path).startswith("# "):
            pytest.fail(f"{path.name} must exist and start with '# '")


def test_relative_links_point_to_files() -> None:
    """Given the three documents, every relative link names an existing file."""
    for path in DOCS.values():
        for target in re.findall(r"\]\(([^)]*)\)", text(path)):
            if re.match(r"[a-z]+:", target) or target.startswith("#"):
                continue
            if not (path.parent / target.split("#")[0]).is_file():
                pytest.fail(f"{path.name}: broken link {target}")


def test_pyproject_links_the_documents() -> None:
    """Given pyproject.toml, [project.urls] has absolute https links to the documents."""
    project = tomllib.loads(text(ROOT / "python" / "pyproject.toml"))["project"]
    urls = project["urls"]
    for key, path in DOCS.items():
        if urls.get(key) != BASE + path.relative_to(ROOT).as_posix():
            pytest.fail(f"[project.urls] {key} must be {BASE}{path.relative_to(ROOT).as_posix()}")
    if (ROOT / "CHANGELOG.md").is_file() and urls.get("Changelog") != BASE + "CHANGELOG.md":
        pytest.fail("[project.urls] Changelog must link CHANGELOG.md")
    insecure = [url for url in urls.values() if not url.startswith("https://")]
    if insecure:
        pytest.fail(f"Links that are not https: {insecure}")


def test_readme_links_the_documents() -> None:
    """Given python/README.md, it links the three documents with absolute links."""
    readme = text(ROOT / "python" / "README.md")
    missing = [p.name for p in DOCS.values() if BASE + p.relative_to(ROOT).as_posix() not in readme]
    if missing:
        pytest.fail(f"python/README.md does not link: {missing}")


def test_documents_have_no_repository_work_text() -> None:
    """Given the documents and the readme, they hold no text about the work on the repository."""
    for path in (*DOCS.values(), ROOT / "python" / "README.md"):
        found = [word for word in WORK_WORDS if word in text(path).lower()]
        if found:
            pytest.fail(f"{path.name} holds: {found}")


@pytest.mark.parametrize("path", RUN_DOCS, ids=lambda path: path.name)
def test_python_blocks_run(path: Path, tmp_path: Path) -> None:
    """Given a document, each of its python blocks runs without an error."""
    blocks = python_blocks(path)
    if not blocks:
        pytest.fail(f"{path.name} has no python block")
    for index, block in enumerate(blocks):
        script = tmp_path / f"block_{index}.py"
        script.write_text(block, encoding="utf-8")
        runpy.run_path(str(script), run_name="__main__")
