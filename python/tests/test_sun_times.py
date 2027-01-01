# Copyright (c) 2026 Kevin J. Rice
"""sun_times: the worked examples, the Rust bits, and the error that names the argument."""

import asyncio
import math
import shutil
import struct
import subprocess
from pathlib import Path
from typing import Any

import pytest

# isort: split
import pyrmathsky as sky


def _ok(condition: object) -> None:
    """Raise AssertionError when the condition is false."""
    if not condition:
        raise AssertionError


ROOT = Path(__file__).resolve().parents[2]
LONDON = {
    "year": 2026,
    "month": 6,
    "day": 21,
    "utc_offset_hours": 1.0,
    "latitude_deg": 51.5,
    "longitude_deg": -0.1,
}
TROMSO = LONDON | {"month": 12, "latitude_deg": 69.65, "longitude_deg": 18.96}


def test_london_example() -> None:
    """Given the London example, when sun_times is called, then the fields agree to 1e-4 hour."""
    t = sky.sun_times(**LONDON)
    want = {
        "sunrise": 4.717027, "noon": 13.037207, "sunset": 21.357295, "day_length": 16.640268,
        "civil_dawn": 3.921063, "civil_dusk": 22.153225, "nautical_dawn": 2.677480,
        "nautical_dusk": 23.396688,
    }  # fmt: skip
    for name, value in want.items():
        _ok(getattr(t, name) == pytest.approx(value, abs=1e-4))
    _ok(t.astronomical_dawn is None)
    _ok(t.astronomical_dusk is None)
    _ok(t.kind == sky.DayKind.NORMAL)


def test_polar_night_example() -> None:
    """Given the Tromso example, when sun_times is called, then there is no sunrise or sunset."""
    t = sky.sun_times(**TROMSO)
    _ok((t.sunrise, t.sunset, t.day_length) == (None, None, 0))
    _ok(t.kind == sky.DayKind.POLAR_NIGHT)
    _ok(t.noon == pytest.approx(11.7034, abs=1e-4))
    _ok(t.civil_dawn == pytest.approx(9.520183, abs=1e-4))
    _ok(t.civil_dusk == pytest.approx(13.886392, abs=1e-4))
    _ok(t.nautical_dawn == pytest.approx(7.778023, abs=1e-4))
    _ok(t.nautical_dusk == pytest.approx(15.628532, abs=1e-4))
    _ok(t.astronomical_dawn == pytest.approx(6.471635, abs=1e-4))
    _ok(t.astronomical_dusk == pytest.approx(16.934894, abs=1e-4))


def test_record_is_frozen_and_positional_call_works() -> None:
    """Given a result, when a field is set, then it fails; positional and keyword calls agree."""
    t = sky.sun_times(**LONDON)
    with pytest.raises(AttributeError):
        t.sunrise = 0.0  # type: ignore[misc]
    _ok(sky.sun_times(*LONDON.values()) == t)


@pytest.mark.parametrize(
    ("change", "field"),
    [
        ({"month": 13}, "month"),
        ({"month": -1}, "month"),
        ({"day": 40}, "day"),
        ({"utc_offset_hours": math.nan}, "utc_offset_hours"),
        ({"latitude_deg": 91.0}, "latitude_deg"),
        ({"latitude_deg": math.nan}, "latitude_deg"),
        ({"longitude_deg": math.inf}, "longitude_deg"),
    ],
)
def test_invalid_input_names_the_argument(change: dict[str, Any], field: str) -> None:
    """Given an invalid input, when called, then SkyError names the argument."""
    with pytest.raises(sky.InvalidInputError) as caught:
        sky.sun_times(**LONDON | change)
    _ok(caught.value.field == field)


async def _rust_bits_output() -> str:
    """Run the fixed Rust example command without a shell and return its stdout."""
    command = [
        shutil.which("nice") or "nice",
        "-n",
        "10",
        shutil.which("cargo") or "cargo",
        "run",
        "--offline",
        "--locked",
        "--quiet",
        "-j",
        "2",
        "--example",
        "sun_times_bits",
    ]
    child = await asyncio.create_subprocess_exec(
        *command,
        cwd=ROOT,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(child.communicate(), timeout=60)
    except TimeoutError as error:
        child.kill()
        stdout, stderr = await child.communicate()
        raise subprocess.TimeoutExpired(command, 60, output=stdout, stderr=stderr) from error
    if child.returncode:
        raise subprocess.CalledProcessError(
            child.returncode,
            command,
            output=stdout.decode(),
            stderr=stderr.decode(),
        )
    return stdout.decode()


def test_same_bits_as_rust() -> None:
    """Given each example, when Python and Rust run, then the numbers have the same bits."""
    out = asyncio.run(_rust_bits_output())
    rows = [[int(x) for x in line.split()] for line in out.splitlines()]
    for row, args in zip(rows, (LONDON, TROMSO), strict=True):
        t = sky.sun_times(**args)
        values = (
            t.sunrise,
            t.noon,
            t.sunset,
            t.civil_dawn,
            t.civil_dusk,
            t.nautical_dawn,
            t.nautical_dusk,
            t.astronomical_dawn,
            t.astronomical_dusk,
            t.day_length,
            float(t.kind),
            t.delta_t,
        )
        got = [
            (1 << 64) - 1 if v is None else struct.unpack("<Q", struct.pack("<d", v))[0]
            for v in values
        ]
        got[10] = int(t.kind)
        _ok(got == row)
