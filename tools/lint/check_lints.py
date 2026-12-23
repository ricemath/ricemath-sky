"""Check lint standard v1 using only the standard library.

Run python3 -I tools/lint/check_lints.py [--self-test].

R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every Cargo.toml of the
   workspace has `[lints]` with `workspace = true` and no `[lints.*]` table; src/lib.rs has
   `#![forbid(unsafe_code)]`.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts of
   the standard (blank and `#` lines ignored); the compilerOptions of tsconfig.lint.json equal.
R3 no `allow(` lint attribute in .rs files (also in cfg_attr); each `expect(` attribute has
   `reason = "`; no noqa comment in .py files.
R4 per file, the lint names of the expect attributes plus each NOLINT, NOLINTNEXTLINE,
   cppcheck-suppress and nolint marker, counted, equal tools/lint/baseline.txt.
R5 tools/lint/ruff-baseline.toml holds only `extend = "ruff.toml"` and the table
   [lint.extend-per-file-ignores]; when ruff is on PATH, the (file, code) pairs that
   `ruff check --config tools/lint/ruff.toml` reports over the .py files of tools/ and tests/
   and the release JDK installer java/ci-jdk.py
   equal the pairs of that table.
R6 --self-test: a temporary copy (no target/) passes, and fails after each of three faults.

Prints `check_lints: <path>: <fault>` for each fault and exits 1; else
`lint standard v1: ok, <N> baseline exceptions`.
"""

from __future__ import annotations

import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

SKIP = {"target", ".git", "node_modules"}

LINTS_RUST = """[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""

LINTS_CLIPPY = """[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

TEXTS = {
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", \
"CPY001", "INP001", "S101", "T201"]

""",
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,"
        "bugprone-*,"
        "cert-*,"
        "clang-analyzer-*,"
        "performance-*,"
        "portability-*,"
        "readability-*,"
        "-bugprone-easily-swappable-parameters,"
        "-readability-identifier-length,"
        "-readability-magic-numbers,"
        "-readability-math-missing-parentheses,"
        "-readability-uppercase-literal-suffix,"
        "-cert-err33-c,"
        "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        """WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
"""
    ),
}

TSCONFIG = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

NOQA = "# no" + "qa"
ATTRIBUTE_RE = re.compile(r"#!?\[(.*?)\]", re.DOTALL)
ALLOW_RE = re.compile(r"\ballow\s*\(")
EXPECT_RE = re.compile(r"\bexpect\s*\((.*?)\)", re.DOTALL)
MARKER_RE = re.compile(r"NOLINTNEXTLINE|NOLINT|cppcheck-suppress|//nolint:")


def significant(text: str) -> list[str]:
    """Return the lines of a text without blank lines and `#` comment lines."""
    return [
        ln.rstrip() for ln in text.splitlines() if ln.strip() and not ln.lstrip().startswith("#")
    ]


def files(root: pathlib.Path, suffix: str) -> list[pathlib.Path]:
    """Find the files with a suffix below root, without the skipped folders."""
    out = []
    for p in sorted(root.rglob(f"*{suffix}")):
        rel = p.relative_to(root)
        if not SKIP.intersection(rel.parts) and p.is_file():
            out.append(p)
    return out


def table(text: str, name: str) -> str:
    """Extract the lines of a TOML table, from its header to the next header."""
    lines = text.splitlines()
    try:
        start = lines.index(name)
    except ValueError:
        return ""
    out = [name]
    for ln in lines[start + 1 :]:
        if ln.startswith("["):
            break
        out.append(ln)
    return "\n".join(significant("\n".join(out)))


def check_r1(root: pathlib.Path, faults: list[str]) -> None:
    """R1: the workspace lint tables, the member [lints] tables, forbid(unsafe_code)."""
    cargo = (root / "Cargo.toml").read_text(encoding="utf-8")
    tables = (("[workspace.lints.rust]", LINTS_RUST), ("[workspace.lints.clippy]", LINTS_CLIPPY))
    for name, want in tables:
        if table(cargo, name) != "\n".join(significant(want)):
            faults.append(f"Cargo.toml: {name} differs from lint standard v1")
    for path in files(root, "Cargo.toml"):
        text = path.read_text(encoding="utf-8")
        rel = path.relative_to(root)
        if "[package]" in text and table(text, "[lints]") != "[lints]\nworkspace = true":
            faults.append(f"{rel}: needs [lints] with workspace = true only")
        if re.search(r"^\[lints\.", text, re.MULTILINE):
            faults.append(f"{rel}: has its own [lints.*] table")
    lib = root / "src" / "lib.rs"
    if "#![forbid(unsafe_code)]" not in lib.read_text(encoding="utf-8"):
        faults.append("src/lib.rs: missing #![forbid(unsafe_code)]")


def check_r2(root: pathlib.Path, faults: list[str]) -> None:
    """R2: the fixed texts of the lint files."""
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file() or significant(path.read_text(encoding="utf-8")) != significant(want):
            faults.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        got = json.loads(ts.read_text(encoding="utf-8")).get("compilerOptions")
    except (OSError, ValueError):
        got = None
    if got != TSCONFIG:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")


def count_exceptions(root: pathlib.Path, faults: list[str]) -> dict[str, int]:
    """R3 and the counts of R4: lint attributes and markers per file."""
    counts: dict[str, int] = {}
    for path in files(root, ".rs"):
        rel = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8")
        attributes = "\n".join(ATTRIBUTE_RE.findall(text))
        if ALLOW_RE.search(attributes):
            faults.append(f"{rel}: an allow attribute (use expect with a reason)")
        n = 0
        for m in EXPECT_RE.finditer(attributes):
            body = m.group(1)
            if 'reason = "' not in body:
                faults.append(f"{rel}: an expect attribute without reason")
            lints = body.split("reason", 1)[0]
            n += len([x for x in re.split(r"[,\s]+", lints) if x and x != ""])
        n += len(MARKER_RE.findall(text))
        if n:
            counts[rel] = n
    for ext in (".c", ".h", ".go", ".js", ".mjs", ".ts"):
        for path in files(root, ext):
            n = len(MARKER_RE.findall(path.read_text(encoding="utf-8")))
            if n:
                counts[str(path.relative_to(root))] = n
    faults.extend(
        f"{path.relative_to(root)}: a noqa comment"
        for path in files(root, ".py")
        if NOQA in path.read_text(encoding="utf-8")
    )
    return counts


def check_r4(root: pathlib.Path, counts: dict[str, int], faults: list[str]) -> None:
    """R4: the counts equal tools/lint/baseline.txt."""
    base: dict[str, int] = {}
    for ln in significant((root / "tools" / "lint" / "baseline.txt").read_text(encoding="utf-8")):
        try:
            path, n = ln.rsplit(None, 1)
            count = int(n)
        except ValueError:
            faults.append(f"tools/lint/baseline.txt: invalid entry {ln}")
            continue
        if path in base or count <= 0:
            faults.append(f"tools/lint/baseline.txt: duplicate or nonpositive entry {ln}")
        base[path] = count
    if base != counts:
        faults.append(f"tools/lint/baseline.txt: lists {base}, the code has {counts}")


def run_ruff(root: pathlib.Path, paths: list[str]) -> subprocess.CompletedProcess[str] | None:
    """Run strict Ruff without a cache, or return None when Ruff or inputs are absent."""
    ruff = shutil.which("ruff")
    if ruff is None or not paths:
        return None
    # Validation must also work when the inherited cache path is not writable.
    argv = [
        ruff,
        "check",
        "--no-cache",
        "--config",
        "tools/lint/ruff.toml",
        "--output-format",
        "json",
        *paths,
    ]
    with tempfile.TemporaryFile() as out:
        actions = [(os.POSIX_SPAWN_DUP2, out.fileno(), 1)]
        old = pathlib.Path.cwd()
        os.chdir(root)
        try:
            pid = os.posix_spawn(ruff, argv, os.environ, file_actions=actions)
        finally:
            os.chdir(old)
        _, status = os.waitpid(pid, 0)
        out.seek(0)
        text = out.read().decode("utf-8")
    return subprocess.CompletedProcess(argv, os.waitstatus_to_exitcode(status), text, "")


def check_r5(root: pathlib.Path, faults: list[str]) -> None:
    """R5: the ruff baseline file and, when ruff is installed, its pairs."""
    text = (root / "tools" / "lint" / "ruff-baseline.toml").read_text(encoding="utf-8")
    lines = significant(text)
    if lines[:2] != ['extend = "ruff.toml"', "[lint.extend-per-file-ignores]"]:
        faults.append("tools/lint/ruff-baseline.toml: must hold extend and the per-file table only")
        return
    want = set()
    for ln in lines[2:]:
        m = re.fullmatch(r'"([^"]+)"\s*=\s*\[(.*)\]', ln)
        if not m:
            faults.append(f"tools/lint/ruff-baseline.toml: bad line {ln}")
            continue
        want |= {(m.group(1), c.strip().strip('"')) for c in m.group(2).split(",") if c.strip()}
    py = [
        str(p.relative_to(root))
        for d in ("tools", "tests")
        if (root / d).is_dir()
        for p in files(root / d, ".py")
    ]
    if (root / "java/ci-jdk.py").is_file():
        py.append("java/ci-jdk.py")
    res = run_ruff(root, py)
    if res is None:
        return
    if res.returncode not in (0, 1):
        faults.append("ruff: check failed: " + res.stderr.strip())
        return
    try:
        found = {
            (str(pathlib.Path(f["filename"]).resolve().relative_to(root.resolve())), f["code"])
            for f in json.loads(res.stdout or "[]")
        }
    except ValueError:
        faults.append("ruff: output is not JSON")
        return
    if found != want:
        faults.append(
            "tools/lint/ruff-baseline.toml: pairs differ: "
            f"ruff {sorted(found)}, file {sorted(want)}"
        )


def run(root: pathlib.Path) -> list[str]:
    """All checks; the list of faults."""
    faults: list[str] = []
    check_r1(root, faults)
    check_r2(root, faults)
    counts = count_exceptions(root, faults)
    check_r4(root, counts, faults)
    check_r5(root, faults)
    return faults


def self_test(root: pathlib.Path) -> list[str]:
    """R6: a copy passes, and fails after each of three faults."""
    out: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        base = pathlib.Path(tmp) / "copy"
        shutil.copytree(root, base, ignore=shutil.ignore_patterns("target", ".git", "node_modules"))
        if run(base):
            out.append("self-test: the clean copy fails")
        faults = [
            (
                "src/lib.rs",
                "#![forbid(unsafe_code)]",
                "#![forbid(unsafe_code)]\n#[allow(dead_code)]\nconst X: u8 = 0;",
            ),
            (
                "Cargo.toml",
                'pedantic = { level = "deny", priority = -1 }',
                'pedantic = { level = "warn", priority = -1 }',
            ),
            (
                "src/lib.rs",
                "#![forbid(unsafe_code)]",
                (
                    "#![forbid(unsafe_code)]\n"
                    '#[expect(clippy::unwrap_used, reason = "x")]\nconst Y: u8 = 0;'
                ),
            ),
        ]
        for rel, old, new in faults:
            path = base / rel
            orig = path.read_text(encoding="utf-8")
            path.write_text(orig.replace(old, new, 1), encoding="utf-8")
            if not run(base):
                out.append(f"self-test: the fault in {rel} ({new.splitlines()[-1][:40]}) passes")
            path.write_text(orig, encoding="utf-8")
    return out


def main() -> None:
    """Run the checks."""
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    faults = self_test(root) if "--self-test" in sys.argv[1:] else run(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        sys.exit(1)
    if "--self-test" in sys.argv[1:]:
        print("lint standard v1: self-test ok")
        return
    counts = count_exceptions(root, [])
    print(f"lint standard v1: ok, {sum(counts.values())} baseline exceptions")


if __name__ == "__main__":
    main()
