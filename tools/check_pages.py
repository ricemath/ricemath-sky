"""Gate check of the user pages (standard library only): python3 -I tools/check_pages.py.

Checks docs/pages/functions.md against the public functions of src/lib.rs, then each page that
has the user-page line. Run with --self-test for the tests of this check.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
_B = "https://github.com/ricemath/ricemath-sky/blob/main/"
LANGUAGES = (
    "**Languages:** "
    f"[Rust]({_B}README.md) | [Go]({_B}go/README.md) | [Python]({_B}python/README.md) | "
    f"[JavaScript and TypeScript]({_B}wasm/js/README.md) | [C]({_B}docs/c-api.md) | "
    f"[COBOL]({_B}cobol/README.md) | "
    f"[R]({_B}r/README.md) | [Perl]({_B}docs/perl.md) | "
    f"[Java]({_B}java/README.md) | [Ada]({_B}docs/ada.md) | "
    f"[Kotlin]({_B}kotlin/README.md) | [Fortran]({_B}fortran/README.md) | "
    f"[MATLAB and Octave]({_B}docs/matlab.md) | "
    f"[C# and .NET]({_B}csharp/README.md) | [Excel]({_B}docs/excel.md) | "
    f"[PHP]({_B}php/README.md) | [Swift]({_B}swift/README.md) | "
    f"[Visual Basic]({_B}vb/README.md)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({_B}LICENSE-MIT) or the [Apache Licence 2.0]({_B}LICENSE-APACHE), "
    f"at your option.\n\n{MARK}"
)
PREP = "<!-- package: in preparation -->"
BANNED = (
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
)
PAGES = [
    "docs/guide/numbers-with-an-uncertainty.md",
    "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "cobol/README.md",
    "r/README.md", "java/README.md", "csharp/README.md", "fortran/README.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
]
# Pages that must carry the user-page line, so that each function has a section or is on the
# line "Not in this language".
REQUIRED = ["docs/ada.md"]
PAGE_GLOBS = ["docs/*.md", "docs/pages/*.md"]
PARTS = ("**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**")
TECH = "\n## Technical notes"
PLAIN = re.compile(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", re.DOTALL)
NAME = re.compile(r"[A-Za-z_][A-Za-z_0-9]*")


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def generated_names() -> set[str]:
    """Return the names that src/generated/ declares: a form follows its plain function."""
    found: set[str] = set()
    for path in sorted((ROOT / "src/generated").glob("*.rs")):
        found.update(re.findall(r"^pub fn ([a-z_0-9]+)", path.read_text(encoding="utf-8"), re.MULTILINE))
    return found


def root_functions(lib_text: str) -> list[str]:
    """Return the names of the functions that src/lib.rs re-exports at the crate root."""
    names: list[str] = []
    for block in re.findall(r"^pub use ([^;]*);", lib_text, re.MULTILINE):
        names += re.findall(r"(?<![A-Za-z_0-9])[a-z][a-z_0-9]*(?![A-Za-z_0-9:])", block)
    skip = generated_names()
    return [name for name in names if name not in skip]


def sections(text: str) -> dict[str, str]:
    """Map the normalized name of each header to the text below it."""
    out: dict[str, str] = {}
    parts = re.split(r"^(#{2,4}) +(.*)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 2, 3):
        found = re.match(r"`?([A-Za-z_][A-Za-z_0-9]*)", parts[i + 1].strip())
        if found:
            key = norm(found.group(1))
            out.setdefault(key, parts[i + 2])
            if key.startswith("new"):
                out.setdefault(key[3:], parts[i + 2])
    return out


def plain(section: str) -> str | None:
    """Return the In plain words paragraph of a section, on one line, or None."""
    found = PLAIN.search(section)
    return " ".join(found.group(1).split()) if found else None


def check_functions(text: str, funcs: list[str]) -> list[str]:
    """Return the faults of functions.md: a header and the five parts for each function."""
    faults: list[str] = []
    secs = sections(text)
    for func in funcs:
        sec = secs.get(norm(func))
        if sec is None:
            faults.append(f"no ### header for {func}")
            continue
        if not plain(sec):
            faults.append(f"{func}: no In plain words paragraph")
        faults += [f"{func}: missing {part}" for part in PARTS if part not in sec]
    return faults


def check_page(text: str, funcs: list[str], plains: dict[str, str | None]) -> list[str]:
    """Return the faults of one page that has the user-page line."""
    faults: list[str] = []
    for ok, message in (
        (LANGUAGES in text, "the Languages line is missing or changed"),
        (FOOTER in text, "the footer text is missing or changed"),
        ("\n## Release notes" in "\n" + text, "## Release notes is missing"),
    ):
        if not ok:
            faults.append(message)
    body = text.split(TECH, maxsplit=1)[0]
    faults += [f"banned text: {word}" for word in BANNED if word in body]
    left: set[str] = set()
    for line in re.findall(r"^Not in this language: *(.*)$", text, re.MULTILINE):
        left.update(norm(word) for word in NAME.findall(line))
    secs = sections(text)
    for func in funcs:
        sec = secs.get(norm(func))
        if sec is None and norm(func) not in left:
            faults.append(f"{func}: no section and not in 'Not in this language'")
        elif sec is not None and plain(sec) != plains[func]:
            faults.append(f"{func}: In plain words differs from functions.md")
    return faults


def run(root: pathlib.Path) -> int:
    """Check the pages under root. Print each fault. Return the exit code."""
    funcs = root_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    ftext = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    faults = [f"docs/pages/functions.md: {x}" for x in check_functions(ftext, funcs)]
    secs = sections(ftext)
    plains = {f: plain(secs.get(norm(f), "")) for f in funcs}
    files = [root / name for name in PAGES]
    for pattern in PAGE_GLOBS:
        files += sorted(root.glob(pattern))
    for name in REQUIRED:
        path = root / name
        if not path.is_file() or MARK not in path.read_text(encoding="utf-8"):
            faults.append(f"{name}: the page or its user-page line is missing")
    for path in dict.fromkeys(files):
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        if MARK not in text:
            continue
        whole = path.name in (
            "functions.md",
            "under-construction.md",
            "numbers-with-an-uncertainty.md",
        )
        text = text + "\n## Release notes\n" if whole else text
        names = [] if whole or PREP in text else funcs
        rel = path.relative_to(root)
        faults += [f"{rel}: {x}" for x in check_page(text, names, plains)]
    for fault in faults:
        sys.stdout.write(f"check_pages: {fault}\n")
    if not faults:
        sys.stdout.write(f"check_pages: ok ({len(funcs)} functions)\n")
    return 1 if faults else 0


def self_test() -> int:
    """Run the tests of this check. Each fault must be found and a good page must pass."""
    funcs = ["rafter_length", "roof_pitch"]
    rest = "\n\n".join(p + " x" for p in PARTS[1:])
    sec = "### `{}`\n\n**In plain words:** {}\n\n" + rest + "\n\n"
    fx = sec.format("rafter_length", "Gives the length.") + sec.format("roof_pitch", "Gives it.")
    assert check_functions(fx, funcs) == []
    assert check_functions(fx.replace("### `roof_pitch`", "### `other`"), funcs)
    assert check_functions(fx.replace("**Method:**", "**M:**"), funcs)
    assert check_functions(fx.replace("**In plain words:** Gives it.", ""), funcs)
    plains = {f: plain(sections(fx)[norm(f)]) for f in funcs}
    page = (
        "# P\n\n" + LANGUAGES + "\n\n" + sec.format("RafterLength", "Gives the length.")
        + "Not in this language: roof_pitch\n\n## Release notes\n\nx\n\n" + FOOTER + "\n"
    )
    assert check_page(page, funcs, plains) == []
    bad = {
        "language": page.replace("[Perl]", "[Perle]"),
        "footer": page.replace("Kevin J. Rice, who", "Kevin, who"),
        "release": page.replace("## Release notes", "## News"),
        "banned": page.replace("# P", "# P\n\nSee PLAN.md"),
        "omitted": page.replace("Not in this language: roof_pitch", ""),
        "changed": page.replace("Gives the length.", "Gives a length."),
    }
    for key, text in bad.items():
        assert check_page(text, funcs, plains), key
    assert check_page(page + "\n## Technical notes\n\nPLAN.md\n", funcs, plains) == []
    lib = "pub use a::{Foo, bar_baz, qux};\npub use b::quux;\npub mod x;\n"
    assert root_functions(lib) == ["bar_baz", "qux", "quux"], root_functions(lib)
    assert "docs/ada.md" in REQUIRED
    body = sec.format("RafterLength", "Gives the length.")
    note = PREP + "\n\nThe X package is in preparation.\n\n"
    prep = page.replace("Not in this language: roof_pitch", "").replace(body, note)
    assert PREP in prep
    assert PREP not in page
    assert not check_page(prep, [], plains)
    assert check_page(prep.replace(PREP, ""), funcs, plains)
    sys.stdout.write("check_pages: self-test ok\n")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else run(ROOT))
