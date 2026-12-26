"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: python3 -I tools/check_core_snapshot.py [folder]
       python3 -I tools/check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file (symbolic link) fails the check and the file is named.
Standard library only. The self-test works on copies below target/.
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")


def read_want(snap: Path) -> tuple[dict[str, str], str | None]:
    """Return (digest map, problem or None) from the SNAPSHOT file."""
    want: dict[str, str] = {}
    with snap.open(encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                if parts[2] in want:
                    return want, f"{parts[2]}: listed twice in SNAPSHOT"
                want[parts[2]] = parts[1]
    return want, None


def scan(folder: Path, want: dict[str, str]) -> tuple[list[str], set[str]]:
    """Return (problems, seen) for the files below folder."""
    problems: list[str] = []
    seen: set[str] = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = Path(root) / name
            if full.is_symlink():
                problems.append(f"{full.relative_to(folder)}: linked")
        for name in files:
            full = Path(root) / name
            rel = full.relative_to(folder).as_posix()
            if full.is_symlink() or rel == "SNAPSHOT":
                continue
            seen.add(rel)
            if rel not in want:
                problems.append(f"{rel}: extra file")
    return problems, seen


def check(folder: Path) -> list[str]:
    """Return the list of problems (empty when the folder matches SNAPSHOT)."""
    snap = folder / "SNAPSHOT"
    if snap.is_symlink() or not snap.is_file():
        return ["SNAPSHOT: missing or not a regular file"]
    want, bad = read_want(snap)
    if bad:
        return [bad]
    problems, seen = scan(folder, want)
    for rel, digest in sorted(want.items()):
        full = folder / rel
        if rel not in seen:
            if not full.is_symlink():
                problems.append(f"{rel}: missing")
        elif hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    return problems


def self_test() -> int:
    """Check that each kind of damage to a copy of the folder is found."""
    base = Path("target") / "core_snapshot_selftest"
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    try:
        if check(DEFAULT):
            print("self-test: the real folder does not pass", file=sys.stderr)
            return 1

        def fresh(name: str) -> Path:
            dst = base / name
            shutil.copytree(DEFAULT, dst)
            return dst

        cases = []
        d = fresh("changed")
        with (d / "src" / "lib.rs").open("ab") as fh:
            fh.write(b" ")
        cases.append((d, "src/lib.rs: changed"))
        d = fresh("extra")
        (d / "extra.txt").write_text("x", encoding="utf-8")
        cases.append((d, "extra.txt: extra file"))
        d = fresh("missing")
        (d / "src" / "rules.rs").unlink()
        cases.append((d, "src/rules.rs: missing"))
        d = fresh("linked")
        target = d / "src" / "dual.rs"
        target.unlink()
        target.symlink_to("lib.rs")
        cases.append((d, "src/dual.rs: linked"))
        for folder, expected in cases:
            got = check(folder)
            if expected not in got:
                print(f"self-test: expected {expected!r}, got {got!r}", file=sys.stderr)
                return 1
        print("check_core_snapshot self-test OK")
        return 0
    finally:
        shutil.rmtree(base, ignore_errors=True)


def main(argv: list[str]) -> int:
    """Run the check on the folder in argv, or the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    folder = Path(argv[0]) if argv else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
