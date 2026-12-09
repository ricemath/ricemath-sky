"""Check .github/workflows/npm.yml. Standard library only, offline.

Rules:
- a step that runs `npm publish` without `--dry-run` sits in a job that runs only on a tag
  (`if: github.ref_type == 'tag'`), so it cannot run on workflow_dispatch;
- that job has `environment: npm`;
- the tag trigger is `tags: ['npm-v*']`;
- the tag is compared with `npm-v` + the version of wasm/js/package.json;
- every `uses:` action is pinned by a 40-character commit sha with a `# version` comment;
- `npm install -g npm@...` names an exact 11.x version, 11.5.1 or later.

Usage: python3 -I tools/check_npm_workflow.py [--self-test] [FILE]
"""
import re
import sys

DEFAULT_FILE = ".github/workflows/npm.yml"
PUBLISH = re.compile(r"\bnpm\s+publish\b")
DRY_RUN = re.compile(r"--dry-run")
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAGS_LINE = re.compile(r"^\s*tags:")
TAGS_OK = re.compile(r"^\s*tags:\s*\[\s*'npm-v\*'\s*\]\s*$")
TAG_GUARD = re.compile(r"^\s+if:.*github\.ref_type\s*==\s*'tag'")
ENV_NPM = re.compile(r"^\s+environment:\s*npm\s*$")
PINNED_USES = re.compile(r"uses:\s*\S+@[0-9a-f]{40}\s+# \S")
ANY_USES = re.compile(r"^\s*-?\s*uses:\s*(\S+)")
NPM_INSTALL = re.compile(r"npm install -g npm@(\S+)")
TAG_CHECK = "npm-v$version"
PACKAGE_JSON = "wasm/js/package.json"


def job_header_above(lines: list[str], index: int) -> int | None:
    """Return the index of the job header that contains line `index`, or None."""
    for number in range(index, -1, -1):
        if JOB_HEADER.match(lines[number]):
            return number
    return None


def job_block(lines: list[str], header: int) -> list[str]:
    """Return the lines of the job that starts at `header`."""
    end = len(lines)
    for number in range(header + 1, len(lines)):
        line = lines[number]
        if JOB_HEADER.match(line) or (line and not line[0].isspace()):
            end = number
            break
    return lines[header:end]


def check_text(name: str, text: str) -> list[str]:
    """Return one error per broken rule, naming the file and line."""
    lines = text.split("\n")
    errors: list[str] = []

    def error(number: int, message: str) -> None:
        errors.append(f"{name}:{number}: {message}")

    tag_lines = [(number, line) for number, line in enumerate(lines, start=1) if TAGS_LINE.match(line)]
    if not any(TAGS_OK.match(line) for _, line in tag_lines):
        if tag_lines:
            error(tag_lines[0][0], "tag pattern is not npm-v*; use tags: ['npm-v*']")
        else:
            error(1, "tag pattern npm-v* is missing from the on: trigger")

    for index, line in enumerate(lines):
        command = line.strip().removeprefix("-").strip()
        if not PUBLISH.search(line) or DRY_RUN.search(line) or command.startswith(("#", "name:")):
            continue
        header = job_header_above(lines, index)
        if header is None:
            error(index + 1, "npm publish without --dry-run is outside any job")
            continue
        block = job_block(lines, header)
        if not any(TAG_GUARD.match(item) for item in block):
            error(
                index + 1,
                "npm publish without --dry-run can run on workflow_dispatch; "
                "its job needs if: github.ref_type == 'tag'",
            )
        if not any(ENV_NPM.match(item) for item in block):
            error(index + 1, "npm publish job has no environment: npm")

    if TAG_CHECK not in text or PACKAGE_JSON not in text:
        error(1, f"tag/version check is missing: compare the tag with {TAG_CHECK} from {PACKAGE_JSON}")

    for index, line in enumerate(lines):
        match = ANY_USES.match(line)
        if match and not match.group(1).startswith("./") and not PINNED_USES.search(line):
            error(index + 1, "action is not pinned by a 40-character commit sha with a # version comment")
        install = NPM_INSTALL.search(line)
        if install:
            version = re.fullmatch(r"11\.(\d+)\.(\d+)", install.group(1))
            if not version or (int(version.group(1)), int(version.group(2))) < (5, 1):
                error(index + 1, f"npm version {install.group(1)!r} is not an exact 11.x version of 11.5.1 or later")

    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: npm 11.5.1
        run: npm install -g npm@11.5.1
      - name: Dry run (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
      - name: Keep the package
        if: github.ref_type == 'tag'
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: npm-package
          path: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Check the tag against the package version
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$GITHUB_REF_NAME" != "npm-v$version" ]; then
            exit 1
          fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def replaced(text: str, old: str, new: str) -> str:
    """Return text with one exact replacement; fail loudly if the fixture changed."""
    if old not in text:
        raise AssertionError(f"self-test fixture lacks: {old!r}")
    return text.replace(old, new, 1)


def self_test() -> int:
    """Run the good file and each failure case. Return 0 when every case behaves."""
    cases = {
        "good file": (GOOD, None),
        "publish on workflow_dispatch": (
            replaced(GOOD, "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
            "can run on workflow_dispatch",
        ),
        "publish without environment npm": (
            replaced(GOOD, "    environment: npm\n", ""),
            "no environment: npm",
        ),
        "wrong tag pattern": (
            replaced(GOOD, "tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern is not npm-v*",
        ),
        "tag/version check missing": (
            replaced(GOOD, '"npm-v$version"', '"$GITHUB_REF_NAME"'),
            "tag/version check is missing",
        ),
        "unpinned action": (
            replaced(GOOD, "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "actions/checkout@v4"),
            "not pinned by a 40-character",
        ),
        "npm version too old": (
            replaced(GOOD, "npm@11.5.1", "npm@11"),
            "not an exact 11.x version",
        ),
    }
    failed = False
    for label, (text, expected) in cases.items():
        errors = check_text("selftest.yml", text)
        if expected is None:
            ok = not errors
        else:
            ok = any(expected in item and item.startswith("selftest.yml:") for item in errors)
        if not ok:
            failed = True
            print(f"self-test FAILED: {label}: {errors}", file=sys.stderr)
    if failed:
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        return self_test()
    path = next((arg for arg in argv if not arg.startswith("--")), DEFAULT_FILE)
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    errors = check_text(path, text)
    for item in errors:
        print(item, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
