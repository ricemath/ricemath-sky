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

DEFAULT = "vendor/generated/num-core"


def read_want(snap):
    """Return (digest map, problem or None) from the SNAPSHOT file."""
    want = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                if parts[2] in want:
                    return want, f"{parts[2]}: listed twice in SNAPSHOT"
                want[parts[2]] = parts[1]
    return want, None


def scan(folder, want):
    """Return (problems, seen) for the files below folder."""
    problems = []
    seen = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                problems.append(f"{os.path.relpath(full, folder)}: linked")
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full) or rel == "SNAPSHOT":
                continue
            seen.add(rel)
            if rel not in want:
                problems.append(f"{rel}: extra file")
    return problems, seen


def check(folder):
    """Return the list of problems (empty when the folder matches SNAPSHOT)."""
    snap = os.path.join(folder, "SNAPSHOT")
    if os.path.islink(snap) or not os.path.isfile(snap):
        return ["SNAPSHOT: missing or not a regular file"]
    want, bad = read_want(snap)
    if bad:
        return [bad]
    problems, seen = scan(folder, want)
    for rel, digest in sorted(want.items()):
        full = os.path.join(folder, rel)
        if rel not in seen:
            if not os.path.islink(full):
                problems.append(f"{rel}: missing")
        elif hashlib.sha256(Path(full).read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    return problems


def self_test():
    base = os.path.join("target", "core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    Path(base).mkdir(parents=True)
    try:
        if check(DEFAULT):
            print("self-test: the real folder does not pass", file=sys.stderr)
            return 1

        def fresh(name):
            dst = os.path.join(base, name)
            shutil.copytree(DEFAULT, dst)
            return dst

        cases = []
        d = fresh("changed")
        with open(os.path.join(d, "src", "lib.rs"), "ab") as fh:
            fh.write(b" ")
        cases.append((d, "src/lib.rs: changed"))
        d = fresh("extra")
        with open(os.path.join(d, "extra.txt"), "w", encoding="utf-8") as fh:
            fh.write("x")
        cases.append((d, "extra.txt: extra file"))
        d = fresh("missing")
        Path(d, "src", "rules.rs").unlink()
        cases.append((d, "src/rules.rs: missing"))
        d = fresh("linked")
        target = os.path.join(d, "src", "dual.rs")
        Path(target).unlink()
        os.symlink("lib.rs", target)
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


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    folder = argv[0] if argv else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
