# Copyright (c) 2026 Kevin J. Rice
"""Sunrise, sunset, twilights and day length of one clock day, in one call."""

from dataclasses import dataclass
from enum import IntEnum

from ._native import FUNCTIONS
from ._time_frames import _RESULTS, _bind

DayKind = IntEnum("DayKind", "NORMAL POLAR_DAY POLAR_NIGHT", start=0)


@dataclass(frozen=True)
class SunTimes:
    """The sun times of one clock day.

    Each time is in local clock hours from 0 to 24, or None when it does not happen that day.
    ``day_length`` is the time with the Sun up, in hours. ``kind`` is a ``DayKind``.
    ``delta_t`` is the delta T that was used, in seconds.

    Example: ``sun_times(year=2026, month=6, day=21, utc_offset_hours=1.0, latitude_deg=51.5,
    longitude_deg=-0.1).sunrise`` is about 4.717 (hours).
    """

    sunrise: float | None
    noon: float | None
    sunset: float | None
    civil_dawn: float | None
    civil_dusk: float | None
    nautical_dawn: float | None
    nautical_dusk: float | None
    astronomical_dawn: float | None
    astronomical_dusk: float | None
    day_length: float
    kind: DayKind
    delta_t: float


def _sun_times_record(*values: float) -> SunTimes:
    """Convert the nine values, the nine presence flags and the three scalars of the C record."""
    t = [v if flag else None for v, flag in zip(values[:9], values[9:18], strict=True)]
    return SunTimes(
        sunrise=t[0],
        noon=t[1],
        sunset=t[2],
        civil_dawn=t[3],
        civil_dusk=t[4],
        nautical_dawn=t[5],
        nautical_dusk=t[6],
        astronomical_dawn=t[7],
        astronomical_dusk=t[8],
        day_length=values[18],
        kind=DayKind(values[19]),
        delta_t=values[20],
    )


_RESULTS["sun_times_values"] = _sun_times_record
_line = next(x for x in FUNCTIONS.split(";") if x.split()[0] == "sun_times")
_name, *_inputs, _, _output = _line.split()
_params = tuple((n, t or "d") for n, _, t in (x.partition(":") for x in _inputs))
sun_times = _bind(_name, _params, _output)
_DOC = """Sunrise, noon, sunset, the three twilights and the day length of one day.

Inputs: year, month (1 to 12) and day of the local clock day; utc_offset_hours (local clock
minus UTC, with summer time in it); latitude_deg and longitude_deg in degrees (north and east
positive). Plain numbers only: a caller with measured inputs uses sun_rise_set_u and twilight_u.
Returns a SunTimes with times in local hours (None when absent), day_length in hours and
delta_t in seconds. Raises SkyError, naming the argument, when an input is outside its range.

Example: sun_times(year=2026, month=6, day=21, utc_offset_hours=1.0, latitude_deg=51.5,
longitude_deg=-0.1).sunrise is about 4.717.
"""
sun_times.__doc__ = _DOC  # noqa
