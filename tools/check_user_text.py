#!/usr/bin/env python3
"""Check the text that users read for work-only words (standard library only).

Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "SKY-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word that starts with "SKY-".

Read: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/ (Markdown, code blocks skipped), the citation fields of spec/*.yaml
(source, via, read, locator, note; the key "row:" is not read), and the doc comments
(lines starting with /// or //!) of src/*.rs.

Not read: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/.
Work notes in docs/*.md that no page links to are listed in WORK_NOTES with a reason.

Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. Each entry: file name -> reason.
WORK_NOTES = {}

CITATION_FIELDS = ("source", "via", "read", "locator", "note")

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bSKY-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b"), "task name"),
    (re.compile(r"\b(?:Row|task) SKY-"), "Row or task before a task name"),
]


def problems_in_line(text):
    """Return a list of (reason, matched text) for one line of user text."""
    found = []
    for pattern, reason in PATTERNS:
        for match in pattern.finditer(text):
            found.append((reason, match.group(0)))
    return found


def markdown_lines(path):
    """Yield (line number, text) of Markdown lines outside fenced code blocks."""
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if not in_code:
            yield number, line


def spec_citation_lines(path):
    """Yield (line number, text) of citation fields in a spec YAML file."""
    field = re.compile(r"^\s*(?:-\s+)?(" + "|".join(CITATION_FIELDS) + r"):")
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if field.match(line):
            yield number, line


def src_doc_lines(path):
    """Yield (line number, text) of Rust doc comments."""
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith("///") or stripped.startswith("//!"):
            yield number, stripped


def user_text_files():
    """Yield (path, reader) pairs for every file that users read."""
    for name in ("README.md", "CHANGELOG.md"):
        path = ROOT / name
        if path.is_file():
            yield path, markdown_lines
    for path in sorted(ROOT.glob("*/README.md")):
        yield path, markdown_lines
    for path in sorted(ROOT.glob("docs/*.md")):
        if path.name in WORK_NOTES:
            continue
        yield path, markdown_lines
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = ROOT / folder
        if base.is_dir():
            for path in sorted(base.rglob("*.md")):
                yield path, markdown_lines
    for path in sorted(ROOT.glob("spec/*.yaml")):
        yield path, spec_citation_lines
    for path in sorted(ROOT.glob("src/**/*.rs")):
        yield path, src_doc_lines


def check(root_files=None):
    """Return a list of failure strings, file:line: reason: text."""
    failures = []
    files = root_files if root_files is not None else user_text_files()
    for path, reader in files:
        for number, text in reader(path):
            for reason, matched in problems_in_line(text):
                shown = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
                failures.append(f"{shown}:{number}: {reason}: {matched}")
    return failures


def self_test():
    """Show that the checks fail on work words and pass on a COBOL name."""
    cases = [
        ("the source that the plan row names", True),
        ("two plan rows here", True),
        ("see SKY-SOME-TASK-NAME for this", True),
        ("Row SKY-ABC-DEF-GHI is listed", True),
        ("task SKY-ABC-DEF-GHI is listed", True),
        ("COBOL name RM-ABC-OK is real", False),
        ("RM-EXP-1-OK and RM-LOG-2-OK", False),
        ("plain words for a user", False),
    ]
    for line, should_fail in cases:
        failed = bool(problems_in_line(line))
        if failed != should_fail:
            print(f"self-test: wrong result for {line!r}: failed={failed}", file=sys.stderr)
            return 1
    print("check_user_text self-test: OK")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    failures = check()
    for failure in failures:
        print(f"check_user_text: {failure}", file=sys.stderr)
    if failures:
        print(f"check_user_text: {len(failures)} work word(s) in user text", file=sys.stderr)
        return 1
    print("check_user_text: user text has no work words")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
