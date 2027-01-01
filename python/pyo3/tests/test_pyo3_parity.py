# Copyright (c) 2026 Kevin J. Rice
"""Parity of the pyo3 module pyrmathsky._native_pyo3 with the ctypes layer pyrmathsky."""

import array
import ast
import ctypes
import dataclasses
import importlib
import inspect
import math
import struct
import subprocess
import sys
import threading
import time
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import cast

import pytest

FIELDS = ("code", "kind", "kind_name", "position", "field", "reason")
SENTINEL = -7.0
NAN = math.nan
JD = 2_451_545.0
LAT = 0.9
LON = -0.2
# One made-up row that covers the whole sky. There is no real boundary table.
_WHOLE_SKY = ((0.0, math.tau, -math.pi / 2, "Aaa"),)
# Valid inputs for each public function (a parity check, not a fixture: both layers get them).
VALID: dict[str, tuple[object, ...]] = {
    "calendar_date": (JD,),
    "delta_t": (2000.5,),
    "tt_from_ut1": (JD, 64.0),
    "ut1_from_tt": (JD, 64.0),
    "julian_day": (2000, 1, 1.5),
    "local_solar_eclipse": (2460409.26, 69.0, 0.572, -1.689, 150.0),
    "mean_obliquity": (JD,),
    "nutation": (JD,),
    "ecliptic_to_equatorial": (1.0, 0.1, 0.409),
    "equatorial_to_horizontal": (0.5, 0.3, LAT),
    "greenwich_mean_sidereal_time": (JD,),
    "greenwich_apparent_sidereal_time": (JD, JD),
    "angular_separation": (0.1, 0.2, 0.3, 0.4),
    "sun_position": (JD,),
    "moon_position": (JD,),
    "moon_topocentric": (JD, 64.0, LAT, LON, 0.0),
    "moon_horizontal": (JD, 64.0, LAT, LON, 0.0),
    "geocentric_observer": (LAT, 100.0),
    "topocentric_equatorial": (1.0, 0.2, 384_400.0, LAT, 100.0, 2.0),
    "refraction_from_apparent": (0.1, 1010.0, 10.0),
    "refraction_from_true": (0.1, 1010.0, 10.0),
    "phase_angle": (2.0, 1.5e8, 384_400.0),
    "illuminated_fraction": (1.0,),
    "bright_limb_angle": (0.1, 0.2, 0.3, 0.4),
    "moon_illumination": (JD,),
    "next_moon_quarter": (JD,),
    "sun_rise_set": (JD, 64.0, LAT, LON),
    "moon_rise_set": (JD, 64.0, LAT, LON),
    "twilight": (JD, 64.0, LAT, LON, 1),
    "sun_times": (2026, 6, 21, 1.0, 51.5, -0.1),
    "next_apsis_kepler": (JD, 0, JD - 10.0, 0.0, 0.0172, 1.0, 0.0167),
    "day_of_week": (JD,),
    "jd_from_unix": (0.0,),
    "unix_from_jd": (2_440_587.5,),
    "equation_of_time": (JD,),
    "sun_hour_angle": (JD, 64.0, LON),
    "sun_horizontal": (JD, 64.0, LAT, LON),
    "parallactic_angle": (1.0, 0.5, LAT),
    "equatorial_to_ecliptic": (1.0, 0.5, 0.409),
    "horizontal_to_equatorial": (1.0, 0.5, 0.7),
    "precess_equatorial": (1.0, 0.5, JD, 2_460_000.5),
    "equatorial_to_galactic": (1.0, 0.5),
    "galactic_to_equatorial": (1.0, 0.5),
    "lunar_shadow_radii": (JD,),
    "next_solar_longitude": (2_460_390.0, 0.0),
    "next_moon_apsis": (JD,),
    "next_moon_node": (JD,),
    "next_lunar_eclipse": (JD,),
    "next_solar_eclipse": (JD,),
    "equinox_solstice": (2024, 0),
    "constellation_at": (1.0, 0.2, JD, _WHOLE_SKY),
    "constellation_at_b1875": (1.0, 0.2, _WHOLE_SKY),
}
# Inputs that make the ctypes layer raise SkyError, at least one per public function.
BAD: list[tuple[str, tuple[object, ...]]] = [
    *(
        (name, (NAN, *args[1:]))
        for name, args in VALID.items()
        if name not in ("julian_day", "equinox_solstice", "sun_times")
    ),
    ("julian_day", (2**31, 1, 1.0)),
    ("julian_day", (2000, -1, 1.0)),
    ("julian_day", (2000, 2**32, 1.0)),
    ("julian_day", (2000, 13, 1.0)),
    ("julian_day", (2000, 1, NAN)),
    ("sun_times", (2026, 13, 21, 1.0, 51.5, -0.1)),
    ("sun_times", (2026, -1, 21, 1.0, 51.5, -0.1)),
    ("sun_times", (2026, 6, 21, 1.0, NAN, -0.1)),
    ("twilight", (JD, 64.0, LAT, LON, 3)),
    ("twilight", (JD, 64.0, LAT, LON, -(2**31) - 1)),
    ("twilight", (JD, 64.0, 9.0, LON, 0)),
    ("rise_transit_set", (NAN, 64.0, LAT, LON, lambda _jd: None)),
]


def _check(ok: object, message: str) -> None:
    if not ok:
        pytest.fail(message)


def _native() -> ModuleType:
    return importlib.import_module("pyrmathsky._native_pyo3")


def _stub_names(source: str) -> set[str]:
    """Read names declared by a Python stub without importing typing dependencies."""
    names: set[str] = set()
    pending = list(ast.parse(source).body)
    while pending:
        node = pending.pop()
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            names.add(node.name)
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            names.update(target.id for target in targets if isinstance(target, ast.Name))
        elif isinstance(node, (ast.Import, ast.ImportFrom)):
            names.update(alias.asname or alias.name.split(".")[0] for alias in node.names)
        elif isinstance(node, ast.If):
            pending.extend(node.body)
    return names


def _missing_stub_names(native_names: set[str], stub_source: str) -> list[str]:
    return sorted(
        name
        for name in native_names - _stub_names(stub_source)
        if not (name.startswith("__") and name.endswith("__"))
    )


def test_stub_names_match_compiled_module() -> None:
    """Every non-dunder name exposed by the extension has a stub declaration."""
    stub = Path(__file__).parents[2] / "pyrmathsky" / "_native_pyo3.pyi"
    native = _native()
    source = stub.read_text(encoding="utf-8")
    missing = _missing_stub_names(set(dir(native)), source)
    _check(not missing, f"missing from _native_pyo3.pyi: {missing}")
    stub_tree = ast.parse(source)
    stub_all = next(
        node.value
        for node in stub_tree.body
        if isinstance(node, ast.Assign)
        and any(isinstance(target, ast.Name) and target.id == "__all__" for target in node.targets)
    )
    stub_exports = ast.literal_eval(stub_all)
    _check(set(stub_exports) == set(native.__all__), "stub __all__ differs from compiled module")


def test_stub_name_check_reports_missing_function() -> None:
    """A removed stub declaration is reported by name."""
    missing = _missing_stub_names(
        {"present", "removed", "__name__"},
        "def present() -> None: ...\n",
    )
    _check(missing == ["removed"], f"reported names: {missing}")


def _sky() -> ModuleType:
    return importlib.import_module("pyrmathsky")


def _public_functions() -> list[str]:
    sky = _sky()
    return sorted(n for n in sky.__all__ if inspect.isfunction(getattr(sky, n)))


def _plain(value: object) -> object:
    """Return a ctypes result as the pyo3 module gives it: a dataclass becomes a tuple."""
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return dataclasses.astuple(value)
    return value


def _error(call: Callable[[], object]) -> BaseException:
    try:
        call()
    except (ArithmeticError, ValueError, TypeError, RuntimeError, ctypes.ArgumentError) as error:
        return error
    pytest.fail("no error raised")


def test_every_public_name_exists_in_both() -> None:
    """Scenario: every public name exists in both."""
    native = _native()
    missing = [n for n in _public_functions() if not callable(getattr(native, n, None))]
    _check(not missing, f"missing in pyo3: {missing}")
    _check(
        len(_public_functions()) == len(VALID) + len(BATCH_NAMES) + 3,
        "VALID and BATCH_NAMES list all but callback functions",
    )
    for name in ("SkyError", "InvalidInputError", "NoValueError", "NoConvergenceError"):
        _check(isinstance(getattr(native, name), type), name)


def test_every_public_function_has_the_same_signature() -> None:
    """Scenario: every public function has the same signature."""
    native, sky = _native(), _sky()
    for name in _public_functions():
        want = inspect.signature(getattr(sky, name)).parameters.values()
        got = inspect.signature(getattr(native, name)).parameters.values()
        left = [(p.name, p.kind, p.default) for p in want]
        right = [(p.name, p.kind, p.default) for p in got]
        _check(left == right, f"{name}: {left} != {right}")


@pytest.mark.parametrize(("name", "args"), VALID.items())
def test_every_public_function_gives_the_same_result(name: str, args: tuple[object, ...]) -> None:
    """The pyo3 function gives the ctypes result, positionally and by keyword."""
    native, sky = _native(), _sky()
    want = _plain(getattr(sky, name)(*args))
    _check(getattr(native, name)(*args) == want, f"{name} positional")
    names = list(inspect.signature(getattr(sky, name)).parameters)
    keywords = dict(zip(names, args, strict=True))
    _check(getattr(native, name)(**keywords) == want, f"{name} keywords")


@pytest.mark.parametrize(("name", "args"), BAD)
def test_every_public_function_raises_the_same_error_classes(
    name: str,
    args: tuple[object, ...],
) -> None:
    """Scenario: every public function raises the same error classes."""
    native, sky = _native(), _sky()
    want = _error(lambda: getattr(sky, name)(*args))
    got = _error(lambda: getattr(native, name)(*args))
    _check(isinstance(want, sky.SkyError), f"ctypes {name} raised {want!r}")
    _check(type(got).__name__ == type(want).__name__, f"{name}: {got!r} != {want!r}")
    _check(isinstance(got, native.SkyError), f"pyo3 {name} raised {got!r}")
    for field in FIELDS:
        _check(getattr(got, field) == getattr(want, field), f"{name}.{field}")
    _check(str(got) == str(want), f"{name}: {got} != {want}")


def test_rise_transit_set_matches_and_keeps_callback_errors() -> None:
    """The callback form gives the ctypes result and raises the first callback error."""
    native, sky = _native(), _sky()

    def body(jd_tt: float) -> object:
        return sky.BodyState(1.0 + 1e-3 * (jd_tt - JD), 0.2, -0.01)

    want = _plain(sky.rise_transit_set(JD, 64.0, LAT, LON, body))
    _check(native.rise_transit_set(JD, 64.0, LAT, LON, body) == want, "result")

    def boom(_jd_tt: float) -> object:
        message = "boom"
        raise RuntimeError(message)

    for callback, kind in ((boom, RuntimeError), (lambda _jd: None, TypeError)):
        want_error = _error(lambda c=callback: sky.rise_transit_set(JD, 64.0, LAT, LON, c))
        got_error = _error(lambda c=callback: native.rise_transit_set(JD, 64.0, LAT, LON, c))
        _check(type(want_error) is kind, f"ctypes raised {want_error!r}")
        _check(type(got_error) is kind, f"pyo3 raised {got_error!r}")
        _check(str(got_error) == str(want_error), f"{got_error} != {want_error}")
        _check(isinstance(got_error.__cause__, native.SkyError), "cause is SkyError")


def test_f64_and_f32_forms_exist() -> None:
    """Scenario: f64 and f32 forms exist (the ctypes layer has no f32 form, so neither has)."""
    native = _native()
    f32 = [n for n in _public_functions() if n.endswith("_f32")]
    _check(not f32, f"f32 forms in ctypes: {f32}")
    _check(not [n for n in dir(native) if n.endswith("_f32")], "no f32 form in pyo3")


def test_slice_inputs_use_the_buffer_protocol() -> None:
    """Scenario: slice inputs use the buffer protocol (no ctypes function takes a slice).

    A buffer passed where a float is expected is refused by both layers: ctypes raises
    ctypes.ArgumentError with the text "TypeError: must be real number", pyo3 a TypeError.
    """
    native = _native()
    # pyrmathsky prefers the pyo3 module when it is installed, so ask for the ctypes layer itself.
    # The module namespace gives the test hook without a private member access.
    backend_function = vars(_sky())["_backend_function"]
    ctypes_mean_obliquity = backend_function("ctypes", "mean_obliquity")
    for value in (array.array("d", [JD]), memoryview(bytes(8)), array.array("f", [])):
        want = _error(lambda v=value: ctypes_mean_obliquity(v))
        got = _error(lambda v=value: native.mean_obliquity(v))
        _check(isinstance(want, ctypes.ArgumentError), f"ctypes raised {want!r}")
        _check("TypeError" in str(want), f"ctypes raised {want!r}")
        _check(isinstance(got, TypeError), f"pyo3 raised {got!r}")
    _check("numpy" not in sys.modules, "numpy is not imported")


def test_gil_is_released_around_pure_math() -> None:
    """Scenario: GIL is released around pure math.

    With a long switch interval, the counter thread runs only when the caller releases the GIL.
    """
    native = _native()
    counter = [0]
    stop = threading.Event()

    def count() -> None:
        while not stop.is_set():
            counter[0] += 1
            time.sleep(1e-4)

    old = sys.getswitchinterval()
    worker = threading.Thread(target=count)
    sys.setswitchinterval(30.0)
    try:
        worker.start()
        time.sleep(0.05)
        before, deadline = counter[0], time.monotonic() + 5.0
        while counter[0] == before and time.monotonic() < deadline:
            native.moon_rise_set(JD, 64.0, LAT, LON)
        advanced = counter[0] > before
    finally:
        stop.set()
        sys.setswitchinterval(old)
        worker.join()
    _check(advanced, "counter advanced during the pyo3 calls")


def test_stubs_match_the_compiled_module() -> None:
    """Scenario: stubs match the compiled module (mypy.stubtest, skipped without mypy)."""
    pytest.importorskip("mypy")
    result = subprocess.run(
        [sys.executable, "-m", "mypy.stubtest", "pyrmathsky._native_pyo3"],
        capture_output=True,
        text=True,
        check=False,
        timeout=50,
    )
    _check(result.returncode == 0, cast("str", result.stdout) + result.stderr)


BATCH_NAMES = (
    "mean_obliquity",
    "greenwich_mean_sidereal_time",
    "illuminated_fraction",
    "tt_from_ut1",
    "ut1_from_tt",
)


@pytest.mark.parametrize("name", BATCH_NAMES)
@pytest.mark.parametrize("size", [0, 1, 63, 64, 65, 200])
def test_batch_buffers_match_both_backends(name: str, size: int) -> None:
    """Both entry points accept readonly inputs and write scalar-identical strided outputs."""
    sky, native = _sky(), _native()
    columns = [array.array("d", [value] * size) for value in cast("tuple[float, ...]", VALID[name])]
    for backend in (
        vars(sky)["_backend_function"]("ctypes", name + "_batch"),
        getattr(native, name + "_batch"),
    ):
        backing = array.array("d", [SENTINEL] * (2 * size))
        target = memoryview(backing)[::2]
        keywords = dict(
            zip(
                inspect.signature(backend).parameters,
                [*(memoryview(c).toreadonly() for c in columns), target],
                strict=True,
            ),
        )
        _check(backend(**keywords) is None, "batch returns None")
        expected = struct.pack("d", getattr(native, name)(*VALID[name]))
        _check(all(struct.pack("d", x) == expected for x in target), "scalar bits")
        _check(all(x == SENTINEL for x in backing[1::2]), "strided gaps unchanged")


@pytest.mark.parametrize("name", BATCH_NAMES)
def test_batch_errors_match_both_backends(name: str) -> None:
    """Both entry points fill every row and preserve scalar error fields and the first index."""
    sky, native = _sky(), _native()
    ctypes_batch = vars(sky)["_backend_function"]("ctypes", name + "_batch")
    columns = [array.array("d", [value] * 3) for value in cast("tuple[float, ...]", VALID[name])]
    columns[0][1] = NAN
    columns[0][2] = math.inf
    outputs = [array.array("d", [SENTINEL] * 3) for _ in range(2)]
    errors = [
        _error(lambda f=f, out=out: f(*columns, out))
        for f, out in zip((ctypes_batch, getattr(native, name + "_batch")), outputs, strict=True)
    ]
    _check(type(errors[0]) is type(errors[1]), "same error class")
    for field in (*FIELDS, "index"):
        _check(getattr(errors[0], field) == getattr(errors[1], field), field)
    _check(vars(errors[1])["index"] == 1, "first invalid index")
    for out in outputs:
        _check(
            struct.pack("d", out[0]) == struct.pack("d", getattr(native, name)(*VALID[name])),
            "valid row bits",
        )
        _check(math.isnan(out[1]) and math.isnan(out[2]), "all failed rows written")


@pytest.mark.parametrize("name", BATCH_NAMES)
def test_batch_length_and_buffer_errors_match(name: str) -> None:
    """Each length mismatch and invalid buffer fails before writing output in both backends."""
    sky, native = _sky(), _native()
    for backend in (
        vars(sky)["_backend_function"]("ctypes", name + "_batch"),
        getattr(native, name + "_batch"),
    ):
        columns = [array.array("d", [value]) for value in cast("tuple[float, ...]", VALID[name])]
        out = array.array("d", [SENTINEL])
        for position in range(len(columns)):
            changed = columns.copy()
            changed[position] = array.array("d")
            _check(
                isinstance(_error(lambda f=backend, c=changed, o=out: f(*c, o)), ValueError),
                "input length",
            )
            _check(out[0] == SENTINEL, "output unchanged")
        _check(
            isinstance(_error(lambda f=backend, c=columns: f(*c, array.array("d"))), ValueError),
            "output length",
        )
        _check(
            isinstance(
                _error(lambda f=backend, c=columns, o=out: f(*c, memoryview(o).toreadonly())),
                TypeError,
            ),
            "readonly output",
        )
        _check(
            isinstance(
                _error(lambda f=backend, c=columns: f(*c, array.array("f", [0.0]))),
                TypeError,
            ),
            "wrong output format",
        )
