"""Check required public-function rustdoc headings using only the standard library.

Run with no arguments to scan src/**/*.rs, or supply Rust paths for focused checks.
Only unrestricted public functions are checked; crate-private helpers are excluded.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
NON_CODE = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"',
    re.DOTALL,
)
PUBLIC_FN = re.compile(
    r"^[ \t]*pub\s+(?:(?:const|async|unsafe)\s+)*fn\s+\w+\s*(?:<[^{};]*?>\s*)?\(",
    re.MULTILINE,
)
RESULT = re.compile(r"\s*->\s*(?:(?:\w+)?::)*Result\s*<")


def mask(match: re.Match[str]) -> str:
    """Hide comments and strings while preserving source positions and line breaks."""
    return re.sub(r"[^\n]", " ", match.group())


def docs_above(lines: list[str], code_lines: list[str], line: int) -> list[str]:
    """Collect the attached /// block, allowing intervening attributes and blank lines."""
    docs: list[str] = []
    index = line - 1
    brackets = 0
    while index >= 0:
        text = lines[index].strip()
        code = code_lines[index].strip()
        if text.startswith("///") and not text.startswith("////") and brackets == 0:
            docs.append(text[3:].strip())
        elif code.endswith("]") or brackets:
            brackets += code.count("]") - code.count("[")
        elif text and not code.startswith("#["):
            break
        index -= 1
    return list(reversed(docs))


def headings(docs: list[str]) -> set[str]:
    """Find level-one headings outside fenced examples."""
    found = set()
    fence = ""
    for line in docs:
        marker = re.match(r"(`{3,}|~{3,})", line)
        if marker:
            run = marker[0]
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence and line.startswith("# "):
            found.add(line)
    return found


def returns_result(code: str, start: int) -> bool:
    """Check the return type after the balanced function parameter list."""
    depth = 1
    for index in range(start, len(code)):
        char = code[index]
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return RESULT.match(code, index + 1) is not None
    return False


def check(path: pathlib.Path) -> list[str]:
    """Report missing sections with the path and function declaration line."""
    source = path.read_text(encoding="utf-8")
    code = NON_CODE.sub(mask, source)
    lines, code_lines = source.splitlines(), code.splitlines()
    faults = []
    for function in PUBLIC_FN.finditer(code):
        line = code.count("\n", 0, function.start())
        required = ["# Usage", "# Examples", "# See also"]
        if returns_result(code, function.end()):
            required.append("# Errors")
        present = headings(docs_above(lines, code_lines, line))
        missing = [section for section in required if section not in present]
        if missing:
            faults.append(f"{path}:{line + 1}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check the crate or the supplied files and return a failing status on missing docs."""
    paths = [pathlib.Path(arg) for arg in sys.argv[1:]] if len(sys.argv) > 1 else sorted(
        path for path in (ROOT / "src").rglob("*.rs") if path.parent.name != "generated"
    )  # the tool of the number forms writes the files of src/generated/ from the plain functions
    faults = [fault for path in paths for fault in check(path)]
    for fault in faults:
        print(fault, file=sys.stderr)
    if faults:
        return 1
    print(f"check_fn_docs: {len(paths)} Rust files, required sections present")
    return 0


if __name__ == "__main__":
    sys.exit(main())
