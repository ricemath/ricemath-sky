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

_DOC_CALENDAR_DATE = """
* Units: jd is a Julian day in days (TT or UT1 as named); the result is a Julian day in days.
* Range: year is an integer in [-9999, 9999]; month is an integer in [1, 12]; day is finite.
* Example: julian_day(2000, 1, 1.5)"""
def calendar_date(jd: float) -> CalendarDate: ...

_DOC_CONSTELLATION_AT = """
* Units: right_ascension and declination are radians; jd_tt is a Julian day in days (TT).
* Range: declination in [-pi/2, pi/2] radians; jd_tt within 365250 days of J2000.0;
* boundaries is a sequence of (ra_lo, ra_hi, dec_lo, name) with radians.
* Example: constellation_at(1.0, 0.3, 2451545.0, boundaries)"""
def constellation_at(
    right_ascension: float,
    declination: float,
    jd_tt: float,
    boundaries: Sequence[tuple[float, float, float, str | bytes]],
) -> str | None: ...

_DOC_CONSTELLATION_AT_B1875 = """
* Units: right_ascension and declination are radians (epoch B1875.0).
* Range: declination in [-pi/2, pi/2] radians;
* boundaries is a sequence of (ra_lo, ra_hi, dec_lo, name) with radians.
* Example: constellation_at_b1875(1.0, 0.3, boundaries)"""
def constellation_at_b1875(
    right_ascension: float,
    declination: float,
    boundaries: Sequence[tuple[float, float, float, str | bytes]],
) -> str | None: ...

_DOC_DELTA_T = """
* Units: year is in years; the result is delta_t in seconds.
* Range: year is finite and in [-9999, 9999]; out of range raises InvalidInputError.
* Example: delta_t(2000.0)"""
def delta_t(year: float) -> float: ...

_DOC_TT_FROM_UT1 = """
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; the result is a Julian day (TT).
* Range: |delta_t| at most 1e6 seconds; jd_ut1 within 365250 days of J2000.0.
* Example: tt_from_ut1(2451545.0, 69.0)"""
def tt_from_ut1(jd_ut1: float, delta_t: float) -> float: ...

_DOC_UT1_FROM_TT = """
* Units: jd_tt is a Julian day in days (TT); delta_t is in seconds; the result is a Julian day
* (UT1).
* Range: |delta_t| at most 1e6 seconds; jd_tt within 365250 days of J2000.0.
* Example: ut1_from_tt(2451545.0, 69.0)"""
def ut1_from_tt(jd_tt: float, delta_t: float) -> float: ...

_DOC_MEAN_OBLIQUITY = """
* Units: jd_tt is a Julian day in days (TT); the result is the mean obliquity in radians.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: mean_obliquity(2451545.0)"""
def mean_obliquity(jd_tt: float) -> float: ...

_DOC_NUTATION = """
* Units: jd_tt is a Julian day in days (TT); longitude and obliquity are radians.
* Range: jd_tt within 365250 days of J2000.0.
* Example: nutation(2451545.0)"""
def nutation(jd_tt: float) -> Nutation: ...

_DOC_ECLIPTIC_TO_EQUATORIAL = """
* Units: longitude, latitude and obliquity are radians; the result is in radians.
* Range: latitude in [-pi/2, pi/2] radians; obliquity is finite.
* Example: ecliptic_to_equatorial(1.0, 0.1, 0.409)"""
def ecliptic_to_equatorial(longitude: float, latitude: float, obliquity: float) -> Equatorial: ...

_DOC_EQUATORIAL_TO_HORIZONTAL = """
* Units: hour_angle, declination and latitude are radians; azimuth and altitude are radians.
* Range: declination and latitude in [-pi/2, pi/2] radians; outside this range raises
* InvalidInputError.
* Example: equatorial_to_horizontal(0.5, 0.3, 0.7)"""
def equatorial_to_horizontal(
    hour_angle: float,
    declination: float,
    latitude: float,
) -> Horizontal: ...

_DOC_GREENWICH_MEAN_SIDEREAL_TIME = """
* Units: jd_ut1 is a Julian day in days; the result is the sidereal time in radians.
* Range: jd_ut1 within 365250 days of J2000.0.
* Example: greenwich_mean_sidereal_time(2451545.0)"""
def greenwich_mean_sidereal_time(jd_ut1: float) -> float: ...

_DOC_GREENWICH_APPARENT_SIDEREAL_TIME = """
* Units: jd_ut1 and jd_tt are Julian days in days; the result is the sidereal time in radians.
* Range: jd_ut1 and jd_tt within 365250 days of J2000.0.
* Example: greenwich_apparent_sidereal_time(2451545.0, 2451545.0)"""
def greenwich_apparent_sidereal_time(jd_ut1: float, jd_tt: float) -> float: ...

_DOC_ANGULAR_SEPARATION = """
* Units: all four angles are radians; the result is an angle in radians.
* Range: dec1 and dec2 in [-pi/2, pi/2] radians; outside this range raises InvalidInputError.
* Example: angular_separation(0.0, 0.0, 1.0, 0.0)"""
def angular_separation(ra1: float, dec1: float, ra2: float, dec2: float) -> float: ...

_DOC_JULIAN_DAY = """
* Units: year and month are integers; day is in days (fractional allowed); the result is a
* Julian day in days.
* Range: year in [-9999, 9999]; month in [1, 12]; day is finite.
* Example: julian_day(2000, 1, 1.5)"""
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

_DOC_SUN_POSITION = """
* Units: jd_tt is a Julian day in days (TT); angles are radians; distance is in astronomical
* units.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: sun_position(2451545.0)"""
def sun_position(jd_tt: float) -> SunPosition: ...

_DOC_MOON_POSITION = """
* Units: jd_tt is a Julian day in days (TT); angles are radians; distance is in kilometres.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: moon_position(2451545.0)"""
def moon_position(jd_tt: float) -> MoonPosition: ...

_DOC_GEOCENTRIC_OBSERVER = """
* Units: latitude is in radians; height_m is in metres; rho_sin and rho_cos are dimensionless.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: geocentric_observer(0.7, 100.0)"""
def geocentric_observer(latitude: float, height_m: float) -> ObserverPosition: ...

_DOC_TOPOCENTRIC_EQUATORIAL = """
* Units: angles are radians; distance_km is in kilometres; height_m is in metres.
* Range: distance_km at least 10000; latitude in [-pi/2, pi/2] radians;
* height_m in [-10000, 100000] metres.
* Example: topocentric_equatorial(1.0, 0.3, 384400.0, 0.7, 100.0, 0.5)"""
def topocentric_equatorial(
    right_ascension: float,
    declination: float,
    distance_km: float,
    latitude: float,
    height_m: float,
    local_sidereal_time: float,
) -> Equatorial: ...

_DOC_MOON_TOPOCENTRIC = """
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: moon_topocentric(2451545.0, 69.0, 0.7, -1.7, 100.0)"""
def moon_topocentric(
    jd_ut1: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> Equatorial: ...

_DOC_MOON_HORIZONTAL = """
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres; azimuth and altitude are radians.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: moon_horizontal(2451545.0, 69.0, 0.7, -1.7, 100.0)"""
def moon_horizontal(
    jd_ut1: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> Horizontal: ...

_DOC_REFRACTION_FROM_APPARENT = """
* Units: altitude is in radians; pressure_hpa is in hectopascals; temperature_c is in degrees
* Celsius; the result is refraction in radians.
* Range: pressure_hpa and temperature_c finite; temperature_c above -273.15; outside the range
* raises InvalidInputError.
* Example: refraction_from_apparent(0.3, 1010.0, 10.0)"""
def refraction_from_apparent(
    altitude: float,
    pressure_hpa: float,
    temperature_c: float,
) -> float: ...

_DOC_REFRACTION_FROM_TRUE = """
* Units: altitude is in radians; pressure_hpa is in hectopascals; temperature_c is in degrees
* Celsius; the result is refraction in radians.
* Range: pressure_hpa and temperature_c finite; temperature_c above -273.15; outside the range
* raises InvalidInputError.
* Example: refraction_from_true(0.3, 1010.0, 10.0)"""
def refraction_from_true(altitude: float, pressure_hpa: float, temperature_c: float) -> float: ...

_DOC_PHASE_ANGLE = """
* Units: elongation is in radians; distances are in kilometres; the result is in radians.
* Range: elongation in (0, pi] radians; distances are finite and positive.
* Example: phase_angle(1.0, 1.5e8, 384400.0)"""
def phase_angle(elongation: float, sun_distance_km: float, moon_distance_km: float) -> float: ...

_DOC_ILLUMINATED_FRACTION = """
* Units: phase_angle is in radians; the result is a dimensionless fraction.
* Range: phase_angle in [0, pi] radians; outside this range raises InvalidInputError.
* Example: illuminated_fraction(1.0)"""
def illuminated_fraction(phase_angle: float) -> float: ...

_DOC_BRIGHT_LIMB_ANGLE = """
* Units: all four coordinates are radians; the result is the bright limb angle in radians.
* Range: declinations in [-pi/2, pi/2] radians.
* Example: bright_limb_angle(1.0, 0.2, 1.1, 0.25)"""
def bright_limb_angle(
    sun_right_ascension: float,
    sun_declination: float,
    moon_right_ascension: float,
    moon_declination: float,
) -> float: ...

_DOC_MOON_ILLUMINATION = """
* Units: jd_tt is a Julian day in days (TT); angles are radians; illuminated_fraction is a
* dimensionless fraction.
* Range: jd_tt within 365250 days of J2000.0.
* Example: moon_illumination(2451545.0)"""
def moon_illumination(jd_tt: float) -> MoonIllumination: ...

_DOC_NEXT_MOON_QUARTER = """
* Units: jd_tt is a Julian day in days (TT); the result jd_tt is in days.
* Range: jd_tt within 365250 days of J2000.0; a search that needs later samples raises
* InvalidInputError.
* Example: next_moon_quarter(2451545.0)"""
def next_moon_quarter(jd_tt: float) -> MoonQuarter: ...

_DOC_SUN_RISE_SET = """
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; jd_ut1_start within 365250 days of J2000.0.
* Example: sun_rise_set(2451545.0, 69.0, 0.7, -1.7)"""
def sun_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> DayEvents: ...

_DOC_MOON_RISE_SET = """
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; jd_ut1_start within 365250 days of J2000.0.
* Example: moon_rise_set(2451545.0, 69.0, 0.7, -1.7)"""
def moon_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> DayEvents: ...

_DOC_TWILIGHT = """
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; kind is a Twilight value (civil, nautical or
* astronomical).
* Example: twilight(2451545.0, 69.0, 0.7, -1.7, Twilight.CIVIL)"""
def twilight(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    kind: Twilight | int,
) -> DayEvents: ...

_DOC_RISE_TRANSIT_SET = """
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive); the body callback returns angles in radians.
* Range: latitude in [-pi/2, pi/2] radians; the body state must be finite and declination in
* [-pi/2, pi/2].
* Example: rise_transit_set(2451545.0, 69.0, 0.7, -1.7, body)"""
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

_DOC_LOCAL_SOLAR_ECLIPSE = """
* Units: jd_tt is a Julian day in days (TT); delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres; sun_altitude is in radians.
* Range: jd_tt within 365250 days of J2000.0; |delta_t| at most 1e6 seconds; latitude in
* [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres. Returns None when the disks do not
* overlap.
* Example: local_solar_eclipse(2460409.26, 69.0, 0.572, -1.689, 150.0)"""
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

_DOC_NEXT_APSIS_KEPLER = """
* Units: jd_tt and epoch_jd_tt are Julian days in days (TT); mean_anomaly is in radians;
* mean_motion is in radians per day; semi_major_axis is in astronomical units.
* Range: eccentricity in [0, 1); semi_major_axis is positive; jd_tt within 365250 days of J2000.0.
* Example: next_apsis_kepler(2451545.0, Apsis.PERIHELION, 2451545.0, 0.1, 0.0172, 1.0, 0.0167)"""
def next_apsis_kepler(
    jd_tt: float,
    apsis: Apsis | int,
    epoch_jd_tt: float,
    mean_anomaly: float,
    mean_motion: float,
    semi_major_axis: float,
    eccentricity: float,
) -> ApsisEvent: ...

_DOC_NEXT_APSIS_SEARCH = """
* Units: jd_tt is a Julian day in days (TT); step_days is in days; distance_au returns
* astronomical units.
* Range: step_days is positive and finite; jd_tt within 365250 days of J2000.0.
* Example: next_apsis_search(2451545.0, Apsis.APHELION, 1.0, distance)"""
def next_apsis_search(
    jd_tt: float,
    apsis: Apsis | int,
    step_days: float,
    distance_au: Callable[[float], float],
) -> ApsisEvent: ...

_DOC_PLANET_TRANSIT_SEARCH = """
* Units: jd_tt_start and jd_tt_end are Julian days in days (TT); radii are in kilometres;
* sun and planet return positions with angles in radians.
* Range: jd_tt_start less than jd_tt_end; radii positive and finite.
* Example: planet_transit_search(2451545.0, 2451645.0, 695700.0, 71492.0, sun, planet)"""
def planet_transit_search(
    jd_tt_start: float,
    jd_tt_end: float,
    sun_radius_km: float,
    planet_radius_km: float,
    sun: Callable[[float], SkyPosition],
    planet: Callable[[float], SkyPosition],
) -> Transit | None: ...
