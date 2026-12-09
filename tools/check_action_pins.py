"""Check GitHub Actions pins in workflow files. Standard library only, offline.

Fails when a workflow pins pypa/gh-action-pypi-publish to a commit that does not exist,
or when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
Usage: python3 -I tools/check_action_pins.py [--self-test]
"""
import pathlib
import re
import sys

BAD_PUBLISH_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*-?\s*uses:\s*([^\s#]+)")
REMOTE = re.compile(r"^([A-Za-z0-9_.-]+)/([A-Za-z0-9_./-]+)@(\S+)$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
LOCAL_PREFIXES = ("./", "docker://")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad pin, naming the file and line."""
    errors: list[str] = []
    for number, line in enumerate(text.split("\n"), start=1):
        if BAD_PUBLISH_PIN in line:
            errors.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish pins {BAD_PUBLISH_PIN}, "
                "which does not exist; use "
                "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
            )
        match = USES.match(line)
        if not match or match.group(1).startswith(LOCAL_PREFIXES):
            continue
        remote = REMOTE.match(match.group(1))
        if not remote:
            continue
        ref = remote.group(3)
        if not FULL_SHA.match(ref):
            errors.append(
                f"{name}:{number}: action {remote.group(1)}/{remote.group(2)} "
                f"is pinned to {ref!r}, which is not a 40-character "
                "lowercase hex commit sha"
            )
    return errors


def self_test() -> int:
    """Run the three cases: the bad pin, a short sha, and a correct file."""
    bad_pin = (
        "    steps:\n      - uses: pypa/gh-action-pypi-publish@"
        + BAD_PUBLISH_PIN
        + " # v1.14.3\n"
    )
    short_sha = "    steps:\n      - uses: actions/checkout@7245906\n"
    good = (
        "    steps:\n"
        "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4\n"
        "      - uses: pypa/gh-action-pypi-publish@"
        "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
        "      - uses: ./local-action\n"
    )
    cases = [
        ("bad pin", bad_pin, 1),
        ("short sha", short_sha, 1),
        ("correct file", good, 0),
    ]
    for label, text, expected in cases:
        found = check_text("case.yml", text)
        if len(found) != expected:
            print(
                f"check_action_pins self-test FAILED: {label}: "
                f"expected {expected} errors, got {found}",
                file=sys.stderr,
            )
            return 1
        if expected and not found[0].startswith("case.yml:"):
            print(
                f"check_action_pins self-test FAILED: {label}: "
                "error does not name file and line",
                file=sys.stderr,
            )
            return 1
    print("check_action_pins self-test ok")
    return 0


def main() -> int:
    """Check every workflow file under .github/workflows."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    root = pathlib.Path(__file__).resolve().parent.parent
    errors: list[str] = []
    for path in sorted((root / ".github" / "workflows").glob("*.yml")):
        name = path.relative_to(root).as_posix()
        errors.extend(check_text(name, path.read_text(encoding="utf-8")))
    if errors:
        for message in errors:
            print(f"gate: ERROR: {message}", file=sys.stderr)
        return 1
    print("action pins ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
