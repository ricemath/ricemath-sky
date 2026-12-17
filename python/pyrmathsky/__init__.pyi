# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum

from . import _events

__version__: str
BACKEND: str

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
def constellation_at(
    right_ascension: float,
    declination: float,
    jd_tt: float,
    boundaries: Sequence[tuple[float, float, float, str | bytes]],
) -> str | None: ...
def constellation_at_b1875(
    right_ascension: float,
    declination: float,
    boundaries: Sequence[tuple[float, float, float, str | bytes]],
) -> str | None: ...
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

class Quarter(IntEnum):
    NEW = 0
    FIRST_QUARTER = 1
    FULL = 2
    LAST_QUARTER = 3

class Twilight(IntEnum):
    CIVIL = 0
    NAUTICAL = 1
    ASTRONOMICAL = 2

@dataclass(frozen=True)
class SunPosition:
    true_longitude: float
    apparent_longitude: float
    distance: float
    right_ascension: float
    declination: float

@dataclass(frozen=True)
class MoonPosition:
    longitude: float
    latitude: float
    distance: float
    parallax: float
    apparent_longitude: float
    right_ascension: float
    declination: float

@dataclass(frozen=True)
class ObserverPosition:
    rho_sin: float
    rho_cos: float

@dataclass(frozen=True)
class MoonIllumination:
    elongation: float
    phase_angle: float
    illuminated_fraction: float

@dataclass(frozen=True)
class MoonQuarter:
    quarter: Quarter
    jd_tt: float

class BodyState(_events.BodyState): ...
class DayEvents(_events.DayEvents): ...

def sun_position(jd_tt: float) -> SunPosition: ...
def moon_position(jd_tt: float) -> MoonPosition: ...
def geocentric_observer(latitude: float, height_m: float) -> ObserverPosition: ...
def topocentric_equatorial(
    right_ascension: float,
    declination: float,
    distance_km: float,
    latitude: float,
    height_m: float,
    local_sidereal_time: float,
) -> Equatorial: ...
def moon_topocentric(
    jd_ut1: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> Equatorial: ...
def moon_horizontal(
    jd_ut1: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> Horizontal: ...
def refraction_from_apparent(
    altitude: float,
    pressure_hpa: float,
    temperature_c: float,
) -> float: ...
def refraction_from_true(altitude: float, pressure_hpa: float, temperature_c: float) -> float: ...
def phase_angle(elongation: float, sun_distance_km: float, moon_distance_km: float) -> float: ...
def illuminated_fraction(phase_angle: float) -> float: ...
def bright_limb_angle(
    sun_right_ascension: float,
    sun_declination: float,
    moon_right_ascension: float,
    moon_declination: float,
) -> float: ...
def moon_illumination(jd_tt: float) -> MoonIllumination: ...
def next_moon_quarter(jd_tt: float) -> MoonQuarter: ...
def sun_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> DayEvents: ...
def moon_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> DayEvents: ...
def twilight(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    kind: Twilight | int,
) -> DayEvents: ...
def rise_transit_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    body: Callable[[float], BodyState],
) -> DayEvents: ...

class LocalSolarEclipseKind(IntEnum):
    PARTIAL = 0
    ANNULAR = 1
    TOTAL = 2

@dataclass(frozen=True)
class LocalContact:
    jd_tt: float
    sun_altitude: float

@dataclass(frozen=True)
class LocalSolarEclipse:
    kind: LocalSolarEclipseKind
    maximum: LocalContact
    magnitude: float
    moon_sun_ratio: float
    first_contact: LocalContact
    second_contact: LocalContact | None
    third_contact: LocalContact | None
    fourth_contact: LocalContact

# Local solar eclipse for one observer, or None when the disks do not overlap.
# Range: jd_tt within 365250 days of J2000.0, |delta_t| <= 1e6 s, latitude in [-pi/2, pi/2] rad,
# finite longitude (rad, east positive), height_m in [-10000, 100000].
# Example: jd_tt 2460409.26, delta_t 69.0, latitude 0.572, longitude -1.689, height_m 150.0.
def local_solar_eclipse(
    jd_tt: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> LocalSolarEclipse | None: ...

class Apsis(IntEnum):
    PERIHELION = 0
    APHELION = 1

@dataclass(frozen=True)
class ApsisEvent:
    jd_tt: float
    distance: float

@dataclass(frozen=True)
class SkyPosition:
    right_ascension: float
    declination: float
    distance: float

@dataclass(frozen=True)
class Transit:
    exterior_ingress: float
    interior: tuple[float, float] | None
    greatest: float
    exterior_egress: float
    min_separation: float

def next_apsis_kepler(
    jd_tt: float,
    apsis: Apsis | int,
    epoch_jd_tt: float,
    mean_anomaly: float,
    mean_motion: float,
    semi_major_axis: float,
    eccentricity: float,
) -> ApsisEvent: ...
def next_apsis_search(
    jd_tt: float,
    apsis: Apsis | int,
    step_days: float,
    distance_au: Callable[[float], float],
) -> ApsisEvent: ...
def planet_transit_search(
    jd_tt_start: float,
    jd_tt_end: float,
    sun_radius_km: float,
    planet_radius_km: float,
    sun: Callable[[float], SkyPosition],
    planet: Callable[[float], SkyPosition],
) -> Transit | None: ...
