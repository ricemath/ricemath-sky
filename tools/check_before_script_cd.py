"""Check the `before-script-linux` values of the workflow files. Standard library only, offline.

Rule: a `before-script-linux` value runs in the build container, and the working directory of
the next step (maturin) is the one the shell has when the value ends. A `cd` outside a subshell
`( ... )` would move that directory for good, so such a value fails.

The check reads the value as a folded or literal block (the lines indented more than the key)
and joins it into one command line. Parentheses nest; a `cd` word at parenthesis depth 0 fails.
A `cd` inside a quoted string is not a command and is ignored.

Usage: python3 -I tools/check_before_script_cd.py [--self-test] [FILE ...]
With no FILE, the check reads every .github/workflows/*.yml file.
"""

import re
import sys
from pathlib import Path

KEY = re.compile(r"^(\s*)before-script-linux:\s*(.*)$")


def block_lines(lines: list[str], key_index: int) -> list[str]:
    """Return the text of the value that starts on the key line at `key_index`."""
    indent = len(lines[key_index]) - len(lines[key_index].lstrip())
    first = KEY.match(lines[key_index]).group(2).strip()
    body = [first] if first and not first.startswith(("|", ">")) else []
    for line in lines[key_index + 1:]:
        if not line.strip():
            continue
        if len(line) - len(line.lstrip()) <= indent:
            break
        body.append(line.strip())
    return body


def strip_quotes(text: str) -> str:
    """Blank out single- and double-quoted strings so their characters are not commands."""
    out, quote = [], None
    for char in text:
        if quote:
            if char == quote:
                quote = None
            out.append(" ")
        elif char in "'\"":
            quote = char
            out.append(" ")
        else:
            out.append(char)
    return "".join(out)


def unsafe_cd(command: str) -> bool:
    """Return True when a `cd` word sits outside every parenthesis (a subshell)."""
    depth = 0
    plain = strip_quotes(command)
    for index, char in enumerate(plain):
        if char == "(":
            depth += 1
        elif char == ")":
            depth = max(depth - 1, 0)
        elif depth == 0 and plain[index:index + 2] == "cd":
            before_ok = index == 0 or plain[index - 1] in " \t&|;("
            after_ok = plain[index + 2:index + 3] in ("", " ", "\t")
            if before_ok and after_ok:
                return True
    return False


def check_text(text: str) -> list[str]:
    """Return one error line per `before-script-linux` value that changes the directory unsafely."""
    lines = text.splitlines()
    errors = []
    for number, line in enumerate(lines):
        if not KEY.match(line):
            continue
        command = " ".join(block_lines(lines, number))
        if unsafe_cd(command):
            errors.append(
                f"line {number + 1}: before-script-linux changes the directory with cd "
                "outside a subshell"
            )
    return errors


def self_test() -> None:
    """Assert the rule on a bare cd, a cd in a subshell and a cd inside quotes."""
    head = "jobs:\n  b:\n    steps:\n      - with:\n          before-script-linux: >-\n"
    bad = head + "            cd .. &&\n            make\n"
    good = (
        "jobs:\n  b:\n    steps:\n      - with:\n          before-script-linux: >-\n"
        "            (\n            cd .. &&\n            make\n            )\n"
    )
    quoted = "jobs:\n  b:\n    steps:\n      - with:\n          before-script-linux: echo 'cd ..'\n"
    assert check_text(bad), "a bare cd must fail"
    assert not check_text(good), "a cd inside a subshell must pass"
    assert not check_text(quoted), "a cd inside quotes is not a command"
    print("self-test ok")


def main(argv: list[str]) -> int:
    """Run the self-test or check the given workflow files and return the exit status."""
    if argv[:1] == ["--self-test"]:
        self_test()
        return 0
    files = [Path(name) for name in argv] or sorted(Path(".github/workflows").glob("*.yml"))
    status = 0
    for path in files:
        for error in check_text(path.read_text(encoding="utf-8")):
            print(f"{path}: {error}", file=sys.stderr)
            status = 1
    if status == 0:
        print("before-script-linux: ok")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
