# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits/tables.
"""Check scoped Rust decimal tokens without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r'(?P<block>/\*)|(?P<comment>//[^\n]*)|'
    r'(?P<raw>(?:br|cr|r)(?P<hash>\#*)")|'
    r'(?P<string>"(?:\\[\s\S]|[^"\\])*")|'
    r"(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')|"
    r'(?P<other>[\s\S])'
)
NUMBER = re.compile(
    r"[^\W\d]\w*|0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?|"
    r"[0-9][0-9_]*(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    position = start + 2
    while depth and position < len(text):
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and literals, preserving lines and line-comment contents."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    line = 1
    while position < len(text):
        match = TOKEN.match(text, position)
        if match is None:
            message = "token scanner did not advance"
            raise AssertionError(message)
        end = match.end()
        if match.lastgroup == "block":
            end = block_end(text, position)
        elif match.group("raw") is not None:
            close = '"' + match.group("hash")
            found = text.find(close, end)
            end = len(text) if found < 0 else found + len(close)
        if match.lastgroup == "comment":
            comments[line] = match.group()[2:].strip()
        segment = text[position:end]
        pieces.append(segment if match.lastgroup == "other" else re.sub(r"[^\n]", " ", segment))
        line += segment.count("\n")
        position = end
    return "".join(pieces), comments


def is_exact(literal: str) -> bool:
    """Test the reduced decimal denominator using integer arithmetic only."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def literal_errors(code: str, where: str, *, marked: bool) -> list[str]:
    """Return diagnostics for unmarked inexact decimal tokens on one line."""
    errors: list[str] = []
    for match in NUMBER.finditer(code):
        literal = match.group()
        if not literal[0].isdigit() or literal.startswith(("0x", "0b", "0o")):
            continue
        if re.search(r"(?<!\.)\.\s*$", code[: match.start()]):
            continue
        if re.search(r"[iu](?:8|16|32|64|128|size)$", literal):
            continue
        if not re.search(r"[.eE]|f(?:32|64)$", literal):
            continue
        if not marked and not is_exact(literal):
            errors.append(f"{where}: literal {literal} is not exact; use a fraction or mark")
    return errors


def check_text(text: str, filename: str) -> list[str]:
    """Check Rust source before its test module and return all diagnostics."""
    code, comments = mask_noncode(text)
    active: set[str] = set()
    errors: list[str] = []
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        comment = comments.get(line, "")
        where = f"{filename}:{line}"
        mark = MARK.fullmatch(comment)
        marked = False
        if mark:
            kind, begin, reason = mark.groups()
            if not reason.strip():
                errors.append(f"{where}: {kind}{begin or ''}: mark needs text")
            elif begin:
                active.add(kind)
            else:
                marked = True
        elif comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
        errors.extend(literal_errors(source, where, marked=marked or bool(active)))
    return errors


def check_scope(root: Path) -> list[str]:
    """Check every path in the scope, rejecting missing files."""
    errors: list[str] = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or check the repository scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


def self_test() -> None:
    """Exercise every required passing and failing Rust form in memory."""
    passing = [
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "1.0\n#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "1usize + 2isize + 3i128 + 4u64 + 0x1f64 + 0o17 + 0b101",
        "π0.1 + pair . 0 . 1; 1..=2; 1.; 0e-7; 125e-3",
        "'0'; b'1'; '\\n'; '\\u{30}'; '\\x30'",
        'r###"0.1 " 0.2"### + br#"0.3"# + c"0.4"',
        '"escaped \\" 0.1"; 0.5',
        "/* #[cfg(test)] */ 1.0 / 3.0",
        "#[cfg(test)]\n// cited-begin:",
    ]
    failing = [
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0", "0.1; // cited:",
        "0.1; // exact-ok:", "// cited-begin:", "// exact-ok-begin:",
        "// cited-begin: x\n0.2\n// cited-end\n0.1", "0.1; // note: cited: x",
        "// exact-ok-begin: table\n0.3\n// exact-ok-end\n0.1",
        '"#[cfg(test)]";\n0.1', "/* #[cfg(test)] */\n0.1",
    ]
    for source in passing:
        if errors := check_text(source, "self.rs"):
            raise AssertionError((source, errors))
    for source in failing:
        if not check_text(source, "self.rs"):
            raise AssertionError(source)
    expected = "self.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("\n0.3333333333333333", "self.rs") != [expected]:
        message = "literal diagnostic differs"
        raise AssertionError(message)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    sys.exit(main())
