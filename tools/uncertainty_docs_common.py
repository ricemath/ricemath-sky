"""Shared helper for the uncertainty page generators (gen_*_uncertainty_docs.py)."""

import sys
from pathlib import Path


def write_or_check(target: Path, text: str) -> None:
    """Write the page, or with --check fail when the file on disk is stale."""
    if "--check" in sys.argv:
        stale = target.read_text(encoding="utf-8") != text
        sys.exit(f"{target.name} is stale" if stale else 0)
    target.write_text(text, encoding="utf-8")
