"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists one unfinished function per line for that language.
Lists only become shorter: --write changes only affected files and removes empty lists.
When the folder does not exist, --write creates it from the sources.
--exports compares the header with the names in the compiled C library.
"""

import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Return the gaps from each language file; reject legacy and unknown paths."""
    if path.with_suffix(".txt").exists():
        message = (
            "tools/language_gaps.txt is obsolete: take the base version, then run "
            "`git rm tools/language_gaps.txt` and "
            "`python3 -I tools/check_language_functions.py --write`"
        )
        raise ValueError(message)
    gaps: set[tuple[str, str]] = set()
    if not path.exists():
        return gaps
    for file in sorted(path.iterdir()):
        if file.name not in {f"{x}.txt" for x in LANGUAGES} or not file.is_file():
            message = f"{file}: unknown language gap file"
            raise ValueError(message)
        gaps |= {
            (file.stem, line.strip())
            for line in file.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.lstrip().startswith("#")
        }
    return gaps


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Write only changed language lists; an existing folder's lists only shrink."""
    before = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= before
    path.mkdir(parents=True, exist_ok=True)
    for language in LANGUAGES:
        old = {n for x, n in before if x == language}
        new = {n for x, n in now if x == language}
        file = path / f"{language}.txt"
        if not new:
            file.unlink(missing_ok=True)
        elif new != old:
            file.write_text(GAP_HEADER + "".join(n + "\n" for n in sorted(new)), encoding="utf-8")


def gap_files_test(root: Path) -> None:
    """Given shared gaps, when one language finishes, then only its file changes."""
    path = root / GAPS
    pairs = {("go", "alpha"), ("java", "alpha"), ("java", "beta")}
    write_gaps(path, pairs, [])
    assert read_gaps(path) == pairs
    assert {p.name for p in path.iterdir()} == {"go.txt", "java.txt"}
    assert all(p.read_text().startswith(GAP_HEADER) for p in path.iterdir())
    assert (path / "java.txt").read_text().splitlines()[1:] == ["alpha", "beta"]
    other = path / "java.txt"
    other.write_bytes(other.read_bytes() + b"# Keep this comment.\n")
    before, stamp = other.read_bytes(), other.stat().st_mtime_ns
    remaining = pairs - {("go", "alpha")}
    assert check(remaining, [], pairs) == ["go: alpha is there: run --write"]
    write_gaps(path, remaining | {("go", "new"), ("java", "new")}, [])
    assert not (path / "go.txt").exists()
    assert other.read_bytes() == before
    assert other.stat().st_mtime_ns == stamp
    assert read_gaps(path) == remaining
    write_gaps(path, pairs, [])
    assert read_gaps(path) == remaining  # A removed file must not return.
    assert check(pairs, [], remaining) == ["go: alpha is absent"]
    write_gaps(path, remaining, [("java", "*", "not supported by this interface")])
    assert not list(path.iterdir())
    assert check({("go", "alpha")}, [("go", "alpha", "later")], set()) == [
        "go: alpha: this is no reason: later"
    ]
    assert check(set(), [("go", "alpha", "not supported")], set()) == [
        "go: alpha: the exception is not necessary"
    ]


def invalid_gaps_test(root: Path) -> None:
    """Given invalid list paths, when read or written, then reject without changing files."""
    path = root / GAPS
    path.mkdir(parents=True)
    for name in ("unknown.txt", "go.md", "java.txt.bak"):
        bad = path / name
        bad.write_text("alpha\n")
        for action in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
            message = ""
            try:
                action()
            except ValueError as error:
                message = str(error)
            assert name in message
        assert bad.read_text() == "alpha\n"
        bad.unlink()
    old = path.with_suffix(".txt")
    old.write_text("alpha: go\n")
    for action in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
        message = ""
        try:
            action()
        except ValueError as error:
            message = str(error)
        assert "git rm tools/language_gaps.txt" in message
        assert "python3 -I tools/check_language_functions.py --write" in message
    assert old.read_text() == "alpha: go\n"


def git_test(root: Path) -> None:
    """Given separate language edits, when git merges them, then both removals survive."""
    if shutil.which("git") is None:
        print("language gaps merge test: skipped (git absent)")
        return
    repo = root / "repo"
    path = repo / GAPS
    pairs = {(x, n) for x in ("go", "java") for n in ("alpha", "beta")}
    write_gaps(path, pairs, [])
    for label, language in (("first", "go"), ("second", "java")):
        snapshot = root / label / GAPS
        write_gaps(snapshot, pairs, [])
        write_gaps(snapshot, pairs - {(language, "alpha")}, [])
    subprocess.run(
        ["/bin/sh", "-eu", "-c", """
        git init --quiet
        git config user.name Test
        git config user.email test@example.invalid
        git config commit.gpgsign false
        git config core.hooksPath /dev/null
        git add .
        git commit --quiet -m 'Initial gaps'
        base=$(git rev-parse HEAD)
        git checkout --quiet -b first
        cp ../first/tools/language_gaps/go.txt tools/language_gaps/go.txt
        git add .
        git commit --quiet -m 'Complete Go function'
        git checkout --quiet -b second "$base"
        cp ../second/tools/language_gaps/java.txt tools/language_gaps/java.txt
        git add .
        git commit --quiet -m 'Complete Java function'
        git merge --quiet --no-edit first
        """],
        cwd=repo, capture_output=True, text=True, check=True, timeout=10,
    )
    assert read_gaps(path) == pairs - {("go", "alpha"), ("java", "alpha")}
    print("language gaps merge test: passed")


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        gap_files_test(root / "files")
        invalid_gaps_test(root / "invalid")
        git_test(root / "merge")
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def dynamic_names(library: str) -> set[str]:
    """Return the defined dynamic symbol names of a 64-bit little-endian ELF file."""
    data = Path(library).read_bytes()
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        sys.exit(f"{library}: not a 64-bit little-endian ELF file")
    shoff, shentsize, shnum = (int.from_bytes(data[o : o + n], "little") for o, n in
                               ((0x28, 8), (0x3A, 2), (0x3C, 2)))
    sections = []
    for i in range(shnum):
        base = shoff + i * shentsize
        kind = int.from_bytes(data[base + 4 : base + 8], "little")
        offset = int.from_bytes(data[base + 0x18 : base + 0x20], "little")
        size = int.from_bytes(data[base + 0x20 : base + 0x28], "little")
        link = int.from_bytes(data[base + 0x28 : base + 0x2C], "little")
        sections.append((kind, offset, size, link))
    found: set[str] = set()
    for kind, offset, size, link in sections:
        if kind != 11:  # SHT_DYNSYM
            continue
        strings = sections[link][1]
        for start in range(offset, offset + size, 24):
            name = int.from_bytes(data[start : start + 4], "little")
            index = int.from_bytes(data[start + 6 : start + 8], "little")
            if name and index:
                end = data.index(b"\0", strings + name)
                found.add(data[strings + name : end].decode("ascii", "replace"))
    return found


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = {x for x in dynamic_names(library) if x.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    try:
        read_gaps(gap_file)
    except ValueError as error:
        sys.exit(str(error))
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
