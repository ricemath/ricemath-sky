#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check positions and events against direct Rust results and C examples."""

import math
import struct
from dataclasses import astuple, is_dataclass

import pytest
import ricemath_sky as sky


_CALLBACK_CODE = 1281


def test_c_example() -> None:
    """Match the position, phase and event output in docs/c-api.md."""
    jd, dt = sky.julian_day(2024, 6, 21.0), sky.delta_t(2024.5)
    tt = sky.tt_from_ut1(jd, dt)
    sun = sky.sun_position(tt)
    actual = [f"sun_position {sun.right_ascension:.15g} {sun.declination:.15g} {sun.distance:.15g}"]
    for prefix, events in (
        ("sun", sky.sun_rise_set(jd, dt, math.radians(51.48), 0.0)),
        ("twilight", sky.twilight(jd, dt, math.radians(51.48), 0.0, sky.Twilight.ASTRONOMICAL)),
    ):
        for name, value in zip(("rise", "transit", "set"), astuple(events), strict=True):
            actual.append(f"{prefix}_{name} " + ("none" if value is None else f"{value:.9f}"))
    quarter = sky.next_moon_quarter(tt)
    actual.append(f"next_moon_quarter {quarter.quarter.value} {quarter.jd_tt:.9f}")
    expected = [
        "sun_position 1.5732137487582 0.409079942063666 1.01624172756435",
        "sun_rise 2460482.654742879",
        "sun_transit 2460483.001340760",
        "sun_set 2460483.347923171",
        "twilight_rise none",
        "twilight_transit 2460483.001340760",
        "twilight_set none",
        "next_moon_quarter 2 2460483.548077075",
    ]
    if actual != expected:
        pytest.fail(f"C example differs: {actual}")


@pytest.mark.parametrize(
    "failure",
    [KeyError("body failed"), TypeError("wrong type"), SystemExit(4)],
)
def test_callback_failure(failure: BaseException) -> None:
    """Keep callback exceptions and the positioned native error in their cause."""

    def body(_jd_tt: float) -> sky.BodyState:
        raise failure

    with pytest.raises(type(failure)) as caught:
        sky.rise_transit_set(2460482.5, 74.0, 0.8, 0.0, body)
    cause = caught.value.__cause__
    if caught.value is not failure or not isinstance(cause, sky.InvalidInputError):
        pytest.fail("Callback exception or cause was lost")
    if (cause.code, cause.field) != (_CALLBACK_CODE, "body"):
        pytest.fail("Callback cause has incorrect detail")


def test_wrong_body_type() -> None:
    """Reject another return type before ctypes writes the body state."""
    with pytest.raises(TypeError, match="body must return BodyState") as caught:
        sky.rise_transit_set(2460482.5, 74.0, 0.8, 0.0, lambda _: None)
    cause = caught.value.__cause__
    if not isinstance(cause, sky.InvalidInputError) or cause.code != _CALLBACK_CODE:
        pytest.fail("Wrong return type lost its native cause")


@pytest.mark.parametrize(
    ("name", "args", "field"),
    [
        ("twilight", (2460482.5, 74.0, 0.8, 0.0, 3), "kind"),
        ("sun_rise_set", (2460482.5, 74.0, math.nan, 0.0), "latitude"),
        ("geocentric_observer", (math.nan, 0.0), "latitude"),
    ],
)
def test_invalid_input(name: str, args: tuple[float, ...], field: str) -> None:
    """Report the invalid C argument field for enum and nonfinite inputs."""
    with pytest.raises(sky.InvalidInputError) as caught:
        getattr(sky, name)(*args)
    if caught.value.field != field:
        pytest.fail(f"Incorrect field: {caught.value.field}")


# Hex patterns captured from one direct Rust core run, not Python or ctypes.
# The first callback input/state is read from the first rise_transit_set fixture row.
_BITS = """
sun_position 2451545.0
40139309bc94d9d8,401392ddcc212d34,3fef77433fb72060,4013a3206380780c,bfd9ba41d8c0d3e9;sun_position
2460482.5
3ff92b7c005c9542,3ff92b0207b46dcd,3ff04286a0668d8c,3ff92bd1d702eddd,3fda2e5db1dd79e9;moon_position
2451545.0
400f2e617087dbae,3fb71b021f44adc9,411890333fe27113,3f903ac241ff4770,400f2e3dc63e715f,400f0f1a4a73e091,bfc858638d67f6b3;moon_position
2460482.5
4011f26b2d24f34f,bfb447d717395bef,411776542fd41c96,3f90fdc15627debd,4011f266ba853161,4011d59a4eaf94cc,bfde8651da747430;geocentric_observer
0.0,0.0 0000000000000000,3ff0000000000000;geocentric_observer 0.9,1200.0
3fe8f465294a2b82,3fe3efad89d041ce;topocentric_equatorial 1.0,0.2,380000.0,0.8,20.0,2.0
3fefad134b3a2858,3fc83ec6abff4d34;topocentric_equatorial 5.0,-0.3,10000.0,-0.5,1000.0,1.0
4012c215ff352b9e,3f791505c030e6b8;refraction_from_apparent 0.1,1010.0,10.0
3f65130d39da69b3;refraction_from_apparent 1.5707963267948966,900.0,-5.0
0000000000000000;refraction_from_true 0.1,1010.0,10.0 3f64c1054bd27b56;refraction_from_true
-0.03490658503988659,900.0,-5.0 3f88f7b1854969bc;phase_angle 1.0,149597870.7,380000.0
40011d9925d87f3e;phase_angle 3.141592653589793,150000000.0,400000.0
3ca19a220348bb1a;illuminated_fraction 1.0 3fe8a51407da8346;illuminated_fraction
3.141592653589793 393377ce858a5d48;bright_limb_angle 1.0,0.2,2.0,0.3
401302d270999588;bright_limb_angle 5.0,-0.4,0.1,0.2 401120700ce04818;moon_illumination
2451545.0 3feff38db5baaf9c,4001206050230256,3fcd767f70462bbd;moon_illumination 2460482.5
4007345cff2a596e,3fcec62ac15f08ac,3fef8a3045323bdf;next_moon_quarter 2451545.0
0000000000000000,4142b42f21531abd;next_moon_quarter 2460482.5
4000000000000000,4142c5a1c62763bd;sun_rise_set 2460482.5,74.0,0.8,0.0
4142c5a15637aee4,4142c5a1802bef11,4142c5a1aa1fd181;sun_rise_set
2460482.5,74.0,1.5707963267948966,0.0 none,4142c5a1802bef11,none;moon_rise_set
2460482.5,74.0,0.8,0.0 4142c5a1ab3071a5,4142c5a1bff4bcf5,4142c5a14fec7175;moon_rise_set
2460482.5,74.0,1.5707963267948966,0.0 none,4142c5a1bff4bcf5,none;twilight
2460482.5,74.0,0.8,0.0,0 4142c5a152cd4ee9,4142c5a1802bef11,4142c5a1ad8a18b9;twilight
2460482.5,74.0,0.8,0.0,1 4142c5a14e353be7,4142c5a1802bef11,4142c5a1b221f6fb;twilight
2460482.5,74.0,1.5707963267948966,0.0,2 none,4142c5a1802bef11,none;rise_transit_set
2451544.5,63.86,0.0,0.0,1.0,0.3,-0.009890780871051864
4142b42c9065e0e9,4142b42cb0855b73,4142b42c50fe4e9b;rise_transit_set
2460482.5,74.0,1.0,0.0,0.0,1.4,0.0 none,4142c5a160066617,none
"""


@pytest.mark.parametrize("row", _BITS.replace("\n", " ").strip().split(";"))
def test_rust_bits(row: str) -> None:
    """Match two inputs per new function, including polar absent events."""
    name, arguments, expected = row.split()
    args = [float(value) for value in arguments.split(",")]
    if name == "twilight":
        args[-1] = int(args[-1])
    if name == "rise_transit_set":
        state = sky.BodyState(*args[4:])
        args = [*args[:4], lambda _: state]
    result = getattr(sky, name)(*args)
    if name == "next_moon_quarter" and not isinstance(result.quarter, sky.Quarter):
        pytest.fail("Quarter is not the public enum")
    values = astuple(result) if is_dataclass(result) else (result,)
    actual = ",".join("none" if v is None else struct.pack(">d", float(v)).hex() for v in values)
    if actual != expected:
        pytest.fail(f"Rust bits differ: {row}: {actual}")
