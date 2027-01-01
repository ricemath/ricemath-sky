# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction
from typing import Protocol, TypeAlias, TypeVar, overload

from . import _events

class _Float32(Protocol):
    @property
    def dtype(self) -> object: ...
    def __float__(self) -> float: ...

_Real: TypeAlias = float | int | Fraction | _Float32

class Measured(Protocol):
    nominal: float
    std_dev: float

class NearLimitWarning(UserWarning): ...

__version__: str
BACKEND: str

class SkyError(Exception):
    code: int
    kind: int
    kind_name: str
    position: int
    index: int | None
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

@dataclass(frozen=True)
class Ecliptic:
    longitude: float
    latitude: float

@dataclass(frozen=True)
class HourAngleDeclination:
    hour_angle: float
    declination: float

@dataclass(frozen=True)
class Galactic:
    longitude: float
    latitude: float

@dataclass(frozen=True)
class MoonApsis:
    perigee: bool
    jd_tt: float
    distance: float

@dataclass(frozen=True)
class MoonNode:
    ascending: bool
    jd_tt: float

@dataclass(frozen=True)
class LunarEclipse:
    kind: int
    jd_tt: float
    separation: float
    umbral_magnitude: float
    penumbral_magnitude: float

@dataclass(frozen=True)
class SolarEclipse:
    kind: int
    jd_tt: float
    axis_distance: float

@dataclass(frozen=True)
class ShadowRadii:
    umbra: float
    penumbra: float

_F = TypeVar("_F")

def _doc(text: str) -> Callable[[_F], _F]: ...
@_doc("""
* Units: jd is a Julian day in days (TT or UT1 as named); the result is a Julian day in days.
* Range: year is an integer in [-9999, 9999]; month is an integer in [1, 12]; day is finite.
* Example: julian_day(2000, 1, 1.5)""")
def calendar_date(jd: _Real) -> CalendarDate: ...
@_doc("""
* Units: right_ascension and declination are radians; jd_tt is a Julian day in days (TT).
* Range: declination in [-pi/2, pi/2] radians; jd_tt within 365250 days of J2000.0;
* boundaries is a sequence of (ra_lo, ra_hi, dec_lo, name) with radians.
* Example: constellation_at(1.0, 0.3, 2451545.0, boundaries)""")
def constellation_at(
    right_ascension: float,
    declination: float,
    jd_tt: float,
    boundaries: Sequence[tuple[float, float, float, str | bytes]],
) -> str | None: ...
@_doc("""
* Units: right_ascension and declination are radians (epoch B1875.0).
* Range: declination in [-pi/2, pi/2] radians;
* boundaries is a sequence of (ra_lo, ra_hi, dec_lo, name) with radians.
* Example: constellation_at_b1875(1.0, 0.3, boundaries)""")
def constellation_at_b1875(
    right_ascension: float,
    declination: float,
    boundaries: Sequence[tuple[float, float, float, str | bytes]],
) -> str | None: ...
@_doc("""
* Units: year is in years; the result is delta_t in seconds.
* Range: year is finite and in [-9999, 9999]; out of range raises InvalidInputError.
* Example: delta_t(2000.0)""")
@overload
def delta_t(year: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def delta_t(year: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; the result is a Julian day (TT).
* Range: |delta_t| at most 1e6 seconds; jd_ut1 within 365250 days of J2000.0.
* Example: tt_from_ut1(2451545.0, 69.0)""")
@overload
def tt_from_ut1(jd_ut1: _Real, delta_t: _Real) -> float | Fraction: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def tt_from_ut1(jd_ut1: _Real | Measured, delta_t: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt is a Julian day in days (TT); delta_t is in seconds; the result is a Julian day
* (UT1).
* Range: |delta_t| at most 1e6 seconds; jd_tt within 365250 days of J2000.0.
* Example: ut1_from_tt(2451545.0, 69.0)""")
@overload
def ut1_from_tt(jd_tt: _Real, delta_t: _Real) -> float | Fraction: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ut1_from_tt(jd_tt: _Real | Measured, delta_t: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt is a Julian day in days (TT); the result is the mean obliquity in radians.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: mean_obliquity(2451545.0)""")
@overload
def mean_obliquity(jd_tt: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def mean_obliquity(jd_tt: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt is a Julian day in days (TT); longitude and obliquity are radians.
* Range: jd_tt within 365250 days of J2000.0.
* Example: nutation(2451545.0)""")
@overload
def nutation(jd_tt: _Real) -> Nutation: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def nutation(jd_tt: _Real | Measured) -> Nutation: ...
@_doc("""
* Units: longitude, latitude and obliquity are radians; the result is in radians.
* Range: latitude in [-pi/2, pi/2] radians; obliquity is finite.
* Example: ecliptic_to_equatorial(1.0, 0.1, 0.409)""")
@overload
def ecliptic_to_equatorial(longitude: _Real, latitude: _Real, obliquity: _Real) -> Equatorial: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def ecliptic_to_equatorial(
    longitude: _Real | Measured,
    latitude: _Real | Measured,
    obliquity: _Real | Measured,
) -> Equatorial: ...
@_doc("""
* Units: hour_angle, declination and latitude are radians; azimuth and altitude are radians.
* Range: declination and latitude in [-pi/2, pi/2] radians; outside this range raises
* InvalidInputError.
* Example: equatorial_to_horizontal(0.5, 0.3, 0.7)""")
def equatorial_to_horizontal(
    hour_angle: _Real,
    declination: _Real,
    latitude: _Real,
) -> Horizontal: ...
@_doc("""
* Units: jd_ut1 is a Julian day in days; the result is the sidereal time in radians.
* Range: jd_ut1 within 365250 days of J2000.0.
* Example: greenwich_mean_sidereal_time(2451545.0)""")
@overload
def greenwich_mean_sidereal_time(jd_ut1: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def greenwich_mean_sidereal_time(jd_ut1: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_ut1 and jd_tt are Julian days in days; the result is the sidereal time in radians.
* Range: jd_ut1 and jd_tt within 365250 days of J2000.0.
* Example: greenwich_apparent_sidereal_time(2451545.0, 2451545.0)""")
@overload
def greenwich_apparent_sidereal_time(jd_ut1: _Real, jd_tt: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def greenwich_apparent_sidereal_time(  # pyright: ignore[reportOverlappingOverload]
    jd_ut1: _Real | Measured,
    jd_tt: _Real | Measured,
) -> Measured: ...
@_doc("""
* Units: all four angles are radians; the result is an angle in radians.
* Range: dec1 and dec2 in [-pi/2, pi/2] radians; outside this range raises InvalidInputError.
* Example: angular_separation(0.0, 0.0, 1.0, 0.0)""")
@overload
def angular_separation(ra1: _Real, dec1: _Real, ra2: _Real, dec2: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def angular_separation(  # pyright: ignore[reportOverlappingOverload]
    ra1: _Real | Measured,
    dec1: _Real | Measured,
    ra2: _Real | Measured,
    dec2: _Real | Measured,
) -> Measured: ...
@_doc("""
* Units: year and month are integers; day is in days (fractional allowed); the result is a
* Julian day in days.
* Range: year in [-9999, 9999]; month in [1, 12]; day is finite.
* Example: julian_day(2000, 1, 1.5)""")
@overload
def julian_day(year: int, month: int, day: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def julian_day(year: int, month: int, day: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]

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

@_doc("""
* Units: jd_tt is a Julian day in days (TT); angles are radians; distance is in astronomical
* units.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: sun_position(2451545.0)""")
@overload
def sun_position(jd_tt: _Real) -> SunPosition: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sun_position(jd_tt: _Real | Measured) -> SunPosition: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); angles are radians; distance is in kilometres.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: moon_position(2451545.0)""")
@overload
def moon_position(jd_tt: _Real) -> MoonPosition: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def moon_position(jd_tt: _Real | Measured) -> MoonPosition: ...
@_doc("""
* Units: latitude is in radians; height_m is in metres; rho_sin and rho_cos are dimensionless.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: geocentric_observer(0.7, 100.0)""")
@overload
def geocentric_observer(latitude: _Real, height_m: _Real) -> ObserverPosition: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def geocentric_observer(
    latitude: _Real | Measured,
    height_m: _Real | Measured,
) -> ObserverPosition: ...
@_doc("""
* Units: angles are radians; distance_km is in kilometres; height_m is in metres.
* Range: distance_km at least 10000; latitude in [-pi/2, pi/2] radians;
* height_m in [-10000, 100000] metres.
* Example: topocentric_equatorial(1.0, 0.3, 384400.0, 0.7, 100.0, 0.5)""")
def topocentric_equatorial(
    right_ascension: _Real,
    declination: _Real,
    distance_km: _Real,
    latitude: _Real,
    height_m: _Real,
    local_sidereal_time: _Real,
) -> Equatorial: ...
@_doc("""
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: moon_topocentric(2451545.0, 69.0, 0.7, -1.7, 100.0)""")
def moon_topocentric(
    jd_ut1: _Real,
    delta_t: _Real,
    latitude: _Real,
    longitude: _Real,
    height_m: _Real,
) -> Equatorial: ...
@_doc("""
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres; azimuth and altitude are radians.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: moon_horizontal(2451545.0, 69.0, 0.7, -1.7, 100.0)""")
def moon_horizontal(
    jd_ut1: _Real,
    delta_t: _Real,
    latitude: _Real,
    longitude: _Real,
    height_m: _Real,
) -> Horizontal: ...
@_doc("""
* Units: altitude is in radians; pressure_hpa is in hectopascals; temperature_c is in degrees
* Celsius; the result is refraction in radians.
* Range: pressure_hpa and temperature_c finite; temperature_c above -273.15; outside the range
* raises InvalidInputError.
* Example: refraction_from_apparent(0.3, 1010.0, 10.0)""")
def refraction_from_apparent(
    altitude: _Real,
    pressure_hpa: _Real,
    temperature_c: _Real,
) -> float: ...
@_doc("""
* Units: altitude is in radians; pressure_hpa is in hectopascals; temperature_c is in degrees
* Celsius; the result is refraction in radians.
* Range: pressure_hpa and temperature_c finite; temperature_c above -273.15; outside the range
* raises InvalidInputError.
* Example: refraction_from_true(0.3, 1010.0, 10.0)""")
@overload
def refraction_from_true(altitude: _Real, pressure_hpa: _Real, temperature_c: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def refraction_from_true(  # pyright: ignore[reportOverlappingOverload]
    altitude: _Real | Measured,
    pressure_hpa: _Real | Measured,
    temperature_c: _Real | Measured,
) -> Measured: ...
@_doc("""
* Units: elongation is in radians; distances are in kilometres; the result is in radians.
* Range: elongation in (0, pi] radians; distances are finite and positive.
* Example: phase_angle(1.0, 1.5e8, 384400.0)""")
@overload
def phase_angle(elongation: _Real, sun_distance_km: _Real, moon_distance_km: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def phase_angle(  # pyright: ignore[reportOverlappingOverload]
    elongation: _Real | Measured,
    sun_distance_km: _Real | Measured,
    moon_distance_km: _Real | Measured,
) -> Measured: ...
@_doc("""
* Units: phase_angle is in radians; the result is a dimensionless fraction.
* Range: phase_angle in [0, pi] radians; outside this range raises InvalidInputError.
* Example: illuminated_fraction(1.0)""")
@overload
def illuminated_fraction(phase_angle: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def illuminated_fraction(phase_angle: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: all four coordinates are radians; the result is the bright limb angle in radians.
* Range: declinations in [-pi/2, pi/2] radians.
* Example: bright_limb_angle(1.0, 0.2, 1.1, 0.25)""")
def bright_limb_angle(
    sun_right_ascension: _Real,
    sun_declination: _Real,
    moon_right_ascension: _Real,
    moon_declination: _Real,
) -> float: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); angles are radians; illuminated_fraction is a
* dimensionless fraction.
* Range: jd_tt within 365250 days of J2000.0.
* Example: moon_illumination(2451545.0)""")
@overload
def moon_illumination(jd_tt: _Real) -> MoonIllumination: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def moon_illumination(jd_tt: _Real | Measured) -> MoonIllumination: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); the result jd_tt is in days.
* Range: jd_tt within 365250 days of J2000.0; a search that needs later samples raises
* InvalidInputError.
* Example: next_moon_quarter(2451545.0)""")
@overload
def next_moon_quarter(jd_tt: _Real) -> MoonQuarter: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def next_moon_quarter(jd_tt: _Real | Measured) -> MoonQuarter: ...
@_doc("""
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; jd_ut1_start within 365250 days of J2000.0.
* Example: sun_rise_set(2451545.0, 69.0, 0.7, -1.7)""")
def sun_rise_set(
    jd_ut1_start: _Real,
    delta_t: _Real,
    latitude: _Real,
    longitude: _Real,
) -> DayEvents: ...
@_doc("""
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; jd_ut1_start within 365250 days of J2000.0.
* Example: moon_rise_set(2451545.0, 69.0, 0.7, -1.7)""")
def moon_rise_set(
    jd_ut1_start: _Real,
    delta_t: _Real,
    latitude: _Real,
    longitude: _Real,
) -> DayEvents: ...
@_doc("""
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; kind is a Twilight value (civil, nautical or
* astronomical).
* Example: twilight(2451545.0, 69.0, 0.7, -1.7, Twilight.CIVIL)""")
def twilight(
    jd_ut1_start: _Real,
    delta_t: _Real,
    latitude: _Real,
    longitude: _Real,
    kind: Twilight | int,
) -> DayEvents: ...
@_doc("""
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive); the body callback returns angles in radians.
* Range: latitude in [-pi/2, pi/2] radians; the body state must be finite and declination in
* [-pi/2, pi/2].
* Example: rise_transit_set(2451545.0, 69.0, 0.7, -1.7, body)""")
def rise_transit_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    body: Callable[[float], BodyState],
) -> DayEvents: ...

class DayKind(IntEnum):
    NORMAL = 0
    POLAR_DAY = 1
    POLAR_NIGHT = 2

@dataclass(frozen=True)
class SunTimes:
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

@_doc("""
* Units: year, month and day of the local clock day; utc_offset_hours in hours (summer time
* included); latitude_deg and longitude_deg in degrees (north and east positive). Times in the
* result are local hours, None when absent; day_length in hours; delta_t in seconds.
* Range: month 1 to 12, a real day of the month, |utc_offset_hours| <= 24, |latitude_deg| <= 90,
* |longitude_deg| <= 180. Plain numbers only: use sun_rise_set_u and twilight_u for measured inputs.
* Example: sun_times(year=2026, month=6, day=21, utc_offset_hours=1.0, latitude_deg=51.5, longitude_deg=-0.1)""")
def sun_times(
    year: int,
    month: int,
    day: int,
    utc_offset_hours: _Real,
    latitude_deg: _Real,
    longitude_deg: _Real,
) -> SunTimes: ...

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

@_doc("""
* Units: jd_tt is a Julian day in days (TT); delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres; sun_altitude is in radians.
* Range: jd_tt within 365250 days of J2000.0; |delta_t| at most 1e6 seconds; latitude in
* [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres. Returns None when the disks do not
* overlap.
* Example: local_solar_eclipse(2460409.26, 69.0, 0.572, -1.689, 150.0)""")
def local_solar_eclipse(
    jd_tt: _Real,
    delta_t: _Real,
    latitude: _Real,
    longitude: _Real,
    height_m: _Real,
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

@_doc("""
* Units: jd_tt and epoch_jd_tt are Julian days in days (TT); mean_anomaly is in radians;
* mean_motion is in radians per day; semi_major_axis is in astronomical units.
* Range: eccentricity in [0, 1); semi_major_axis is positive; jd_tt within 365250 days of J2000.0.
* Example: next_apsis_kepler(2451545.0, Apsis.PERIHELION, 2451545.0, 0.1, 0.0172, 1.0, 0.0167)""")
def next_apsis_kepler(
    jd_tt: _Real,
    apsis: Apsis | int,
    epoch_jd_tt: _Real,
    mean_anomaly: _Real,
    mean_motion: _Real,
    semi_major_axis: _Real,
    eccentricity: _Real,
) -> ApsisEvent: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); step_days is in days; distance_au returns
* astronomical units.
* Range: step_days is positive and finite; jd_tt within 365250 days of J2000.0.
* Example: next_apsis_search(2451545.0, Apsis.APHELION, 1.0, distance)""")
def next_apsis_search(
    jd_tt: float,
    apsis: Apsis | int,
    step_days: float,
    distance_au: Callable[[float], float],
) -> ApsisEvent: ...
@_doc("""
* Units: jd_tt_start and jd_tt_end are Julian days in days (TT); radii are in kilometres;
* sun and planet return positions with angles in radians.
* Range: jd_tt_start less than jd_tt_end; radii positive and finite.
* Example: planet_transit_search(2451545.0, 2451645.0, 695700.0, 71492.0, sun, planet)""")
def planet_transit_search(
    jd_tt_start: float,
    jd_tt_end: float,
    sun_radius_km: float,
    planet_radius_km: float,
    sun: Callable[[float], SkyPosition],
    planet: Callable[[float], SkyPosition],
) -> Transit | None: ...
@_doc("""
* Units: jd is a Julian day in days; the result is 0 (Sunday) to 6 (Saturday).
* Errors: InvalidInputError for a non-finite jd or a jd outside the supported range.
* Example: day_of_week(2451545.0)""")
def day_of_week(jd: _Real) -> int: ...
@_doc("""
* Units: seconds since 1970-01-01T00:00:00 UTC; the result is a Julian day in days.
* Errors: InvalidInputError for a non-finite or out-of-range value.
* Example: jd_from_unix(0.0)""")
@overload
def jd_from_unix(seconds: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def jd_from_unix(seconds: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd is a Julian day in days; the result is seconds since 1970-01-01T00:00:00 UTC.
* Errors: InvalidInputError for a non-finite or out-of-range jd.
* Example: unix_from_jd(2440587.5)""")
@overload
def unix_from_jd(jd: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def unix_from_jd(jd: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt is a TT Julian day; the result is in radians.
* Errors: InvalidInputError for a non-finite or out-of-range jd_tt.
* Example: equation_of_time(2451545.0)""")
@overload
def equation_of_time(jd_tt: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def equation_of_time(jd_tt: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_ut1 in days, delta_t in seconds, longitude in radians (east positive); the result is in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: sun_hour_angle(2451545.0, 64.0, 0.1)""")
@overload
def sun_hour_angle(jd_ut1: _Real, delta_t: _Real, longitude: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def sun_hour_angle(  # pyright: ignore[reportOverlappingOverload]
    jd_ut1: _Real | Measured,
    delta_t: _Real | Measured,
    longitude: _Real | Measured,
) -> Measured: ...
@_doc("""
* Units: jd_ut1 in days, delta_t in seconds, latitude and longitude in radians; azimuth and altitude in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: sun_horizontal(2451545.0, 64.0, 0.7, 0.1)""")
def sun_horizontal(
    jd_ut1: _Real,
    delta_t: _Real,
    latitude: _Real,
    longitude: _Real,
) -> Horizontal: ...
@_doc("""
* Units: jd_tt in days; the result time is a TT Julian day and the distance is in km.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_moon_apsis(2451545.0)""")
@overload
def next_moon_apsis(jd_tt: _Real) -> MoonApsis: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def next_moon_apsis(jd_tt: _Real | Measured) -> MoonApsis: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt in days; the result time is a TT Julian day.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_moon_node(2451545.0)""")
@overload
def next_moon_node(jd_tt: _Real) -> MoonNode: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def next_moon_node(jd_tt: _Real | Measured) -> MoonNode: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt in days; separation in radians; kind 0 penumbral, 1 partial, 2 total.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_lunar_eclipse(2451545.0)""")
@overload
def next_lunar_eclipse(jd_tt: _Real) -> LunarEclipse: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def next_lunar_eclipse(jd_tt: _Real | Measured) -> LunarEclipse: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt in days; axis_distance in Earth radii; kind is the C kind code.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_solar_eclipse(2451545.0)""")
@overload
def next_solar_eclipse(jd_tt: _Real) -> SolarEclipse: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def next_solar_eclipse(jd_tt: _Real | Measured) -> SolarEclipse: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt in days, longitude in radians; the result is a TT Julian day.
* Errors: InvalidInputError for a non-finite argument; NoConvergenceError when the search fails.
* Example: next_solar_longitude(2451545.0, 0.0)""")
@overload
def next_solar_longitude(jd_tt: _Real, longitude: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def next_solar_longitude(jd_tt: _Real | Measured, longitude: _Real | Measured) -> Measured: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: the result is a TT Julian day; k is 0 March equinox, 1 June solstice, 2 September equinox, 3 December solstice.
* Errors: InvalidInputError for k above 3 or a year outside the supported range.
* Example: equinox_solstice(2024, 0)""")
def equinox_solstice(year: float, k: float) -> float: ...
@_doc("""
* Units: all angles in radians; the result is in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: parallactic_angle(0.5, 0.3, 0.7)""")
@overload
def parallactic_angle(hour_angle: _Real, declination: _Real, latitude: _Real) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def parallactic_angle(  # pyright: ignore[reportOverlappingOverload]
    hour_angle: _Real | Measured,
    declination: _Real | Measured,
    latitude: _Real | Measured,
) -> Measured: ...
@_doc("""
* Units: all angles in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: equatorial_to_ecliptic(1.0, 0.5, 0.409)""")
def equatorial_to_ecliptic(
    right_ascension: _Real,
    declination: _Real,
    obliquity: _Real,
) -> Ecliptic: ...
@_doc("""
* Units: all angles in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: horizontal_to_equatorial(1.0, 0.5, 0.7)""")
def horizontal_to_equatorial(
    azimuth: _Real,
    altitude: _Real,
    latitude: _Real,
) -> HourAngleDeclination: ...
@_doc("""
* Units: angles in radians; jd_tt_from and jd_tt_to are TT Julian days.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: precess_equatorial(1.0, 0.5, 2451545.0, 2469807.5)""")
def precess_equatorial(
    right_ascension: _Real,
    declination: _Real,
    jd_tt_from: _Real,
    jd_tt_to: _Real,
) -> Equatorial: ...
@_doc("""
* Units: angles in radians (J2000.0 equatorial to IAU galactic).
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: equatorial_to_galactic(1.0, 0.5)""")
@overload
def equatorial_to_galactic(right_ascension: _Real, declination: _Real) -> Galactic: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def equatorial_to_galactic(
    right_ascension: _Real | Measured,
    declination: _Real | Measured,
) -> Galactic: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: angles in radians (IAU galactic to J2000.0 equatorial).
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: galactic_to_equatorial(2.0, 0.3)""")
@overload
def galactic_to_equatorial(longitude: _Real, latitude: _Real) -> Equatorial: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def galactic_to_equatorial(
    longitude: _Real | Measured,
    latitude: _Real | Measured,
) -> Equatorial: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: jd_tt in days; umbra and penumbra radii in radians.
* Errors: InvalidInputError for a non-finite jd_tt.
* Example: lunar_shadow_radii(2451545.0)""")
@overload
def lunar_shadow_radii(jd_tt: _Real) -> ShadowRadii: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def lunar_shadow_radii(jd_tt: _Real | Measured) -> ShadowRadii: ...  # pyright: ignore[reportOverlappingOverload]
@_doc("""
* Units: TT Julian days in native double buffers.
* Errors: InvalidInputError for non-finite or out-of-range elements; mismatched lengths are invalid.
* Example: mean_obliquity_batch(array('d', [2451545.0]), array('d', [0.0]))""")
def mean_obliquity_batch(jd_tt: object, out: object) -> None: ...
@_doc("""
* Units: UT1 Julian days in native double buffers; output radians.
* Errors: InvalidInputError for non-finite or out-of-range elements; mismatched lengths are invalid.
* Example: greenwich_mean_sidereal_time_batch(array('d', [2451545.0]), array('d', [0.0]))""")
def greenwich_mean_sidereal_time_batch(jd_ut1: object, out: object) -> None: ...
@_doc("""
* Units: phase angle radians in native double buffers; output fraction.
* Errors: InvalidInputError for non-finite or out-of-range elements; mismatched lengths are invalid.
* Example: illuminated_fraction_batch(array('d', [1.0]), array('d', [0.0]))""")
def illuminated_fraction_batch(phase_angle: object, out: object) -> None: ...
@_doc("""
* Units: UT1 and TT Julian days; delta T seconds in native double buffers.
* Errors: InvalidInputError for non-finite or out-of-range elements; mismatched lengths are invalid.
* Example: tt_from_ut1_batch(array('d', [2451545.0]), array('d', [64.0]), array('d', [0.0]))""")
def tt_from_ut1_batch(jd_ut1: object, delta_t: object, out: object) -> None: ...
@_doc("""
* Units: TT and UT1 Julian days; delta T seconds in native double buffers.
* Errors: InvalidInputError for non-finite or out-of-range elements; mismatched lengths are invalid.
* Example: ut1_from_tt_batch(array('d', [2451545.0]), array('d', [64.0]), array('d', [0.0]))""")
def ut1_from_tt_batch(jd_tt: object, delta_t: object, out: object) -> None: ...
