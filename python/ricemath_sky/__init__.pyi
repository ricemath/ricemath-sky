# Copyright (c) 2026 Kevin J. Rice

from dataclasses import dataclass

__all__ = ['CalendarDate', 'Equatorial', 'Horizontal', 'Nutation', 'InvalidInputError', 'NoConvergenceError', 'NoValueError', 'SkyError', 'LibraryNotFoundError', '__version__', 'calendar_date', 'delta_t', 'julian_day', 'angular_separation', 'mean_obliquity', 'nutation', 'tt_from_ut1', 'ut1_from_tt', 'ecliptic_to_equatorial', 'equatorial_to_horizontal', 'greenwich_apparent_sidereal_time', 'greenwich_mean_sidereal_time']
__version__", "calendar_date", "delta_t", "julian_day"]
__all__ += ["angular_separation", "mean_obliquity", "nutation", "tt_from_ut1", "ut1_from_tt"]
__all__ += ["ecliptic_to_equatorial", "equatorial_to_horizontal"]
__all__ += ["greenwich_apparent_sidereal_time", "greenwich_mean_sidereal_time"]
__version__: str

class SkyError(Exception):
    code: int
    kind: int
    kind_name: str
    position: int
    field: str
    reason: str

class InvalidInputError(SkyError, ValueError): ...
class NoValueError(SkyError, ArithmeticError): ...
class NoConvergenceError(SkyError, ArithmeticError): ...
class LibraryNotFoundError(OSError): ...

@dataclass(frozen=True)
class CalendarDate:
    year: int
    month: int
    day: float

@dataclass(frozen=True)
class Nutation:
    longitude: float
    obliquity: float

@dataclass(frozen=True)
class Equatorial:
    right_ascension: float
    declination: float

@dataclass(frozen=True)
class Horizontal:
    azimuth: float
    altitude: float

def calendar_date(jd: float) -> CalendarDate: ...
def delta_t(year: float) -> float: ...
def tt_from_ut1(jd_ut1: float, delta_t: float) -> float: ...
def ut1_from_tt(jd_tt: float, delta_t: float) -> float: ...
def mean_obliquity(jd_tt: float) -> float: ...
def nutation(jd_tt: float) -> Nutation: ...
def ecliptic_to_equatorial(longitude: float, latitude: float, obliquity: float) -> Equatorial: ...
def equatorial_to_horizontal(
    hour_angle: float,
    declination: float,
    latitude: float,
) -> Horizontal: ...
def greenwich_mean_sidereal_time(jd_ut1: float) -> float: ...
def greenwich_apparent_sidereal_time(jd_ut1: float, jd_tt: float) -> float: ...
def angular_separation(ra1: float, dec1: float, ra2: float, dec2: float) -> float: ...
def julian_day(year: int, month: int, day: float) -> float: ...
