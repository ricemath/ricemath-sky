# Copyright (c) 2026 Kevin J. Rice
"""Check the installed assistant catalogue against the documentation copy."""

import json
import unittest
from importlib.resources import files
from pathlib import Path


class AssistantResourceTests(unittest.TestCase):
    """Exercise the package resource in source and installed-wheel tests."""

    def test_installed_resource_matches_documentation(self) -> None:
        """Given an installed package, its assistant resource equals the documented catalogue."""
        resource = files("pyrmathsky").joinpath("assistant.json").read_bytes()
        source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
        self.assertEqual(resource, source.read_bytes())
        data = json.loads(resource)
        self.assertEqual(data["library"], "pyrmathsky")
        self.assertEqual(len(data["functions"]), 55)


if __name__ == "__main__":
    unittest.main()
