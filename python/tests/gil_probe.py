# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return the state of the GIL; a Python before 3.13 always has one."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import kept the state of the GIL and a free-threaded Python has none."""
    if before != after:
        return False
    return not after if free_threaded else True


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = gil_enabled()
    importlib.import_module("pyrmathsky")

    sys.stdout.write(json.dumps([before, gil_enabled()]) + "\n")


if __name__ == "__main__":
    main()
