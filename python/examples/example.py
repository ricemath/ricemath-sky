#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Compute midsummer events at Greenwich and show an invalid month's detail."""

import math
import sys

import ricemath_sky as sky


def event(name: str, jd: float | None) -> None:
    """Write an optional event time in the C example's format."""
    sys.stdout.write(f"{name} none\n" if jd is None else f"{name} {jd:.9f}\n")


def main() -> None:
    """Run the same calculations and formatting as the C example."""
    jd = sky.julian_day(2024, 6, 21.0)
    sys.stdout.write(f"julian_day {jd:.9f}\n")
    delta = sky.delta_t(2024.5)
    sys.stdout.write(f"delta_t {delta:.9f}\n")
    tt = sky.tt_from_ut1(jd, delta)
    sys.stdout.write(f"tt_from_ut1 {tt:.9f}\n")
    sun = sky.sun_position(tt)
    sys.stdout.write(
        f"sun_position {sun.right_ascension:.15g} {sun.declination:.15g} {sun.distance:.15g}\n",
    )
    latitude = 51.48 * (math.pi / 180.0)
    events = sky.sun_rise_set(jd, delta, latitude, 0.0)
    event("sun_rise", events.rise)
    event("sun_transit", events.transit)
    event("sun_set", events.set)
    events = sky.twilight(jd, delta, latitude, 0.0, sky.Twilight.ASTRONOMICAL)
    event("twilight_rise", events.rise)
    event("twilight_transit", events.transit)
    event("twilight_set", events.set)
    quarter = sky.next_moon_quarter(tt)
    sys.stdout.write(f"next_moon_quarter {int(quarter.quarter)} {quarter.jd_tt:.9f}\n")
    try:
        sky.julian_day(2024, 13, 1.0)
    except sky.InvalidInputError as error:
        sys.stdout.write(
            f"error {error.code} {error.kind} {error.kind_name} {error.position} {error.field}\n",
        )


if __name__ == "__main__":
    main()
