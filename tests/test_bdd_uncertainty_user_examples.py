# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/uncertainty_user_examples.feature (page checks, no browser needed)."""

import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
PAGES = ["python/README.md", "docs/python.md", "r/README.md"]


@pytest.mark.parametrize("page", PAGES)
def test_plain_first_uncertainty_examples(page: str) -> None:
    """Scenario: Plain-first uncertainty examples."""
    text = (ROOT / page).read_text()
    head, _, tail = text.partition("\n## Uncertainty")
    assert tail, f"{page} has no Uncertainty section"
    assert "uncertain" not in head.lower().replace("uncertainty-scope", "")
    assert "Plain calls do not change." in tail
    assert "| Plain call |" in tail
    assert "delta_t(2000" in tail


def test_acceptance_test_conventions() -> None:
    """Scenario: Acceptance test conventions: the new modules exist with their features."""
    for name in ("r_uncertain_scalars", "uncertainty_user_examples"):
        assert (ROOT / f"tests/features/{name}.feature").is_file()
        assert (ROOT / f"tests/test_bdd_{name}.py").is_file()


def test_pages_check() -> None:
    """Scenario: Final repository gate (page check part)."""
    done = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools/check_pages.py")],
        capture_output=True,
        text=True,
        check=False,
        timeout=50,
    )
    assert done.returncode == 0, done.stdout + done.stderr
