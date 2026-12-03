#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check positions and events against direct Rust results and C examples."""

import math
import struct
from dataclasses import astuple, is_dataclass

import pytest
import ricemath_sky as sky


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
    assert actual == [
        "sun_position 1.5732137487582 0.409079942063666 1.01624172756435",
        "sun_rise 2460482.654742879", "sun_transit 2460483.001340760",
        "sun_set 2460483.347923171", "twilight_rise none",
        "twilight_transit 2460483.001340760", "twilight_set none",
        "next_moon_quarter 2 2460483.548077075",
    ]
