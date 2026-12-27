#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check that each wheel in FOLDER carries the licence files of the repository root.

Each .whl must hold `*.dist-info/licenses/<name>` for LICENSE-MIT, LICENSE-APACHE and NOTICE,
and each copy must equal the root file. Line ends are compared as LF, because Windows can
change them.
Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
"""
import pathlib
import sys
import zipfile

NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    """Return data with every line end made LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check_wheel(wheel: pathlib.Path, root: pathlib.Path) -> list[str]:
    """Return the problems of one wheel, an empty list when it is good."""
    problems = []
    with zipfile.ZipFile(wheel) as zf:
        names = zf.namelist()
        for name in NAMES:
            want = normal((root / name).read_bytes())
            found = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
            if len(found) != 1:
                problems.append(
                    f"{wheel.name}: {name} must be in one *.dist-info/licenses/ folder, "
                    f"found {found}"
                )
                continue
            if normal(zf.read(found[0])) != want:
                problems.append(f"{wheel.name}: {found[0]} differs from the root {name}")
    return problems


def main(argv: list[str]) -> int:
    """Check the wheels in the folder given as the only argument."""
    if len(argv) != 1:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[0])
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: ERROR: no .whl in {folder}", file=sys.stderr)
        return 1
    problems = []
    for wheel in wheels:
        problems.extend(check_wheel(wheel, root))
    for p in problems:
        print(f"check_wheel_licences: ERROR: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
