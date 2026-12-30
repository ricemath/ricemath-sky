#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint node perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

require_tool javac
require_tool java
require_tool javadoc
require_tool jar
require_tool dotnet

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "basics: the checker finds its faults, then the repository is clean"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "NOTICE: the compiled-in crate licence texts are current (python3 -I --check)"
python3 -I tools/third_party_notices.py --check

step "workflow files name no retired macOS runner (macos-13, macos-14)"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
let invalid = false;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/\bmacos-1[34]\b/.test(line)) {
        console.error(`gate: ERROR: ${folder}/${name}:${index + 1}: retired runner macos-13 or macos-14; use macos-15-intel or macos-15`);
        invalid = true;
      }
    }
  }
}
if (invalid) process.exit(1);
JS

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
let invalid = false;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/^\s*(?:-\s*)?uses\s*:/.test(line) &&
          !/^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        console.error(`gate: ERROR: ${folder}/${name}:${index + 1}: action must use a full commit hash and # TAG`);
        invalid = true;
      }
    }
  }
}
if (invalid) process.exit(1);
JS

step "npm.yml: tag-only publish in environment npm, manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
python3 -I tools/check_before_script_cd.py --self-test
python3 -I tools/check_before_script_cd.py

step "wheels.yml: py-v* tag trigger and the PyPI publish job"
node --input-type=module <<'JS'
import { readFileSync } from 'node:fs';
const file = '.github/workflows/wheels.yml';
const text = readFileSync(file, 'utf8');
const lines = text.split('\n');
const errors = [];
const need = (ok, message) => { if (!ok) errors.push(`${file}: ${message}`); };

need(/^\s*tags:\s*\['py-v\*'\]\s*$/m.test(text), "trigger must be tags ['py-v*']");
need(!/['"]?v\*['"]?\s*[\],]/.test(text.replace(/'py-v\*'/g, '')), 'a v* tag trigger must not remain');
need(/^\s*workflow_dispatch:\s*$/m.test(text), 'workflow_dispatch trigger is missing');

// The template builds each wheel with the maturin module (no maturin-action), in the pypa image or on the runner.
need(/maturin build --release --locked/.test(text), 'the wheels job must run maturin build --release --locked');
need(!/uses:\s*PyO3\/maturin-action@/.test(text), 'the wheels job must not use PyO3/maturin-action');

const start = lines.findIndex((line) => /^  publish:\s*$/.test(line));
need(start >= 0, 'job publish is missing');
let end = lines.length;
for (let i = start + 1; start >= 0 && i < lines.length; i++) {
  if (/^  \S/.test(lines[i])) { end = i; break; }
}
const block = start >= 0 ? lines.slice(start, end).join('\n') : '';
need(/^    needs:\s*(\[?\s*wheels\s*\]?)\s*$/m.test(block), 'publish must need the build job wheels');
need(/^    if:\s*startsWith\(github\.ref, 'refs\/tags\/py-v'\)\s*$/m.test(block), "publish must run only when github.ref starts with refs/tags/py-v");
need(/^    runs-on:\s*ubuntu-24\.04\s*$/m.test(block), 'publish must run on ubuntu-24.04');
need(/^      name:\s*pypi\s*$/m.test(block), 'publish environment must be pypi');
need(/^      url:\s*https:\/\/pypi\.org\/p\/pyrmathsky\s*$/m.test(block), 'publish environment url must be https://pypi.org/p/pyrmathsky');
need(/pyproject\.toml/.test(block) && /GITHUB_REF_NAME#py-v/.test(block), 'publish must check the pyproject version against the tag');
need(/pattern:\s*wheels-\*/.test(block) && /merge-multiple:\s*true/.test(block), 'publish must download the wheels-* artifacts merged');
need(/pyrmathsky-\*\)/.test(block), 'publish must check that every dist file starts with pyrmathsky-');
need(/^\s*-?\s*uses:\s*pypa\/gh-action-pypi-publish@[0-9a-f]{40} # \S/m.test(block), 'publish must use pypa/gh-action-pypi-publish');
need(/^\s*packages-dir:\s*dist\s*$/m.test(block), 'publish must set packages-dir: dist');
need(/^      id-token:\s*write\s*$/m.test(block), 'publish must have id-token: write');
const idTokenLines = lines.flatMap((line, index) => (/id-token\s*:/.test(line) ? [index] : []));
need(idTokenLines.length === 1 && idTokenLines[0] >= start && idTokenLines[0] < end, 'id-token may only be set in publish');
if (errors.length) {
  for (const message of errors) console.error(`gate: ERROR: ${message}`);
  process.exit(1);
}
JS

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PY'
import json
import pathlib
import re
import sys


def require(condition, message):
    if not condition:
        raise ValueError(message)


try:
    cff = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
    require(isinstance(zenodo, dict), ".zenodo.json must be an object")
    require(re.findall(r"^cff-version: (.+)$", cff, re.MULTILINE) == ["1.2.0"],
            "CITATION.cff must declare cff-version 1.2.0")
    titles = re.findall(r"^title: (.+)$", cff, re.MULTILINE)
    require(len(titles) == 1, "CITATION.cff must have one title")
    title = titles[0].strip()
    if title.startswith('"'):
        title = json.loads(title)
    elif title.startswith("'") and title.endswith("'"):
        title = title[1:-1].replace("''", "'")
    require(isinstance(title, str) and bool(title), "CITATION.cff title must not be empty")
    require(zenodo.get("title") == title, "release titles must match")
    require(re.findall(r"^license: (.+)$", cff, re.MULTILINE) == ['"MIT OR Apache-2.0"'],
            "CITATION.cff license must be MIT OR Apache-2.0")
    require(zenodo.get("license") == "MIT OR Apache-2.0",
            ".zenodo.json license must be MIT OR Apache-2.0")
    for field in ("orcid", "doi", "date-released"):
        values = re.findall(rf"^\s*(?:-\s*)?{field}:([^\n]*)$", cff, re.MULTILINE)
        require(all(value.strip() == '""' for value in values),
                f"CITATION.cff {field} must be absent or an empty string")
    for field in ("doi", "publication_date"):
        require(zenodo.get(field) == "", f".zenodo.json {field} must be an empty string")
    creators = zenodo.get("creators")
    require(isinstance(creators, list) and bool(creators), ".zenodo.json must have creators")
    require(all(isinstance(creator, dict) and creator.get("orcid") == "" for creator in creators),
            ".zenodo.json creator orcid must be an empty string")
except (OSError, ValueError, TypeError) as error:
    sys.exit(f"gate: ERROR: release files: {error}")
PY

step "Python package version equals the crate version"
python3 -I <<'PY'
import pathlib
import sys
import tomllib

try:
    crate = tomllib.loads(pathlib.Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    python = tomllib.loads(pathlib.Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
except (OSError, ValueError, KeyError) as error:
    sys.exit(f"gate: ERROR: package versions: {error!r}")
if python != crate:
    sys.exit(f"gate: ERROR: python/pyproject.toml version {python} differs from Cargo.toml version {crate}")
PY

step "crates.io package: file list and size"
python3 -I <<'PY'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Extra paths of the Cargo.toml include list that a test or the build reads.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


try:
    result = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                            capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"cargo package --list cannot run: {error}")
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not (path in ALLOWED or path in EXTRA or path.startswith(FOLDERS)
            or any(path.startswith(f"{extra.rstrip('/')}/") for extra in EXTRA)):
        fail(f"path is not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path is not in the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT} bytes")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: unpack it outside the repository and run its tests with no python3, node or git"
python3 -I - "$PWD" <<'PY'
import glob
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

repo = pathlib.Path(sys.argv[1])


def fail(message):
    sys.exit(f"gate: ERROR: package test: {message}")


# Until the shared number crate version of Cargo.toml is on the registry, the checked copy stands in.
patch = ["--config", f'patch.crates-io.ricemath-core.path="{repo}/vendor/generated/num-core"']
for old in glob.glob(str(repo / "target" / "package" / "ricemath-sky-*.crate")):
    os.remove(old)
done = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
                      capture_output=True, text=True, check=False)
if done.returncode != 0:
    fail(f"cargo package failed (exit {done.returncode}): {done.stderr.strip()}")
crates = glob.glob(str(repo / "target" / "package" / "ricemath-sky-*.crate"))
if len(crates) != 1:
    fail(f"expected exactly one .crate file, found {crates}")
work = pathlib.Path(tempfile.mkdtemp(prefix="sky-package-test-"))
try:
    unpack = work / "unpacked"
    unpack.mkdir()
    shutil.unpack_archive(crates[0], unpack, "gztar")
    folders = [d for d in unpack.iterdir() if d.is_dir()]
    if len(folders) != 1:
        fail(f"expected one folder in the package, found {folders}")
    # A new folder each time: make each file new, so that cargo builds again and bakes in the new path.
    for found in unpack.rglob("*"):
        os.utime(found)
    bindir = work / "bin"
    bindir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, bindir / tool)
    for tool in ("python3", "node", "git"):
        script = bindir / tool
        script.write_text(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        script.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(bindir)
    env["CARGO_TARGET_DIR"] = str(repo / "target" / "package-test")
    run = subprocess.run(["cargo", "test", "--offline", *patch], cwd=folders[0], env=env,
                         capture_output=True, text=True, check=False)
    if run.returncode != 0:
        print(run.stdout)
        print(run.stderr, file=sys.stderr)
        fail(f"cargo test failed in the unpacked package (exit {run.returncode})")
    total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", run.stdout, re.M))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "GitHub Actions pins: no old publish pin, every uses sha is 40 hex (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py


step "function tables: no row with a name and only empty cells (standard-library check)"
python3 -I tools/check_table_cells.py --self-test
python3 -I tools/check_table_cells.py

step "user text: no plan row, no task name in user pages or citations (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "source register: every public function has its entry and method, the written files match (standard-library check)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so that this file does not name it; the match is case-sensitive.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --no-cache --config tools/lint/ruff-baseline.toml java/ci-jdk.py $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo check with the minimum Rust version (rust-version of Cargo.toml)"
MSRV="$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
[ -n "$MSRV" ] || fail "Cargo.toml has no rust-version"
MSRV_TOOLCHAIN="$MSRV"
if [[ "$MSRV" =~ ^[0-9]+\.[0-9]+$ ]]; then MSRV_TOOLCHAIN="$MSRV.0"; fi
if rustup toolchain list | awk '{print $1}' | grep -q "^${MSRV_TOOLCHAIN}-"; then
  RUSTUP_TOOLCHAIN="$MSRV_TOOLCHAIN" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  echo "minimum Rust version check ran with Rust $MSRV_TOOLCHAIN"
elif [ "${CI:-}" = "true" ]; then
  fail "Rust $MSRV_TOOLCHAIN (rust-version in Cargo.toml) is not installed; CI=true makes this a fault"
else
  echo "NOT RUN: Rust $MSRV_TOOLCHAIN (rust-version in Cargo.toml) is not installed; the gate goes on"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-sky-capi
mkdir -p target/capi
step "C library: parts list and pkg-config file, example built with pkg-config flags"
SBOM_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-sky-capi "$SBOM_TMP/capi.cdx.json"
test -s "$SBOM_TMP/capi.cdx.json"
PC_TMP=$(mktemp -d)
mkdir -p "$PC_TMP/include" "$PC_TMP/lib"
cp capi/include/*.h "$PC_TMP/include/"
cp target/release/libricemath_sky_capi.so "$PC_TMP/lib/"
python3 -I tools/c_pkg_config.py "$PC_TMP" ricemath_sky_capi
PKG_CONFIG_PATH="$PC_TMP/lib/pkgconfig" cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$PC_TMP/lib/pkgconfig" pkg-config --cflags --libs ricemath_sky_capi) -o "$PC_TMP/example"
LD_LIBRARY_PATH="$PC_TMP/lib" "$PC_TMP/example" > /dev/null
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/sverif_recheck.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/capi/sverif-recheck
target/capi/sverif-recheck
target/capi/smoke
step "SVERIF F2: fresh independent oracle and output preservation through C"
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync, execFile } from 'node:child_process';
import { performance } from 'node:perf_hooks';
const started = performance.now();
const compileObject = (source, object) => new Promise((resolve, reject) => execFile('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', 'capi/include', '-c', source, '-o', object], {timeout: 60000}, error => error ? reject(error) : resolve()));
const header = readFileSync('capi/include/ricemath_sky.h', 'utf8') + '\n' + readFileSync('capi/include/ricemath_sky_uncertain.h', 'utf8');
const seen = new Set();
const probes = ['#include "ricemath_sky.h"', '#include <assert.h>', '#include <math.h>', '#include <string.h>',
  'static int32_t body(void *ctx, double tt, rm_sky_body_state *out) { assert(isfinite(tt)); *out = *(rm_sky_body_state *)ctx; return 0; }\n' +
  // Shared checks keep each generated probe small, so the C compile stays inside the time limit.
  'static void ok(int32_t code, const rm_sky_error_detail *d, double got, double want, double tol, int tau) { double delta = got - want; assert(code == 0); assert(d->code == 0 && d->field[0] == 0 && d->reason[0] == 0); assert(isfinite(got)); assert((tau ? fabs(atan2(sin(delta), cos(delta))) : fabs(delta)) <= tol); }\n' +
  'static void err(int32_t code, int32_t want, const rm_sky_error_detail *d, const char *field) { assert(rm_sky_error_kind(code) == 1); assert(code == want); assert(d->code == code); assert(strcmp(d->field, field) == 0); assert(d->reason[0] != 0); }\n' +
  'static void same(const void *a, const void *b, size_t n) { assert(memcmp(a, b, n) == 0); }',
  'int main(void) {'];
let count = 0;
for (const line of readFileSync('tests/sverif/generated/fresh_points.tsv', 'utf8').split('\n')) {
  if (!line || line.startsWith('#') || line.startsWith('function\t')) continue;
  const c = line.split('\t');
  const [name, variant] = c;
  if (name === 'phase_angle_extreme') continue;
  const args = c.slice(2, 9).filter(x => x !== '-');
  if (name === 'twilight') args.push(String(['civil', 'nautical', 'astronomical'].indexOf(variant.split('/')[0])));
  const signature = header.match(new RegExp(`int32_t rm_sky_${name}\\(([^;]+)\\);`));
  assert.ok(signature, name);
  const parameters = signature[1].split(',').map(x => x.trim());
  const inputs = [], outputs = [], floatInputs = [];
  let declarations = 'rm_sky_error_detail detail; memset(&detail, 1, sizeof detail);';
  for (const parameter of parameters) {
    const [type, field] = parameter.replace('*', ' *').split(/\s+/);
    if (field === '*detail') continue;
    if (field === 'body') {
      declarations += `rm_sky_body_state state = {${args.slice(4).join(',')}};`;
      inputs.push('body');
    } else if (field === '*ctx') {
      inputs.push('&state');
    } else if (field.startsWith('*')) {
      const local = field.slice(1);
      declarations += `${type} ${local}; memset(&${local}, 0x5a, sizeof ${local});`;
      outputs.push({type, local});
    } else {
      if (type === 'double') floatInputs.push({index: inputs.length, field});
      const literal = args[inputs.length];
      assert.ok(literal !== undefined, `${name}: ${field}`);
      inputs.push(`(${type})(${literal})`);
    }
  }
  const call = values => `rm_sky_${name}(${[...values, ...outputs.map(x => `&${x.local}`), '&detail'].join(',')})`;
  const field = variant.split('/').at(-1);
  const value = outputs.length === 1 ? (outputs[0].type.startsWith('rm_sky_') ? `out.${field}` : 'out') : field;
  probes.push(`{ ${declarations} int32_t code = ${call(inputs)}; ok(code, &detail, (double)(${value}), (${c[10]}), (${c[12]}), ${c[13] === 'tau' ? 1 : 0}); }`);
  count++;
  if (!seen.has(name)) {
    for (const {index, field} of floatInputs) {
      // Exercise all six invalid-value/suffix combinations without unrolling C code.
      const bad = 'bad[case_index / 2]';
      const invalid = [...inputs];
      for (const input of floatInputs) {
        if (input.index === index) invalid[input.index] = bad;
        else if (input.index > index) invalid[input.index] = `(case_index % 2 ? ${bad} : ${inputs[input.index]})`;
      }
      const snapshots = outputs.map(x => `${x.type} saved_${x.local}; memcpy(&saved_${x.local}, &${x.local}, sizeof ${x.local});`).join('');
      const unchanged = outputs.map(x => `same(&saved_${x.local}, &${x.local}, sizeof ${x.local});`).join('');
      probes.push(`{ const double bad[] = {NAN, INFINITY, -INFINITY}; for (size_t case_index = 0; case_index < 6; case_index++) { ${declarations} ${snapshots} int32_t code = ${call(invalid)}; err(code, ${256*(index+1)+1}, &detail, "${field}"); ${unchanged} } }`);
    }
  }
  seen.add(name);
}
assert.equal(seen.size, 50);
const preamble = probes.slice(0, 5).join('\n');
const bodies = probes.slice(6);
const parts = 4;
const per = Math.ceil(bodies.length / parts);
const objects = [];
const compiles = [];
let mainSource = "";
for (let k = 0; k < parts; k++) {
  const chunk = bodies.slice(k * per, (k + 1) * per);
  if (!chunk.length) continue;
  // Compile each probe separately to bound the compiler's per-function work.
  const functions = chunk.map((probe, i) => `static void probe_${i}(void) ${probe}`);
  const calls = chunk.map((_, i) => `probe_${i}();`);
  writeFileSync(`target/capi/sverif-fresh-${k}.c`, `${preamble}\n${functions.join('\n')}\nint sverif_part_${k}(void) {\n(void)body; (void)ok; (void)err; (void)same;\n${calls.join('\n')}\nreturn 0; }\n`);
  mainSource += `int sverif_part_${k}(void);\n`;
  objects.push(`target/capi/sverif-fresh-${k}.o`);
  compiles.push(compileObject(`target/capi/sverif-fresh-${k}.c`, `target/capi/sverif-fresh-${k}.o`));
  // Match the gate's two-job CPU limit instead of competing with every part at once.
  if (compiles.length === 2) {
    await Promise.all(compiles);
    compiles.length = 0;
  }
}
mainSource += `int main(void) {\n${objects.map((_, k) => `sverif_part_${k}();`).join('\n')}\nreturn 0; }\n`;
writeFileSync('target/capi/sverif-fresh.c', mainSource);
compiles.push(compileObject('target/capi/sverif-fresh.c', 'target/capi/sverif-fresh-main.o'));
await Promise.all(compiles);
execFileSync('cc', [...objects, 'target/capi/sverif-fresh-main.o', 'target/release/libricemath_sky_capi.a', '-ldl', '-lpthread', '-lm', '-o', 'target/capi/sverif-fresh'], {stdio: 'inherit', timeout: 20000});
execFileSync('target/capi/sverif-fresh', [], {stdio: 'inherit', timeout: 20000});
const elapsed = performance.now() - started;
assert.ok(elapsed < 20000, `fresh C verification took ${elapsed} ms`);
console.log(`SVERIF fresh C: ${seen.size} operations, ${count} fields plus per-input sentinel/error checks, ${elapsed.toFixed(1)} ms`);
JS

step "COBOL: GnuCOBOL 3 or later, fixture replay, C comparison and the README example"
bash cobol/tests/run.sh
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-sky-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_sky_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_sky_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; marker = 0; next }
     block && /^```$/ { exit }
     block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Java: Java 22 FFM, header coverage, fixture replay, callbacks, threads and user page"
python3 -I java/generate.py --check
mkdir -p target/java target/java-doc
javac -J-XX:-UsePerfData -parameters --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/sky/*.java java/src/test/java/com/ricemath/sky/*.java
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/java/reference
for test in BindingTest UncertainCoreTest MeasuredOverloadTest NativeComparisonTest PageTest LoaderTest PackagingTest; do
  java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -Dricemath.sky.lib="$PWD/target/release/libricemath_sky_capi.so" -cp target/java "com.ricemath.sky.$test"
done
step "Java jar: bundled native library and fixture replay without loader overrides"
java_platform=$(python3 - <<'PYJAVA'
import platform
os_name = {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}[platform.system()]
arch = {"x86_64": "x86_64", "amd64": "x86_64", "aarch64": "aarch64", "arm64": "aarch64"}[platform.machine().lower()]
print(os_name + "-" + arch)
PYJAVA
)
mkdir -p "target/java-jar/native/$java_platform" target/java-jar/META-INF
cp target/release/libricemath_sky_capi.so "target/java-jar/native/$java_platform/"
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java-jar/META-INF/
javac -J-XX:-UsePerfData --release 22 -Xlint:all -Werror -d target/java-jar java/src/main/java/com/ricemath/sky/*.java
jar --create --file target/ricemath-sky.jar -C target/java-jar com -C target/java-jar native -C target/java-jar META-INF
env -u RICEMATH_SKY_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/ricemath-sky.jar:target/java com.ricemath.sky.BindingTest
javadoc -J-XX:-UsePerfData --release 22 -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/sky/*.java

step "C#: build without a package source, format check, header coverage, fixture replay, callbacks, threads and user page"
python3 -I csharp/generate.py --check
dotnet restore csharp/tests/RiceMath.Sky.Tests.csproj -nologo -v q
dotnet build csharp/tests/RiceMath.Sky.Tests.csproj -nologo -v q --no-restore -warnaserror
dotnet format csharp/tests/RiceMath.Sky.Tests.csproj --verify-no-changes --no-restore
RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" dotnet target/csharp/bin/RiceMath.Sky.Tests/Debug/net10.0/RiceMath.Sky.Tests.dll

step "C#: NuGet package with the C library, replayed from a local folder with no library variable"
case "$(uname -m)" in aarch64|arm64) csharp_rid=linux-arm64 ;; *) csharp_rid=linux-x64 ;; esac
rm -rf target/nuget-native target/nupkg
mkdir -p "target/nuget-native/$csharp_rid/native"
cp target/release/libricemath_sky_capi.so "target/nuget-native/$csharp_rid/native/"
dotnet pack csharp/src/RiceMath.Sky.csproj -c Release -nologo -v q -p:NativeDir="$PWD/target/nuget-native" -o target/nupkg
python3 -I csharp/pack-check.py "$csharp_rid"
bash csharp/package-tests/run.sh
bash csharp/pack.sh

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-sky-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_sky_wasm.wasm target/wasm/ricemath_sky_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_sky_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-sky-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_sky_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/js/sverif_recheck.mjs target/wasm/ricemath_sky_wasm.wasm
node wasm/tests/measured.mjs target/wasm/ricemath_sky_wasm.wasm
node wasm/tests/sun_times.mjs target/wasm/ricemath_sky_wasm.wasm
CARGO_OFFLINE=1 node --test wasm/tests/readme.mjs

step "SVERIF F2: fresh independent oracle through wasm F64 and Sky"
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { load, SkyError } from './wasm/js/sky.js';
const started = performance.now();
const sky = await load(readFileSync('target/wasm/ricemath_sky_wasm.wasm'));
const seen = new Set();
let comparisons = 0;
const camel = text => text.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
for (const line of readFileSync('tests/sverif/generated/fresh_points.tsv', 'utf8').split('\n')) {
  if (!line || line.startsWith('#') || line.startsWith('function\t')) continue;
  const c = line.split('\t');
  const [name, variant] = c;
  if (name === 'phase_angle_extreme') continue; // F1 has a separate known-failure witness.
  const args = c.slice(2, 9).filter(x => x !== '-').map(Number);
  const field = variant.split('/').at(-1);
  if (name === 'twilight') args.push(['civil', 'nautical', 'astronomical'].indexOf(variant.split('/')[0]));
  const check = value => {
    const delta = value - Number(c[10]);
    const error = c[13] === 'tau' ? Math.abs(Math.atan2(Math.sin(delta), Math.cos(delta))) : Math.abs(delta);
    assert.ok(Number.isFinite(value) && error <= Number(c[12]), `${name}/${variant}: ${value}, error ${error}, bound ${c[12]}`);
    comparisons++;
  };
  if (name === 'rise_transit_set') {
    const event = sky.riseTransitSet(...args.slice(0, 4), () => ({rightAscension: args[4], declination: args[5], standardAltitude: args[6]}));
    check(event[field]);
  } else {
    const value = sky.f64[name](...args);
    check(typeof value === 'number' ? value : value[field]);
    const member = camel(name);
    if (typeof sky[member] === 'function') {
      const paired = sky[member](...args);
      check(typeof paired === 'number' ? paired : paired[camel(field)]);
    }
  }
  seen.add(name);
}
assert.equal(seen.size, 50);
for (const [name, args, field, position] of [
  ['phase_angle', [NaN, -1, -1], 'elongation', 0],
  ['phase_angle', [0.7, NaN, -1], 'sun_distance_km', 1],
  ['phase_angle', [0.7, 1, NaN], 'moon_distance_km', 2],
]) {
  assert.throws(() => sky.f64[name](...args), error => error instanceof SkyError && error.kind === 1 && error.field === field && error.position === position && error.reason.length > 0);
}
const absent = sky.sunRiseSet(2451727.5, 64, Math.PI / 2, 0);
assert.equal(absent.rise, null);
assert.equal(absent.set, null);
const numeric = sky.f64.sun_rise_set(2451727.5, 64, Math.PI / 2, 0);
assert.equal(numeric.has_rise, 0);
assert.equal(numeric.has_set, 0);
assert.ok(Number.isNaN(numeric.rise) && Number.isNaN(numeric.set));
assert.throws(() => sky.call('sverif_unknown', []), error => error instanceof SkyError && error.kind === 100);
const elapsed = performance.now() - started;
assert.ok(elapsed < 5000, `fresh wasm verification took ${elapsed} ms`);
console.log(`SVERIF fresh wasm: ${seen.size} operations, ${comparisons} field comparisons, ${elapsed.toFixed(1)} ms`);
JS

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_sky_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; marker = 0; next }
     block && /^```$/ { exit }
     block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual
diff -u target/capi/example.expected target/wasm/example.expected

step "Go: uncertainty forms cover the C header (coverage test) and the user page is current"
cargo test --offline --locked $J --test go_uncertainty_coverage
python3 tools/gen_go_uncertainty_docs.py --check

step "Ada: uncertainty forms cover the C header (coverage test) and the user page is current"
cargo test --offline --locked $J --test ada_uncertainty_coverage
python3 tools/gen_ada_uncertainty_docs.py --check

step "JavaScript, Excel, Fortran: uncertainty forms cover the C header (coverage test)"
cargo test --offline --locked $J --test uncertainty_coverage_js_excel_fortran

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$original" "$copy" || fail "Go fixture copy $copy differs from $original"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$tmp/go.tar"
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/sky \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "Python: ruff check and ruff format --check (python/)"
ruff check --no-cache --config python/ruff.toml --select ALL python && ruff format --no-cache --config python/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-sky-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" RICEMATH_SKY_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: wheel build (maturin, pyo3 + ctypes layers), install and replay"
if command -v maturin >/dev/null 2>&1; then
  mkdir -p target/wheels target/wheel-run python/pyrmathsky/_lib
  find target/wheels -maxdepth 1 -name '*.whl' -delete
  # The ctypes layer of the wheel carries the C library (python/.gitignore keeps it out of git).
  cp target/release/libricemath_sky_capi.so python/pyrmathsky/_lib/
  bash tools/python/stage_licences.sh
  CARGO_TARGET_DIR="$PWD/target/pyo3" maturin build --quiet --release --offline --locked --compatibility linux \
    --interpreter python3 --manifest-path python/pyo3/Cargo.toml --out target/wheels
  wheels=$(find target/wheels -maxdepth 1 -name 'pyrmathsky-0.1.2-cp311-abi3-*.whl' | sort)
  [ "$(printf '%s\n' "$wheels" | grep -c .)" = 1 ] || fail "expected exactly one pyrmathsky-0.1.2-cp311-abi3-*.whl, found: $wheels"
  python3 -I tools/python/check_wheel_licences.py target/wheels || fail "a wheel in target/wheels lacks the licence files"
  # Read the whole list first: with pipefail, an early exit of "grep -q" in a pipe breaks the writer.
  listing=$(python3 -m zipfile -l "$wheels")
  grep -q 'pyrmathsky/_native_pyo3\.abi3\.so' <<<"$listing" || fail "wheel has no pyrmathsky/_native_pyo3.abi3.so: $wheels"
  grep -q 'pyrmathsky/_lib/.*ricemath_sky_capi' <<<"$listing" || fail "wheel has no pyrmathsky/_lib/ C library: $wheels"
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "$wheels"
  (
    cd target/wheel-run
    unset RICEMATH_SKY_LIB PYTHONPATH
    venv="$(cd ../wheel-venv && pwd)"
    case $(../wheel-venv/bin/python -c 'import pyrmathsky; print(pyrmathsky.__file__)') in
      "$venv"/*) ;;
      *) fail "pyrmathsky was not imported from the wheel virtual environment" ;;
    esac
    [ "$(../wheel-venv/bin/python -c 'import pyrmathsky; print(pyrmathsky.BACKEND)')" = pyo3 ] || fail "the installed wheel does not use pyrmathsky._native_pyo3"
    PYRMATHSKY_WHEEL="$OLDPWD/$wheels" PYRMATHSKY_EXPECT_BACKEND=pyo3 PYTHONDONTWRITEBYTECODE=1 RICEMATH_SKY_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      ../wheel-venv/bin/python -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )
else
  echo "SKIPPED: maturin is not installed"
fi
step "Python: pyo3 crate python/pyo3 (fmt, clippy, build, import and pytest)"
PYO3_MANIFEST=python/pyo3/Cargo.toml
cargo fmt --manifest-path "$PYO3_MANIFEST" --check
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo clippy --offline --locked $J --manifest-path "$PYO3_MANIFEST" --release --all-targets -- -D warnings
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo build --offline --locked $J --manifest-path "$PYO3_MANIFEST" --release
mkdir -p target/pyo3-site
cp -R python/pyrmathsky target/pyo3-site/
cp target/pyo3/release/lib_native_pyo3.so target/pyo3-site/pyrmathsky/_native_pyo3.abi3.so
PYTHONPATH=target/pyo3-site PYTHONDONTWRITEBYTECODE=1 RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests

step "Python: keep.rs lists every exported C function (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check
step "Python: pyo3 crate checks with the free-threaded feature and the normal Python"
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo check --offline --locked $J --manifest-path "$PYO3_MANIFEST" --no-default-features --features free-threaded
step "Python: source package (contents, install with no built C library, replay)"
if command -v maturin >/dev/null 2>&1; then
  python3 -I - <<'PY'
import pathlib
import shutil

shutil.rmtree("target/sdist-out", ignore_errors=True)
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    shutil.copy(name, pathlib.Path("python") / name)
PY
  bash tools/python/build_sdist.sh target/sdist-out
  python3 -I - <<'PY'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path("target/sdist-out").glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: expected one source package, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = tar.getnames()
top = names[0].split("/")[0]
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
bad = [n for n in names if n.endswith(banned)]
if bad:
    sys.exit(f"gate: ERROR: built files in the source package: {bad}")
for need in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
             "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if f"{top}/{need}" not in names:
        sys.exit(f"gate: ERROR: {need} is not in the source package")
PY
  bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
else
  fail "maturin is not installed (needed for the source package check)"
fi
python3 -I -c 'import pathlib; [pathlib.Path("python", n).unlink(missing_ok=True) for n in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")]'

step "Perl: perl -c and podchecker (perl/)"
for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort); do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  podchecker -warnings -warnings "$f"
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc --severity 3 $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
if grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include=Makefile.PL | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "FAIL: a '## no critic' line has no named policy and ' -- ' reason"; exit 1
fi
step "Perl: perltidy -st shows no change"
for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-sky-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-sky-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" RICEMATH_SKY_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "R: the install section of r/README.md works with no variable set (clean library folder)"
r_install_lib="$(mktemp -d)"
env -u RICEMATH_SKY_LIB_DIR -u RICEMATH_SKY_INCLUDE_DIR R CMD INSTALL --no-docs -l "$r_install_lib" r \
  || fail "R CMD INSTALL r (README install section) failed"
rm -rf "$r_install_lib"
step "R: package installs and testthat replays the fixture results (r/)"
RICEMATH_SKY_RESULTS="$PWD/target/perl/fixture_results.tsv" bash r/tests/run.sh
step "Perl: standalone CPAN tarball builds and tests outside the repository"
PERL_SA_SRC=$(mktemp -d)
PERL_SA_RUN=$(mktemp -d)
cp -R perl/. "$PERL_SA_SRC/"
(cd "$PERL_SA_SRC" && perl Makefile.PL && make distcheck && make dist && make distmeta)
test -s "$PERL_SA_SRC/Math-RiceMath-Sky-v0.1.2.tar.gz" || fail "Math-RiceMath-Sky-v0.1.2.tar.gz was not made"
tar -xzf "$PERL_SA_SRC/Math-RiceMath-Sky-v0.1.2.tar.gz" -C "$PERL_SA_RUN"
PERL_SA_LIB="$PWD/target/release/libricemath_sky_capi.so"
test -f "$PERL_SA_LIB" || fail "built C library is missing: $PERL_SA_LIB"
(cd "$PERL_SA_RUN/Math-RiceMath-Sky-v0.1.2" && perl Makefile.PL && RICEMATH_SKY_LIB="$PERL_SA_LIB" make test)

step "MATLAB: generated files match the C header"
MATLAB_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
printf 'MATLAB generation: %ss\n' "$((SECONDS - MATLAB_START))"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
MATLAB_START=$SECONDS
if grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^[:space:]]'; then
  echo "FAIL: mh:ignore_style requires a reason"; exit 1
fi
if grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);'; then
  echo "FAIL: pragma Justify requires a metric and reason"; exit 1
fi
if command -v mh_style >/dev/null 2>&1; then mh_style matlab; fi
if command -v mh_lint >/dev/null 2>&1; then mh_lint matlab; fi
if command -v mh_metric >/dev/null 2>&1; then mh_metric --ci matlab; fi
printf 'MATLAB miss_hit: %ss\n' "$((SECONDS - MATLAB_START))"
step "MATLAB: MEX gateway C lint"
MATLAB_START=$SECONDS
if command -v mkoctfile >/dev/null 2>&1; then
  MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  MATLAB_OCT_INC=$(mkoctfile -p OCTINCLUDEDIR)
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$MATLAB_OCT_INC" -c matlab/src/mex_core.c -o /dev/null
  if command -v clang-tidy >/dev/null 2>&1; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_OCT_INC"; fi
  if command -v cppcheck >/dev/null 2>&1; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC -I "$MATLAB_OCT_INC" matlab/src/mex_core.c; fi
fi
printf 'MATLAB C lint: %ss\n' "$((SECONDS - MATLAB_START))"
step "MATLAB: mkoctfile --mex build and Octave tests"
MATLAB_START=$SECONDS
if command -v octave >/dev/null 2>&1 && command -v mkoctfile >/dev/null 2>&1; then
  cargo build --offline --locked $J --release -p ricemath-sky-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sky_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-sky-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_SKY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
printf 'MATLAB build/tests: %ss\n' "$((SECONDS - MATLAB_START))"

step "Excel: generated _U sources are current"
python3 -I tools/gen_excel_uncertain.py --check
python3 -I tools/gen_xll_uncertain.py --check
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
EXCEL_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: node or excel/tools/addin.mjs missing"
fi
step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null 2>&1; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else
    echo "SKIPPED: @types/node missing (Excel test types)"
  fi
else
  echo "SKIPPED: tsc missing"
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Validate exceptions even when the optional lint tools are absent.
if grep -rn 'eslint-disable' excel --include='*.ts' --include='*.js' --include='*.mjs' | grep -vE '^[^:]+:[0-9]+:[[:space:]]*// eslint-disable-next-line [@A-Za-z0-9_./-]+(,[[:space:]]*[@A-Za-z0-9_./-]+)* -- [^[:space:]].*$'; then
  echo "FAIL: eslint-disable requires named rules and ' -- <reason>'"; exit 1
fi
if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  echo "SKIPPED: eslint or typescript-eslint missing"
fi
if command -v prettier >/dev/null 2>&1; then
  prettier --config excel/package.json --check excel
else
  echo "SKIPPED: prettier missing"
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: node, excel/manifest.xml or excel/tools/addin.mjs missing"
fi
step "Excel: custom functions under Node over the wasm module"
if command -v node >/dev/null 2>&1 && [ -f target/wasm/ricemath_sky_wasm.wasm ]; then
  cargo run --offline --locked $J --quiet -p ricemath-sky-wasm --example fixture_results -- --excel > target/wasm/excel_results.tsv
  RICEMATH_SKY_WASM="$PWD/target/wasm/ricemath_sky_wasm.wasm" RICEMATH_SKY_RESULTS="$PWD/target/wasm/excel_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else
  echo "SKIPPED: node or wasm target missing"
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1 && command -v tsc >/dev/null 2>&1; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: node, tsc or excel/tools/addin.mjs missing"
fi
printf 'Excel steps: %ss\n' "$((SECONDS - EXCEL_START))"

XLL_START=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc; XLL_TARGET=x86_64-pc-windows-gnu
xll_skip_reason() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "$XLL_CC is missing"; return 0; fi
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || echo "Rust target $XLL_TARGET is not installed"
}
xll_skip() { local tag=SKIPPED; echo "XLL step $tag: $1"; }
XLL_SKIP=$(xll_skip_reason)
XLL_WARN="-Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
XLL_FLAGS="-std=c11 -O2 -static-libgcc $XLL_WARN -Werror -Icapi/include -Iexcel-xll/src"
XLL_LIB="$PWD/target/$XLL_TARGET/release/libricemath_sky_capi.a"
step "XLL: capi static library (windows-gnu)"
if [ -n "$XLL_SKIP" ]; then xll_skip "$XLL_SKIP"; else
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sky-capi
fi
step "XLL: cross build with -Werror"
if [ -n "$XLL_SKIP" ]; then xll_skip "$XLL_SKIP"; else
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-sky-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1 || true)
  if [ -z "$XLL_NATIVE" ]; then XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"; fi
  # shellcheck disable=SC2086
  "$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_sky.xll && "$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/docs.c "$XLL_LIB" $XLL_NATIVE -lm -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if [ -n "$XLL_SKIP" ]; then xll_skip "$XLL_SKIP"; else
  XLL_MINGW_INC="$(dirname "$(dirname "$(command -v "$XLL_CC")")")/x86_64-w64-mingw32/include"
  if ! command -v clang-tidy >/dev/null 2>&1 || [ ! -d "$XLL_MINGW_INC" ]; then xll_skip "clang-tidy or the mingw include folder is missing"; else
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -isystem "$XLL_MINGW_INC" -std=c11 -Icapi/include -Iexcel-xll/src
  fi
  if ! command -v cppcheck >/dev/null 2>&1; then xll_skip "cppcheck is missing"; else cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -I capi/include -I excel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c; fi
fi
step "XLL: UDF harness under wine"
if [ -n "$XLL_SKIP" ]; then xll_skip "$XLL_SKIP"
elif ! command -v wine >/dev/null 2>&1; then xll_skip "wine is missing"
else
  cargo run --offline --locked $J --quiet -p ricemath-sky-wasm --example fixture_results -- --excel > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_sky.xll target/xll/fixture_results.tsv tests/fixtures
fi
printf 'XLL steps: %ss\n' "$((SECONDS - XLL_START))"

# Ada: the AUnit tests are built in a new folder and run; a missing gprbuild or AUnit,
# a build error or a failed test fails this step (no SKIPPED).
step "Ada: AUnit tests built in a clean folder and run from ada/ (ada/run_tests.sh)"
/bin/bash ada/run_tests.sh

# Ada coding rules (gnatcheck). The tool lives in a folder that is not on the default PATH.
# Not found: SKIPPED (the GitHub runner has none). Found: any exit code other than 0 fails,
# and the findings (gnatcheck.out in the object folder) or the tool messages are printed.
step "Ada: coding rules (gnatcheck, ada/gnatcheck.rules)"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
if ! command -v gnatcheck >/dev/null 2>&1; then
  SKIP_WORD=SKIPPED; echo "$SKIP_WORD: gnatcheck"
else
  mkdir -p target
  GC_OBJ=$(mktemp -d "$PWD/target/ada-gnatcheck-XXXXXX")
  GC_STATUS=0
  (cd ada && RICEMATH_ADA_OBJ="$GC_OBJ" gnatcheck -P ricemath_sky.gpr -j2 -rules -from=gnatcheck.rules) \
    >"$GC_OBJ/tool.log" 2>&1 || GC_STATUS=$?
  if [ "$GC_STATUS" != 0 ]; then
    if [ -f "$GC_OBJ/lib/gnatcheck.out" ]; then cat "$GC_OBJ/lib/gnatcheck.out"; fi
    cat "$GC_OBJ/tool.log"
    fail "gnatcheck exited with status $GC_STATUS"
  fi
  echo "gnatcheck: no findings"
fi

# Fortran: every test of fortran/test built and run with fpm (a missing tool fails, no SKIPPED).
step "Fortran: all tests of fortran/test (replay, uncertain, functions; tools/fortran/run_uncertain.sh)"
/bin/bash fortran/run_tests.sh

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: plain words, Languages line, footer, no project text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

printf '\nGATE GREEN\n'
