"""Gate check of the function tables (standard library only): python3 -I tools/check_table_cells.py.

A table row that has a name in its first cell and only empty cells after it fails the check.
Each page checked is given on the command line; with none, README.md and every <folder>/README.md
of the repository are checked. Run with --self-test for the tests of this check.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def bad_rows(text: str) -> list[tuple[int, str]]:
    """Return (line number, row) for each table row with a name and only empty cells after it."""
    found = []
    for number, line in enumerate(text.split("\n"), start=1):
        row = line.strip()
        if not row.startswith("|") or not row.endswith("|"):
            continue
        cells = [c.strip() for c in row[1:-1].split("|")]
        if all(set(c) <= set("-:") and c for c in cells):
            continue  # separator row of a table
        if cells[0] in ("", "Function") or len(cells) < 2:
            continue
        if all(c == "" for c in cells[1:]):
            found.append((number, row))
    return found


def default_files() -> list[pathlib.Path]:
    """Return README.md and every <folder>/README.md of the repository."""
    files = [ROOT / "README.md"]
    files += sorted(ROOT.glob("*/README.md"))
    return files


SELF_GOOD = (
    "| Function | What it does |\n"
    "|---|---|\n"
    "| `JulianDay` | Turns a calendar date into a Julian day number. |\n"
    "| `DayOfYear` | The day number of a date within its year. |\n"
)
SELF_BAD = (
    "| Function | What it does |\n"
    "|---|---|\n"
    "| `JulianDay` | Turns a calendar date into a Julian day number. |\n"
    "| `DayOfYear` |  |\n"
)


def self_test() -> None:
    """Run the good and bad table cases of this check."""
    assert bad_rows(SELF_GOOD) == [], "good table must pass"
    bad = bad_rows(SELF_BAD)
    assert len(bad) == 1, "bad table must fail once"
    assert bad[0][0] == 4, "bad table must fail on line 4"
    extra = bad_rows("| Function | What it does |\n|---|---|\n| `X` |  |  |\n")
    assert extra[0][0] == 3, "row with only empty cells must fail on line 3"
    print("check_table_cells self-test: OK")


def main(argv: list[str]) -> int:
    """Run the self-test, or check the given pages (default: all README pages)."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    paths = [pathlib.Path(a) for a in argv[1:]] or default_files()
    failures = 0
    for path in paths:
        if not path.exists():
            continue
        for number, row in bad_rows(path.read_text(encoding="utf-8")):
            failures += 1
            print(f"{path}:{number}: table row has a name and only empty cells: {row}")
    if failures:
        print(f"check_table_cells: {failures} empty table row(s)")
        return 1
    print("check_table_cells: every table row has a description")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
