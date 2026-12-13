#!/usr/bin/env python3
"""Checks the user pages of the repository (docs/pages/functions.md and the pages that carry
the user-page line). Standard library only. Run `tools/check_pages.py --self-test` for its tests."""
import glob
import os
import re
import sys

MARK = "<!-- user-page -->"
_B = "https://github.com/ricemath/ricemath-sky/blob/main/"
_U = _B + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** "
    f"[Rust]({_B}README.md) | [Go]({_B}go/README.md) | [Python]({_B}python/README.md) | "
    f"[JavaScript and TypeScript]({_B}wasm/js/README.md) | [C]({_B}docs/c-api.md) | "
    f"[R (under construction)]({_U}r) | [Perl]({_B}docs/perl.md) | "
    f"[Java (under construction)]({_U}java) | [Ada (under construction)]({_U}ada) | "
    f"[Kotlin (under construction)]({_U}kotlin) | [Fortran (under construction)]({_U}fortran) | "
    f"[MATLAB and Octave]({_B}docs/matlab.md) | [C# and .NET (under construction)]({_U}csharp) | "
    f"[Excel]({_B}docs/excel.md) | [PHP (under construction)]({_U}php) | "
    f"[Swift (under construction)]({_U}swift) | [Visual Basic (under construction)]({_U}vb)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n"
    "\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({_B}LICENSE-MIT) or the [Apache Licence 2.0]({_B}LICENSE-APACHE), at your option.\n"
    "\n" + MARK
)
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PAGE_GLOBS = ["docs/*.md", "docs/pages/*.md"]
PARTS = ("**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**")
TECH = "\n## Technical notes"


def norm(name):
    return name.replace("_", "").lower()


def root_functions(lib_text):
    """Names of the public functions that src/lib.rs re-exports at the crate root."""
    names = []
    for block in re.findall(r"^pub use ([^;]*);", lib_text, re.M):
        for word in re.findall(r"(?<![A-Za-z_0-9:])[a-z][a-z_0-9]*(?![A-Za-z_0-9:])", block):
            names.append(word)
    return names


def sections(text):
    """Map of normalized header name to section text, for `###` headers."""
    out = {}
    parts = re.split(r"^(#{2,4}) +(.*)$", text, flags=re.M)
    for i in range(1, len(parts) - 2, 3):
        m = re.match(r"`?([A-Za-z_][A-Za-z_0-9]*)", parts[i + 1].strip())
        if m:
            key = norm(m.group(1))
            out.setdefault(key, parts[i + 2])
            if key.startswith("new"):
                out.setdefault(key[3:], parts[i + 2])
    return out


def plain(section):
    m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", section, re.S)
    return " ".join(m.group(1).split()) if m else None


def check_functions(text, funcs):
    faults, secs = [], sections(text)
    for f in funcs:
        sec = secs.get(norm(f))
        if sec is None:
            faults.append(f"no ### header for {f}")
            continue
        if not plain(sec):
            faults.append(f"{f}: no In plain words paragraph")
        for part in PARTS:
            if part not in sec:
                faults.append(f"{f}: missing {part}")
    return faults


def check_page(text, name, funcs, plains):
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    if "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes is missing")
    body = text.split(TECH)[0] if TECH in text else text
    for word in BANNED:
        if word in body:
            faults.append(f"banned text: {word}")
    left = set()
    for m in re.finditer(r"^Not in this language: *(.*)$", text, re.M):
        left.update(norm(w) for w in re.findall(r"[A-Za-z_][A-Za-z_0-9]*", m.group(1)))
    secs = sections(text)
    for f in funcs:
        sec = secs.get(norm(f))
        if sec is None:
            if norm(f) not in left:
                faults.append(f"{f}: no section and not in 'Not in this language'")
        elif plain(sec) != plains[f]:
            faults.append(f"{f}: In plain words differs from functions.md")
    return [f"{name}: {x}" for x in faults]


def run(root):
    os.chdir(root)
    funcs = root_functions(open("src/lib.rs", encoding="utf-8").read())
    ftext = open("docs/pages/functions.md", encoding="utf-8").read()
    faults = [f"docs/pages/functions.md: {x}" for x in check_functions(ftext, funcs)]
    secs = sections(ftext)
    plains = {f: plain(secs.get(norm(f), "")) for f in funcs}
    files = list(PAGES)
    for g in PAGE_GLOBS:
        files += sorted(glob.glob(g))
    for path in dict.fromkeys(files):
        if not os.path.isfile(path):
            continue
        text = open(path, encoding="utf-8").read()
        if MARK not in text:
            continue
        if path.endswith(("functions.md", "under-construction.md")):
            body = text.replace("\n## Release notes", "\n## Release notes ")
            pf = check_page(body + "\n## Release notes\n", path, [], plains)
        else:
            pf = check_page(text, path, funcs, plains)
        faults += pf
    for x in faults:
        print("check_pages: " + x)
    if not faults:
        print(f"check_pages: ok ({len(funcs)} functions)")
    return 1 if faults else 0


def self_test():
    funcs = ["rafter_length", "roof_pitch"]
    sec = "### `{}`\n\n**In plain words:** {}\n\n" + "\n\n".join(p + " x" for p in PARTS[1:]) + "\n\n"
    fx = sec.format("rafter_length", "Gives the length.") + sec.format("roof_pitch", "Gives the pitch.")
    assert check_functions(fx, funcs) == []
    assert check_functions(fx.replace("### `roof_pitch`", "### `other`"), funcs)
    assert check_functions(fx.replace("**Method:**", "**M:**"), funcs)
    assert check_functions(fx.replace("**In plain words:** Gives the pitch.", ""), funcs)
    plains = {f: plain(sections(fx)[norm(f)]) for f in funcs}
    page = ("# P\n\n" + LANGUAGES + "\n\n" + sec.format("RafterLength", "Gives the length.")
            + "Not in this language: roof_pitch\n\n## Release notes\n\nx\n\n" + FOOTER + "\n")
    assert check_page(page, "p", funcs, plains) == []
    bad = {
        "language": page.replace("[Perl]", "[Perle]"),
        "footer": page.replace("Kevin J. Rice, who", "Kevin, who"),
        "release": page.replace("## Release notes", "## News"),
        "banned": page.replace("# P", "# P\n\nSee PLAN.md"),
        "omitted": page.replace("Not in this language: roof_pitch", ""),
        "changed": page.replace("Gives the length.", "Gives a length."),
    }
    for key, text in bad.items():
        assert check_page(text, "p", funcs, plains), key
    ok = page.replace("## Release notes", "## Technical notes\n\nSee PLAN.md\n") + ""
    assert "banned text: PLAN.md" not in " ".join(check_page(
        page + "\n## Technical notes\n\nPLAN.md\n", "p", funcs, plains))
    assert ok
    lib = "pub use a::{Foo, bar_baz, qux};\npub use b::quux;\npub mod x;\n"
    assert root_functions(lib) == ["bar_baz", "qux", "quux"], root_functions(lib)
    print("check_pages: self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(run(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")))
