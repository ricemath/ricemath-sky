#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay native fixture rows through the public Python API with equal bits."""

import math
import os
import struct
from dataclasses import astuple, dataclass, is_dataclass
from pathlib import Path

import pytest

# The split below keeps one order that both ruff configs accept.
# isort: split
import pyrmathsky as sky

_FIELD_COUNT = 7
_FUNCTION_COUNT = 27
# The package namespace, so the test reaches the internal layer helpers by name.
_PACKAGE = vars(sky)


def from_bits(text: str) -> list[float]:
    """Decode comma-separated f64::to_bits hex words without decimal rounding."""
    return (
        []
        if text in ("", "-")
        else [struct.unpack(">d", bytes.fromhex(h))[0] for h in text.split(",")]
    )


def float_arguments(values: list[float]) -> list[float]:
    """Pass ordinary floating-point inputs unchanged."""
    return values.copy()


def calendar_arguments(values: list[float]) -> list[object]:
    """Convert the calendar's year and month to Python integers."""
    year, month, day = values
    return [int(year), int(month), day]


def twilight_arguments(values: list[float]) -> list[object]:
    """Convert twilight kind after longitude to a Python integer."""
    return [*values[:4], int(values[4])]


def body_arguments(values: list[float]) -> list[object]:
    """Supply a separate constant body callback for each replayed call."""
    state = sky.BodyState(*values[4:])

    def body(_jd_tt: float) -> sky.BodyState:
        return state

    return [*values[:4], body]


def scalar_result(result: float) -> list[float]:
    """Encode a scalar result in native call order."""
    return [result]


def struct_result(result: object) -> list[float]:
    """Encode public dataclass fields, including integers and Quarter, in order."""
    if not is_dataclass(result) or isinstance(result, type):
        pytest.fail("Expected a dataclass instance from the public API")
    return [float(value) for value in astuple(result)]


def event_result(result: sky.DayEvents) -> list[float]:
    """Encode optional times as NaNs followed by their three presence flags."""
    times = (result.rise, result.transit, result.set)
    return [math.nan if value is None else value for value in times] + [
        float(value is not None) for value in times
    ]


# Each entry specifies the public call, its argument decoder and its result encoder.
FUNCTIONS = {
    "julian_day": (sky.julian_day, calendar_arguments, scalar_result),
    "calendar_date": (sky.calendar_date, float_arguments, struct_result),
    "delta_t": (sky.delta_t, float_arguments, scalar_result),
    "tt_from_ut1": (sky.tt_from_ut1, float_arguments, scalar_result),
    "ut1_from_tt": (sky.ut1_from_tt, float_arguments, scalar_result),
    "mean_obliquity": (sky.mean_obliquity, float_arguments, scalar_result),
    "nutation": (sky.nutation, float_arguments, struct_result),
    "ecliptic_to_equatorial": (sky.ecliptic_to_equatorial, float_arguments, struct_result),
    "equatorial_to_horizontal": (sky.equatorial_to_horizontal, float_arguments, struct_result),
    "greenwich_mean_sidereal_time": (
        sky.greenwich_mean_sidereal_time,
        float_arguments,
        scalar_result,
    ),
    "greenwich_apparent_sidereal_time": (
        sky.greenwich_apparent_sidereal_time,
        float_arguments,
        scalar_result,
    ),
    "angular_separation": (sky.angular_separation, float_arguments, scalar_result),
    "sun_position": (sky.sun_position, float_arguments, struct_result),
    "moon_position": (sky.moon_position, float_arguments, struct_result),
    "geocentric_observer": (sky.geocentric_observer, float_arguments, struct_result),
    "topocentric_equatorial": (sky.topocentric_equatorial, float_arguments, struct_result),
    "refraction_from_apparent": (sky.refraction_from_apparent, float_arguments, scalar_result),
    "refraction_from_true": (sky.refraction_from_true, float_arguments, scalar_result),
    "phase_angle": (sky.phase_angle, float_arguments, scalar_result),
    "illuminated_fraction": (sky.illuminated_fraction, float_arguments, scalar_result),
    "bright_limb_angle": (sky.bright_limb_angle, float_arguments, scalar_result),
    "moon_illumination": (sky.moon_illumination, float_arguments, struct_result),
    "next_moon_quarter": (sky.next_moon_quarter, float_arguments, struct_result),
    "sun_rise_set": (sky.sun_rise_set, float_arguments, event_result),
    "moon_rise_set": (sky.moon_rise_set, float_arguments, event_result),
    "twilight": (sky.twilight, twilight_arguments, event_result),
    "rise_transit_set": (sky.rise_transit_set, body_arguments, event_result),
}


@dataclass(frozen=True)
class ReplayRow:
    """One native result and the exact arguments that produced it."""

    name: str
    row_id: str
    arguments: str
    code: int
    results: str
    field: str


def load_rows() -> tuple[list[ReplayRow], int]:
    """Read the gate's native output; missing input must fail rather than skip."""
    path = os.environ.get("RICEMATH_SKY_RESULTS")
    if not path:
        pytest.fail("RICEMATH_SKY_RESULTS must name the native fixture results file")
    rows = []
    end_counts = []
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if line.startswith("END "):
            end_counts.append(int(line[4:]))
            continue
        fields = line.split("\t")
        if len(fields) != _FIELD_COUNT or fields[0] != "R" or end_counts:
            pytest.fail(f"Invalid native fixture line: {line}")
        _, name, row_id, arguments, code, results, field = fields
        rows.append(ReplayRow(name, row_id, arguments, int(code), results, field))
    if len(end_counts) != 1:
        pytest.fail("Native fixture results must have exactly one END count")
    return rows, end_counts[0]


def compare_results(actual: list[float], expected: str) -> str | None:
    """Compare every bit, allowing NaN payload differences only for absent events."""
    wanted = from_bits(expected)
    if len(actual) != len(wanted):
        return f"result length {len(actual)} != {len(wanted)}"
    for index, (value, target) in enumerate(zip(actual, wanted, strict=True)):
        if math.isnan(value) and math.isnan(target):
            continue
        bits = struct.pack(">d", value).hex()
        target_bits = struct.pack(">d", target).hex()
        if bits != target_bits:
            return f"result[{index}] bits {bits} != {target_bits}"
    return None


BACKENDS = ("ctypes", "pyo3")


def error_classes() -> tuple[type[Exception], ...]:
    """Return the SkyError classes of both layers (the pyo3 one only when it is importable)."""
    native = _PACKAGE["_load_pyo3"]()
    classes: list[type[Exception]] = [sky.SkyError, _PACKAGE["_errors"].SkyError]
    if native is not None:
        classes.append(native.SkyError)
    return tuple(classes)


def replay_row(row: ReplayRow, backend: str | None = None) -> str | None:
    """Return a diagnostic on a mismatch; keep all call state local for thread replay.

    With no backend the public function runs; with "ctypes" or "pyo3" that layer's function runs.
    """
    if row.name not in FUNCTIONS:
        return "unknown function"
    function, decode, encode = FUNCTIONS[row.name]
    if backend is not None:
        function = _PACKAGE["_backend_function"](backend, row.name)
    try:
        result = function(*decode(from_bits(row.arguments)))
    except error_classes() as error:
        if error.code != row.code:
            return f"error code {error.code} != {row.code}"
        field = error.field or "-"
        return None if field == row.field else f"error field {field} != {row.field}"
    if row.code != 0:
        return f"success != error code {row.code}"
    return compare_results(encode(result), row.results)


@pytest.mark.parametrize("backend", BACKENDS)
def test_fixture_rows_replay(backend: str) -> None:
    """Given native R lines, replay all calls through one layer with equal codes, bits and fields.

    The fixture results are f64 bit patterns. Neither layer has an f32 form (python/pyo3 parity test
    test_f64_and_f32_forms_exist), so the f32 replay is the same f64 call path, checked bit for bit.
    """
    if backend == "pyo3" and _PACKAGE["_load_pyo3"]() is None:
        if os.environ.get("PYRMATHSKY_EXPECT_BACKEND") == "pyo3":
            pytest.fail(
                "PYRMATHSKY_EXPECT_BACKEND=pyo3 but pyrmathsky._native_pyo3 cannot be imported",
            )
        pytest.skip("pyrmathsky._native_pyo3 is not built here; the gate wheel step runs this case")
    rows, _ = load_rows()
    differences = []
    for row in rows:
        try:
            difference = replay_row(row, backend)
        except (TypeError, ValueError, OverflowError) as error:
            difference = f"{type(error).__name__}: {error}"
        if difference is not None:
            differences.append(f"{row.name} {row.row_id}: {difference}")
    if differences:
        pytest.fail(f"{len(differences)} replay differences:\n" + "\n".join(differences[:10]))


def test_every_function_covered() -> None:
    """Given native output, require all 27 adapters and an exact END row count."""
    rows, count = load_rows()
    seen = {row.name for row in rows}
    if seen != set(FUNCTIONS) or len(seen) != len(FUNCTIONS) or len(FUNCTIONS) != _FUNCTION_COUNT:
        pytest.fail(f"Expected all 27 functions; seen={sorted(seen)}, table={sorted(FUNCTIONS)}")
    if len(rows) != count:
        pytest.fail(f"R lines {len(rows)} != END {count}")


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, fail with its name instead of skipping replay."""
    monkeypatch.delenv("RICEMATH_SKY_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_SKY_RESULTS"):
        load_rows()
