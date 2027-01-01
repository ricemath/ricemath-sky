#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Fresh route-O replay and boundary inventory through the ctypes binding (SVERIF F2)."""

import ast
import dataclasses
import functools
import inspect
import math
import re
import time
from collections.abc import Callable
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

# The split below keeps one order that both ruff configs accept.
# isort: split
import pyrmathsky as sky
from pyrmathsky import _errors, _native

if TYPE_CHECKING:
    import ctypes

_ROOT = Path(__file__).resolve().parents[2]
_POINTS = _ROOT / "tests/sverif/generated/fresh_points.tsv"
_INTEGER_ARGS = {
    "equinox_solstice": (0, 1),
    "julian_day": (0, 1),
    "gregorian_easter": (0,),
    "day_of_year": (0, 1, 2),
}
_MIN_COVERED, _MIN_ROWS, _TIME_LIMIT, _NO_VALUE = 25, 100, 5.0, 2
_FUNCTION_COUNT, _PYTHON_COUNT, _NO_CONVERGENCE = 55, 53, 3
_ROW_FUNCTIONS = ("constellation_at", "constellation_at_b1875")
# Buffers return None and fill arrays; their scalar-bit and error checks are in test_batch_buffers.py.
_BATCH_FUNCTIONS = (
    "greenwich_mean_sidereal_time_batch",
    "illuminated_fraction_batch",
    "mean_obliquity_batch",
    "tt_from_ut1_batch",
    "ut1_from_tt_batch",
)
_CONJUNCTION_ROWS = 77


def _expect(condition: object, message: str) -> None:
    """Fail the test with a message when the condition is false."""
    if not condition:
        raise AssertionError(message)


def _raises(error: type[Exception], call: Callable[[], object]) -> Exception:
    """Return the exception that the call raises; fail when it raises none of that type."""
    try:
        call()
    except error as raised:
        return raised
    raise AssertionError(error.__name__)


def _rows() -> list[list[str]]:
    """Read the generated oracle tuples, leaving out the separate extreme witness."""
    lines = _POINTS.read_text().splitlines()
    rows = [line.split("\t") for line in lines if line and not line.startswith(("#", "function\t"))]
    return [cells for cells in rows if cells[0] != "phase_angle_extreme"]


def _field(name: str, variant: str, args: list[float]) -> float:
    """Call one public function and return the field that the variant names, or NaN for no time."""
    values: list[object] = [*args]
    for index in _INTEGER_ARGS.get(name, ()):
        values[index] = int(args[index])
    if name == "twilight":
        values.append(["civil", "nautical", "astronomical"].index(variant.split("/", 1)[0]))
    if name == "rise_transit_set":
        state = sky.BodyState(*args[4:7])
        values = [*args[:4], lambda _jd: state]
    result = getattr(sky, name)(*values)
    field = variant.rsplit("/", maxsplit=1)[-1]
    if isinstance(result, tuple):
        result = result[("month", "day").index(field)]
    value = result if isinstance(result, (int, float)) else getattr(result, field)
    return math.nan if value is None else float(value)


def _rust_functions() -> dict[str, tuple[list[str], str]]:
    """Map each public Rust function to its argument names and Result value type."""
    pattern = re.compile(
        r"^pub (?:const )?fn (\w+)(?:<[^(]*>)?\((.*?)\)\s*->\s*Result<(.*?), Error>",
        re.MULTILINE | re.DOTALL,
    )
    found = {}
    for path in sorted((_ROOT / "src").glob("*.rs")):
        for name, params, result in pattern.findall(path.read_text()):
            found[name] = (re.findall(r"(?:^|,)\s*(\w+)\s*:", params), result)
    # Rust only until the Python task binds them (see docs/expansion/x0[34]-*.md).
    rust_only: tuple[str, ...] = ()
    for name in rust_only:
        _expect(found.pop(name, None) and not hasattr(sky, name), f"{name}: stale Rust-only name")
    # Bound by hand in _constellations.py (the rows are not a scalar table entry): names must agree.
    for name in _ROW_FUNCTIONS:
        params = found.pop(name)[0]
        _expect(list(inspect.signature(getattr(sky, name)).parameters) == params, name)
    return found


def _rust_fields(struct: str) -> list[str]:
    """Return the field names of one public Rust struct, in declaration order."""
    for path in sorted((_ROOT / "src").glob("*.rs")):
        body = re.search(
            rf"^pub struct {struct} \{{(.*?)^\}}",
            path.read_text(),
            re.MULTILINE | re.DOTALL,
        )
        if body:
            return re.findall(r"^\s*pub (\w+):", body[1], re.MULTILINE)
    raise AssertionError(struct)


def test_fresh_oracle_fields_through_ctypes() -> None:
    """Given fresh O tuples, when replayed by ctypes, then each field is within its bound."""
    started = time.perf_counter()
    rows = [c for c in _rows() if hasattr(sky, c[0])]
    for c in rows:
        got = _field(c[0], c[1], [float(x) for x in c[2:9] if x != "-"])
        delta = got - float(c[10])
        error = abs(math.atan2(math.sin(delta), math.cos(delta))) if c[13] == "tau" else abs(delta)
        _expect(error <= float(c[12]), f"{c[0]}/{c[1]}: {got}, error {error}")
    # Absent surfaces are a limitation of this recheck, never a defect (D5.17).
    _expect(len({c[0] for c in rows}) >= _MIN_COVERED and len(rows) > _MIN_ROWS, "coverage")
    _expect(time.perf_counter() - started < _TIME_LIMIT, "replay took 5 s or more")


def test_every_declared_operation_matches_names_order_and_shapes() -> None:
    """Given each ctypes operation, then argument names, order and result fields match.

    Units are part of the names (_km, _m, _hpa, _c, jd_tt, jd_ut1): equal names, equal units.
    """
    started = time.perf_counter()
    rust = _rust_functions()
    _expect(len(rust) == _FUNCTION_COUNT, f"{len(rust)} Rust functions")
    tree = ast.parse((_ROOT / "python/pyrmathsky/__init__.pyi").read_text())
    stubs: dict[str, ast.FunctionDef] = {}
    for n in tree.body:  # the plain signature comes first; the uncertain overload follows
        if isinstance(n, ast.FunctionDef) and n.name not in (
            *_ROW_FUNCTIONS,
            *_BATCH_FUNCTIONS,
            "_doc",
        ):
            stubs.setdefault(n.name, n)
    _expect(set(stubs) <= set(rust) and len(stubs) == _PYTHON_COUNT, "declared operations")
    lines = [line.split() for line in _native.FUNCTIONS.split(";")]
    table = {c[0]: c[1 : c.index(">")] for c in lines if ">" in c}
    callbacks = {"next_apsis_kepler", "next_apsis_search", "planet_transit_search"}
    _expect(
        set(table) == set(stubs) - callbacks - {"lunar_shadow_radii"},
        "ctypes table operations",
    )
    for name, stub in stubs.items():
        if name in callbacks:
            continue  # struct and callback arguments: checked by test_planet_events.py
        params, result = rust[name]
        declared = [a.arg for a in stub.args.args]
        _expect(declared == params, f"{name} stub arguments {declared}")
        _expect(list(inspect.signature(getattr(sky, name)).parameters) == params, name)
        if name == "lunar_shadow_radii":
            continue  # struct result: checked by test_extra_functions.py
        abi = [p.split(":")[0] for p in table[name] if p != "ctx:p"]
        _expect(abi == params, f"{name} ctypes arguments {abi}")
        returns = ast.unparse(stub.returns) if stub.returns else ""
        result, optional = re.subn(r"^Option<(\w+)>$", r"\1", result)
        wanted = {"f64": "float", "u32": "int"}.get(result, result) + " | None" * optional
        if name in ("tt_from_ut1", "ut1_from_tt"):
            wanted = "float | Fraction"  # the same name also returns exact time ratios
        _expect(returns == wanted, f"{name} returns {returns}")
        if result not in ("f64", "u32"):
            fields = [f.name for f in dataclasses.fields(getattr(sky, result))]
            _expect(fields == _rust_fields(result), f"{name} fields {fields}")
    _expect(time.perf_counter() - started < _TIME_LIMIT, "inventory took 5 s or more")


def test_crosswalk_lists_every_function_and_ctypes_status() -> None:
    """Given the D5.7 crosswalk, then each function has the true ctypes status."""
    report = (_ROOT / "docs/sverif/report.md").read_text()
    lines = report.split("## D5.7 crosswalk", 1)[1].splitlines()
    header = next(line for line in lines if line.startswith("| function"))
    columns = [c.strip() for c in header.strip("|").split("|")]
    rows = [[c.strip() for c in line.strip("|").split("|")] for line in lines if line[:3] == "| `"]
    _expect([r[0].strip("`") for r in rows] == sorted(_rust_functions()), "crosswalk functions")
    for row in rows:
        _expect(len(row) == len(columns), row[0])
        _expect(set(row[1:]) <= {"exposed", "missing", "deferred"}, row[0])
        status = "exposed" if hasattr(sky, row[0].strip("`")) else "missing"
        _expect(row[columns.index("ctypes")] == status, f"{row[0]} ctypes {status}")


def test_missing_library_path_raises_library_not_found(tmp_path: Path) -> None:
    """Given a library path that does not exist, then loading raises LibraryNotFoundError."""
    absent = tmp_path / "no-such-library.so"
    with pytest.MonkeyPatch.context() as patch:
        patch.setenv("RICEMATH_SKY_LIB", str(absent))
        error = _raises(sky.LibraryNotFoundError, _native.load)
    _expect(str(absent) in str(error) and isinstance(error.__cause__, OSError), str(error))


def test_no_convergence_status_maps_to_its_class() -> None:
    """Given C status 3, then the ctypes check raises NoConvergenceError."""
    detail: ctypes.Structure = _native.TYPES["error_detail"]()
    error = _raises(sky.NoConvergenceError, lambda: _errors.check(_NO_CONVERGENCE, detail))
    _expect(getattr(error, "kind_name", "") == "no_convergence", repr(error))


def test_signatures_errors_and_constants() -> None:
    """Given the declared signatures and NaN input, then names, error fields and classes match."""
    expected = {
        "calendar_date": ["jd"],
        "tt_from_ut1": ["jd_ut1", "delta_t"],
        "julian_day": ["year", "month", "day"],
        "rise_transit_set": ["jd_ut1_start", "delta_t", "latitude", "longitude", "body"],
        "twilight": ["jd_ut1_start", "delta_t", "latitude", "longitude", "kind"],
    }
    for name, params in expected.items():
        _expect(list(inspect.signature(getattr(sky, name)).parameters) == params, name)
    _expect(issubclass(sky.InvalidInputError, ValueError), "InvalidInputError base")
    _expect(issubclass(sky.NoValueError, ArithmeticError), "NoValueError base")
    _expect(issubclass(sky.LibraryNotFoundError, OSError), "LibraryNotFoundError base")
    for bad in (math.nan, math.inf, -math.inf):
        error = _raises(sky.InvalidInputError, lambda bad=bad: sky.phase_angle(0.7, bad, 1.0))
        if isinstance(error, sky.InvalidInputError):
            _expect((error.kind, error.position, error.code) == (1, 1, 513), repr(error))
            _expect(error.field == "sun_distance_km" and error.reason and error.kind_name, "text")


def test_absent_events_are_none_and_callback_errors_propagate() -> None:
    """Given polar day and failing callbacks, then absent times are None and errors pass."""
    events = sky.sun_rise_set(2451727.5, 64.0, math.pi / 2, 0.0)
    _expect(events.rise is events.set is None, "polar day events")

    def failing(_jd: float) -> sky.BodyState:
        raise LookupError

    call = functools.partial(sky.rise_transit_set, 2451727.5, 64.0, 0.5, 0.0)
    _raises(LookupError, lambda: call(failing))
    nan_state = sky.BodyState(math.nan, 0.0, 0.0)
    error = _raises(sky.NoValueError, lambda: call(lambda _jd: nan_state))
    _expect(isinstance(error, sky.NoValueError) and error.kind == _NO_VALUE, "NoValue kind")
    _expect(isinstance(error, sky.NoValueError) and error.reason, "NoValue reason")


def test_conjunction_oracle_through_ctypes() -> None:
    """Given independent conjunction references, then ctypes preserves the C9 bound."""
    rows = 0
    data = (_ROOT / "tests/sverif/generated/conjunction.tsv").read_text()
    for line in data.splitlines():
        if line.startswith(("#", "elongation")):
            continue
        elongation, sun, moon, expected, tolerance = map(float, line.split("\t"))
        got = sky.phase_angle(elongation, sun, moon)
        _expect(abs(got - expected) <= tolerance, f"{line}: {got}")
        rows += 1
    _expect(rows == _CONJUNCTION_ROWS, f"checked {rows} conjunction references")


def test_batch_signatures_match_rust_and_public_stub() -> None:
    """Given table calls, their slice parameters match the exported buffer signatures."""
    source = (_ROOT / "src/batch.rs").read_text()
    functions = re.findall(
        r"^pub fn (\w+)\((.*?)\) -> Result<\(\), BatchError>", source, re.MULTILINE | re.DOTALL
    )
    _expect({name for name, _ in functions} == set(_BATCH_FUNCTIONS), "batch inventory")
    tree = ast.parse((_ROOT / "python/pyrmathsky/__init__.pyi").read_text())
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    for name, parameters in functions:
        expected = re.findall(r"(?:^|,)\s*(\w+)\s*:", parameters)
        _expect(list(inspect.signature(getattr(sky, name)).parameters) == expected, name)
        _expect([arg.arg for arg in stubs[name].args.args] == expected, name + " stub")
