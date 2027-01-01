"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file (or `all`); each function of the spec has rows in that file. Each
`pub fn` of a function module is in the `functions` list of exactly one spec of that module,
and each function of the fixture file is in a spec. A spec has status `implemented` exactly
when all its functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["time", "frames", "sun", "moon", "parallax", "refraction", "riseset", "illumination",
           "sun_events", "moon_events", "phases", "constellations", "whole_task", "batch"]
KEYS = [
    "name", "module", "status", "row", "functions", "signatures", "summary", "fixture",
    "formula", "range_note", "citations", "validation", "types",
]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the first-column keys of a fixture file, or None when the file is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }


def _module_index(lib: str) -> tuple[dict[str, str], list[str]]:
    """Return the pub-fn map and the faults for missing modules."""
    fns: dict[str, str] = {}
    errors: list[str] = []
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        source = path.read_text(encoding="utf-8")
        for name in re.findall(r"^pub fn (\w+)", source, re.MULTILINE):
            fns[name] = mod
    return fns, errors


def _listed_functions(
    where: pathlib.Path,
    functions_field: str,
    text: str,
    owner: dict[str, pathlib.Path],
) -> tuple[list[str], list[str]]:
    """Return the function list and its faults, recording each owner."""
    listed = [item.strip() for item in functions_field.strip("[]").split(",") if item.strip()]
    errors: list[str] = []
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for name in listed:
        if name in owner:
            errors.append(f"{where}: {name} is also in {owner[name]}")
        owner[name] = where
        if f"pub fn {name}<" not in text and f"pub fn {name}(" not in text:
            errors.append(f"{where}: signatures do not name pub fn {name}")
    return listed, errors


def _fixture_faults(
    where: pathlib.Path,
    fixture: str,
    listed: list[str],
    fixture_functions: set[str],
) -> list[str]:
    """Return fixture-field faults and record function names from the file."""
    errors: list[str] = []
    parts = fixture.split()
    if len(parts) != 2:
        errors.append(f"{where}: fixture must be '<file> <key>'")
        return errors
    found = keys_of(parts[0])
    if found is None:
        errors.append(f"{where}: fixture file {parts[0]} missing")
        return errors
    if parts[1] != "all" and parts[1] not in found:
        errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")
        return errors
    fixture_functions.update(found)
    errors += [
        f"{where}: {name} has no rows in {parts[0]}"
        for name in listed
        if name.removesuffix("_batch") not in found
    ]
    return errors


def _citation_faults(where: pathlib.Path, text: str) -> list[str]:
    """Return faults of citation read values and via lines."""
    errors: list[str] = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(read not in READ for read in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    via_reads = len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE))
    via_lines = len(re.findall(r"^\s+via:", text, re.MULTILINE))
    if via_reads != via_lines:
        errors.append(f"{where}: each citation with read: via needs a via: line")
    return errors


def _route_tests(where: pathlib.Path, text: str) -> tuple[list[str], list[str]]:
    """Return the test paths and a fault when routes O, X and P are incomplete."""
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    errors: list[str] = []
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return tests, errors


def _status_faults(
    where: pathlib.Path,
    spec: tuple[str, str, list[str]],
    tests: list[str],
    fns: dict[str, str],
) -> list[str]:
    """Return faults of status against existing functions and missing test files."""
    mod, status, listed = spec
    errors: list[str] = []
    exist = [fns.get(name) == mod for name in listed]
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but the functions in src/{mod}.rs "
            f"exist: {all(exist)}"
        )
    elif status == "implemented":
        errors += [
            f"{where}: test file {test} missing"
            for test in set(tests)
            if not (ROOT / test).is_file()
        ]
    return errors


def _check_spec(
    spec: pathlib.Path,
    fns: dict[str, str],
    owner: dict[str, pathlib.Path],
    fixture_functions: set[str],
) -> list[str]:
    """Return the faults of one spec, recording its functions as they are seen."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [key for key in KEYS if key not in top]
    if missing:
        return [f"{where}: missing keys {missing}"]
    name, mod, status = top["name"], top["module"], top["status"]
    errors: list[str] = []
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    listed, listed_errors = _listed_functions(where, top["functions"], text, owner)
    errors += listed_errors
    errors += _fixture_faults(where, top["fixture"], listed, fixture_functions)
    errors += _citation_faults(where, text)
    tests, route_errors = _route_tests(where, text)
    errors += route_errors
    errors += _status_faults(where, (mod, status, listed), tests, fns)
    return errors


def _plain_name(name: str) -> str:
    """Map `<name>_u`, `<name>_u_f32` or `<name>_propagate` to `<name>`; other names stay."""
    for suffix in ("_u_f32", "_propagate", "_u"):
        if name.endswith(suffix):
            return name[: -len(suffix)]
    return name


def main() -> None:
    """Check every spec and exit 1 when any fault is found."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns, errors = _module_index(lib)
    owner: dict[str, pathlib.Path] = {}
    fixture_functions: set[str] = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        errors += _check_spec(spec, fns, owner, fixture_functions)
    errors += [
        f"src/{mod}.rs: pub fn {name} is in no spec"
        for name, mod in fns.items()
        if name not in owner and _plain_name(name) not in owner
    ]
    errors += [
        f"tests/fixtures: function {name} is in no spec"
        for name in sorted(fixture_functions - {"function"})
        if name not in owner
    ]
    for error in errors:
        print(f"check_specs: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(specs)} specs, {len(owner)} functions, "
        f"{len(fns)} implemented, all consistent"
    )


if __name__ == "__main__":
    main()
