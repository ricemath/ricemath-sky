# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Callable
from typing import Any, TypeAlias

__all__ = [
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "SkyError",
    "_class_for_status",
    "_raise_rust_error",
    "angular_separation",
    "bright_limb_angle",
    "calendar_date",
    "constellation_at",
    "constellation_at_b1875",
    "day_of_week",
    "delta_t",
    "ecliptic_to_equatorial",
    "equation_of_time",
    "equatorial_to_ecliptic",
    "equatorial_to_galactic",
    "equatorial_to_horizontal",
    "equinox_solstice",
    "galactic_to_equatorial",
    "geocentric_observer",
    "greenwich_apparent_sidereal_time",
    "greenwich_mean_sidereal_time",
    "greenwich_mean_sidereal_time_batch",
    "horizontal_to_equatorial",
    "illuminated_fraction",
    "illuminated_fraction_batch",
    "jd_from_unix",
    "julian_day",
    "local_solar_eclipse",
    "lunar_shadow_radii",
    "mean_obliquity",
    "mean_obliquity_batch",
    "moon_horizontal",
    "moon_illumination",
    "moon_position",
    "moon_rise_set",
    "moon_topocentric",
    "next_apsis_kepler",
    "next_apsis_search",
    "next_lunar_eclipse",
    "next_moon_apsis",
    "next_moon_node",
    "next_moon_quarter",
    "next_solar_eclipse",
    "next_solar_longitude",
    "nutation",
    "parallactic_angle",
    "phase_angle",
    "planet_transit_search",
    "precess_equatorial",
    "refraction_from_apparent",
    "refraction_from_true",
    "rise_transit_set",
    "sun_horizontal",
    "sun_hour_angle",
    "sun_position",
    "sun_rise_set",
    "sun_times",
    "topocentric_equatorial",
    "tt_from_ut1",
    "tt_from_ut1_batch",
    "twilight",
    "unix_from_jd",
    "ut1_from_tt",
    "ut1_from_tt_batch",
]

class SkyError(Exception):
    code: int
    kind: int
    kind_name: str
    position: int
    field: str
    reason: str

class InvalidInputError(SkyError, ValueError):
    status: int

class NoValueError(SkyError, ArithmeticError):
    status: int

class NoConvergenceError(SkyError, ArithmeticError):
    status: int

class _BodyState:
    right_ascension: float
    declination: float
    standard_altitude: float

_DayEvents: TypeAlias = tuple[float | None, float | None, float | None]
_SunTimes: TypeAlias = tuple[
    float | None,
    float | None,
    float | None,
    float | None,
    float | None,
    float | None,
    float | None,
    float | None,
    float | None,
    float,
    int,
    float,
]

# Source module time.
_doc: Callable[[str], Callable[[Any], Any]]

@_doc("""
* Units: jd is a Julian day in days (TT or UT1 as named); the result is a Julian day in days.
* Range: year is an integer in [-9999, 9999]; month is an integer in [1, 12]; day is finite.
* Example: julian_day(2000, 1, 1.5)""")
def calendar_date(jd: float) -> tuple[int, int, float]: ...
@_doc("""
* Units: year is in years; the result is delta_t in seconds.
* Range: year is finite and in [-9999, 9999]; out of range raises InvalidInputError.
* Example: delta_t(2000.0)""")
def delta_t(year: float) -> float: ...
@_doc("""
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; the result is a Julian day (TT).
* Range: |delta_t| at most 1e6 seconds; jd_ut1 within 365250 days of J2000.0.
* Example: tt_from_ut1(2451545.0, 69.0)""")
def tt_from_ut1(jd_ut1: float, delta_t: float) -> float: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); delta_t is in seconds; the result is a Julian day
* (UT1).
* Range: |delta_t| at most 1e6 seconds; jd_tt within 365250 days of J2000.0.
* Example: ut1_from_tt(2451545.0, 69.0)""")
def ut1_from_tt(jd_tt: float, delta_t: float) -> float: ...
@_doc("""
* Units: year and month are integers; day is in days (fractional allowed); the result is a
* Julian day in days.
* Range: year in [-9999, 9999]; month in [1, 12]; day is finite.
* Example: julian_day(2000, 1, 1.5)""")
def julian_day(year: int, month: int, day: float) -> float: ...

# Source module frames.
@_doc("""
* Units: jd_tt is a Julian day in days (TT); the result is the mean obliquity in radians.
* Range: jd_tt within 365250 days of J2000.0 (JD_SPAN); else raises InvalidInputError.
* Example: mean_obliquity(2451545.0)""")
def mean_obliquity(jd_tt: float) -> float: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); longitude and obliquity are radians.
* Range: jd_tt within 365250 days of J2000.0.
* Example: nutation(2451545.0)""")
def nutation(jd_tt: float) -> tuple[float, float]: ...
@_doc("""
* Units: longitude, latitude and obliquity are radians; the result is in radians.
* Range: latitude in [-pi/2, pi/2] radians; obliquity is finite.
* Example: ecliptic_to_equatorial(1.0, 0.1, 0.409)""")
def ecliptic_to_equatorial(
    longitude: float,
    latitude: float,
    obliquity: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: hour_angle, declination and latitude are radians; azimuth and altitude are radians.
* Range: declination and latitude in [-pi/2, pi/2] radians; outside this range raises
* InvalidInputError.
* Example: equatorial_to_horizontal(0.5, 0.3, 0.7)""")
def equatorial_to_horizontal(
    hour_angle: float,
    declination: float,
    latitude: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: jd_ut1 is a Julian day in days; the result is the sidereal time in radians.
* Range: jd_ut1 within 365250 days of J2000.0.
* Example: greenwich_mean_sidereal_time(2451545.0)""")
def greenwich_mean_sidereal_time(jd_ut1: float) -> float: ...
@_doc("""
* Units: jd_ut1 and jd_tt are Julian days in days; the result is the sidereal time in radians.
* Range: jd_ut1 and jd_tt within 365250 days of J2000.0.
* Example: greenwich_apparent_sidereal_time(2451545.0, 2451545.0)""")
def greenwich_apparent_sidereal_time(jd_ut1: float, jd_tt: float) -> float: ...
@_doc("""
* Units: all four angles are radians; the result is an angle in radians.
* Range: dec1 and dec2 in [-pi/2, pi/2] radians; outside this range raises InvalidInputError.
* Example: angular_separation(0.0, 0.0, 1.0, 0.0)""")
def angular_separation(ra1: float, dec1: float, ra2: float, dec2: float) -> float: ...

# Source modules sun, moon and parallax.
@_doc("""
* Units: jd_tt is a Julian day in days (TT); angles are radians; distance is in astronomical
* units.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: sun_position(2451545.0)""")
def sun_position(jd_tt: float) -> tuple[float, float, float, float, float]: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); angles are radians; distance is in kilometres.
* Range: jd_tt within 365250 days of J2000.0; outside this range raises InvalidInputError.
* Example: moon_position(2451545.0)""")
def moon_position(jd_tt: float) -> tuple[float, float, float, float, float, float, float]: ...
@_doc("""
* Units: latitude is in radians; height_m is in metres; rho_sin and rho_cos are dimensionless.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: geocentric_observer(0.7, 100.0)""")
def geocentric_observer(latitude: float, height_m: float) -> tuple[float, float]: ...
@_doc("""
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: moon_topocentric(2451545.0, 69.0, 0.7, -1.7, 100.0)""")
def moon_topocentric(
    jd_ut1: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: jd_ut1 is a Julian day in days; delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres; azimuth and altitude are radians.
* Range: latitude in [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres.
* Example: moon_horizontal(2451545.0, 69.0, 0.7, -1.7, 100.0)""")
def moon_horizontal(
    jd_ut1: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: angles are radians; distance_km is in kilometres; height_m is in metres.
* Range: distance_km at least 10000; latitude in [-pi/2, pi/2] radians;
* height_m in [-10000, 100000] metres.
* Example: topocentric_equatorial(1.0, 0.3, 384400.0, 0.7, 100.0, 0.5)""")
def topocentric_equatorial(
    right_ascension: float,
    declination: float,
    distance_km: float,
    latitude: float,
    height_m: float,
    local_sidereal_time: float,
) -> tuple[float, float]: ...

# Source module refraction.
@_doc("""
* Units: altitude is in radians; pressure_hpa is in hectopascals; temperature_c is in degrees
* Celsius; the result is refraction in radians.
* Range: pressure_hpa and temperature_c finite; temperature_c above -273.15; outside the range
* raises InvalidInputError.
* Example: refraction_from_apparent(0.3, 1010.0, 10.0)""")
def refraction_from_apparent(
    altitude: float,
    pressure_hpa: float,
    temperature_c: float,
) -> float: ...
@_doc("""
* Units: altitude is in radians; pressure_hpa is in hectopascals; temperature_c is in degrees
* Celsius; the result is refraction in radians.
* Range: pressure_hpa and temperature_c finite; temperature_c above -273.15; outside the range
* raises InvalidInputError.
* Example: refraction_from_true(0.3, 1010.0, 10.0)""")
def refraction_from_true(altitude: float, pressure_hpa: float, temperature_c: float) -> float: ...

# Source modules illumination and phases.
@_doc("""
* Units: elongation is in radians; distances are in kilometres; the result is in radians.
* Range: elongation in (0, pi] radians; distances are finite and positive.
* Example: phase_angle(1.0, 1.5e8, 384400.0)""")
def phase_angle(elongation: float, sun_distance_km: float, moon_distance_km: float) -> float: ...
@_doc("""
* Units: phase_angle is in radians; the result is a dimensionless fraction.
* Range: phase_angle in [0, pi] radians; outside this range raises InvalidInputError.
* Example: illuminated_fraction(1.0)""")
def illuminated_fraction(phase_angle: float) -> float: ...
@_doc("""
* Units: all four coordinates are radians; the result is the bright limb angle in radians.
* Range: declinations in [-pi/2, pi/2] radians.
* Example: bright_limb_angle(1.0, 0.2, 1.1, 0.25)""")
def bright_limb_angle(
    sun_right_ascension: float,
    sun_declination: float,
    moon_right_ascension: float,
    moon_declination: float,
) -> float: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); angles are radians; illuminated_fraction is a
* dimensionless fraction.
* Range: jd_tt within 365250 days of J2000.0.
* Example: moon_illumination(2451545.0)""")
def moon_illumination(jd_tt: float) -> tuple[float, float, float]: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); the result jd_tt is in days.
* Range: jd_tt within 365250 days of J2000.0; a search that needs later samples raises
* InvalidInputError.
* Example: next_moon_quarter(2451545.0)""")
def next_moon_quarter(jd_tt: float) -> tuple[int, float]: ...

# These declarations stay out of the generated binding documentation scan.
def _class_for_status(code: int) -> type[SkyError]: ...
def _raise_rust_error(kind: int) -> None: ...
@_doc("""
* Units: jd is a Julian day in days; the result is 0 (Sunday) to 6 (Saturday).
* Errors: InvalidInputError for a non-finite jd or a jd outside the supported range.
* Example: day_of_week(2451545.0)""")
def day_of_week(jd: float) -> int: ...
@_doc("""
* Units: seconds since 1970-01-01T00:00:00 UTC; the result is a Julian day in days.
* Errors: InvalidInputError for a non-finite or out-of-range value.
* Example: jd_from_unix(0.0)""")
def jd_from_unix(seconds: float) -> float: ...
@_doc("""
* Units: jd is a Julian day in days; the result is seconds since 1970-01-01T00:00:00 UTC.
* Errors: InvalidInputError for a non-finite or out-of-range jd.
* Example: unix_from_jd(2440587.5)""")
def unix_from_jd(jd: float) -> float: ...
@_doc("""
* Units: jd_tt is a TT Julian day; the result is in radians.
* Errors: InvalidInputError for a non-finite or out-of-range jd_tt.
* Example: equation_of_time(2451545.0)""")
def equation_of_time(jd_tt: float) -> float: ...
@_doc("""
* Units: jd_ut1 in days, delta_t in seconds, longitude in radians (east positive); the result is in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: sun_hour_angle(2451545.0, 64.0, 0.1)""")
def sun_hour_angle(jd_ut1: float, delta_t: float, longitude: float) -> float: ...
@_doc("""
* Units: jd_ut1 in days, delta_t in seconds, latitude and longitude in radians; azimuth and altitude in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: sun_horizontal(2451545.0, 64.0, 0.7, 0.1)""")
def sun_horizontal(
    jd_ut1: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: all angles in radians; the result is in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: parallactic_angle(0.5, 0.3, 0.7)""")
def parallactic_angle(hour_angle: float, declination: float, latitude: float) -> float: ...
@_doc("""
* Units: all angles in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: equatorial_to_ecliptic(1.0, 0.5, 0.409)""")
def equatorial_to_ecliptic(
    right_ascension: float,
    declination: float,
    obliquity: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: all angles in radians.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: horizontal_to_equatorial(1.0, 0.5, 0.7)""")
def horizontal_to_equatorial(
    azimuth: float,
    altitude: float,
    latitude: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: angles in radians; jd_tt_from and jd_tt_to are TT Julian days.
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: precess_equatorial(1.0, 0.5, 2451545.0, 2469807.5)""")
def precess_equatorial(
    right_ascension: float,
    declination: float,
    jd_tt_from: float,
    jd_tt_to: float,
) -> tuple[float, float]: ...
@_doc("""
* Units: angles in radians (J2000.0 equatorial to IAU galactic).
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: equatorial_to_galactic(1.0, 0.5)""")
def equatorial_to_galactic(right_ascension: float, declination: float) -> tuple[float, float]: ...
@_doc("""
* Units: angles in radians (IAU galactic to J2000.0 equatorial).
* Errors: InvalidInputError for a non-finite or out-of-range argument.
* Example: galactic_to_equatorial(2.0, 0.3)""")
def galactic_to_equatorial(longitude: float, latitude: float) -> tuple[float, float]: ...
@_doc("""
* Units: jd_tt in days; umbra and penumbra radii in radians.
* Errors: InvalidInputError for a non-finite jd_tt.
* Example: lunar_shadow_radii(2451545.0)""")
def lunar_shadow_radii(jd_tt: float) -> tuple[float, float]: ...
@_doc("""
* Units: jd_tt in days; the result time is a TT Julian day and the distance is in km.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_moon_apsis(2451545.0)""")
def next_moon_apsis(jd_tt: float) -> tuple[bool, float, float]: ...
@_doc("""
* Units: jd_tt in days; the result time is a TT Julian day.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_moon_node(2451545.0)""")
def next_moon_node(jd_tt: float) -> tuple[bool, float]: ...
@_doc("""
* Units: jd_tt in days; separation in radians; kind 0 penumbral, 1 partial, 2 total.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_lunar_eclipse(2451545.0)""")
def next_lunar_eclipse(jd_tt: float) -> tuple[int, float, float, float, float]: ...
@_doc("""
* Units: jd_tt in days; axis_distance in Earth radii; kind is the C kind code.
* Errors: InvalidInputError for a non-finite jd_tt; NoConvergenceError when the search fails.
* Example: next_solar_eclipse(2451545.0)""")
def next_solar_eclipse(jd_tt: float) -> tuple[int, float, float]: ...
@_doc("""
* Units: jd_tt in days, longitude in radians; the result is a TT Julian day.
* Errors: InvalidInputError for a non-finite argument; NoConvergenceError when the search fails.
* Example: next_solar_longitude(2451545.0, 0.0)""")
def next_solar_longitude(jd_tt: float, longitude: float) -> float: ...
@_doc("""
* Units: the result is a TT Julian day; k is 0 March equinox, 1 June solstice, 2 September equinox, 3 December solstice.
* Errors: InvalidInputError for k above 3 or a year outside the supported range.
* Example: equinox_solstice(2024, 0)""")
def equinox_solstice(year: int, k: int) -> float: ...

# Source modules sun_events, moon_events and riseset.
@_doc("""
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; jd_ut1_start within 365250 days of J2000.0.
* Example: sun_rise_set(2451545.0, 69.0, 0.7, -1.7)""")
def sun_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> _DayEvents: ...
@_doc("""
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; jd_ut1_start within 365250 days of J2000.0.
* Example: moon_rise_set(2451545.0, 69.0, 0.7, -1.7)""")
def moon_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> _DayEvents: ...
@_doc("""
* Units: jd_ut1_start is a Julian day in days; delta_t is in seconds; latitude and longitude
* are radians (east positive).
* Range: latitude in [-pi/2, pi/2] radians; kind is 0 (civil), 1 (nautical) or 2 (astronomical).
* Example: twilight(2451545.0, 69.0, 0.7, -1.7, 0)""")
def twilight(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    kind: int,
) -> _DayEvents: ...
@_doc("""
* Units: year, month and day of the local clock day; utc_offset_hours in hours; latitude_deg and
* longitude_deg in degrees. The tuple is nine optional local hours (sunrise, noon, sunset, civil
* dawn and dusk, nautical dawn and dusk, astronomical dawn and dusk), day_length in hours, the
* kind code (0 normal, 1 polar day, 2 polar night) and delta_t in seconds.
* Range: month 1 to 12, a real day of the month, |latitude_deg| <= 90, |longitude_deg| <= 180.
* Example: sun_times(2026, 6, 21, 1.0, 51.5, -0.1)""")
def sun_times(
    year: int,
    month: int,
    day: int,
    utc_offset_hours: float,
    latitude_deg: float,
    longitude_deg: float,
) -> _SunTimes: ...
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
    body: Callable[[float], _BodyState],
) -> _DayEvents: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); delta_t is in seconds; latitude and longitude are
* radians (east positive); height_m is in metres; altitudes are radians.
* Range: jd_tt within 365250 days of J2000.0; |delta_t| at most 1e6 seconds; latitude in
* [-pi/2, pi/2] radians; height_m in [-10000, 100000] metres. Returns None when the disks do not
* overlap.
* Example: local_solar_eclipse(2460409.26, 69.0, 0.572, -1.689, 150.0)""")
def local_solar_eclipse(
    jd_tt: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> (
    tuple[
        int,
        tuple[float, float],
        float,
        float,
        tuple[float, float],
        tuple[float, float] | None,
        tuple[float, float] | None,
        tuple[float, float],
    ]
    | None
): ...

class _SkyPosition:
    right_ascension: float
    declination: float
    distance: float

_ApsisEvent: TypeAlias = tuple[float, float]
_Transit: TypeAlias = tuple[float, tuple[float, float] | None, float, float, float]

@_doc("""
* Units: jd_tt and epoch_jd_tt are Julian days in days (TT); mean_anomaly is in radians;
* mean_motion is in radians per day; semi_major_axis is in astronomical units.
* Range: eccentricity in [0, 1); semi_major_axis is positive; jd_tt within 365250 days of J2000.0.
* Example: next_apsis_kepler(2451545.0, 0, 2451545.0, 0.1, 0.0172, 1.0, 0.0167)""")
def next_apsis_kepler(
    jd_tt: float,
    apsis: int,
    epoch_jd_tt: float,
    mean_anomaly: float,
    mean_motion: float,
    semi_major_axis: float,
    eccentricity: float,
) -> _ApsisEvent: ...
@_doc("""
* Units: jd_tt is a Julian day in days (TT); step_days is in days; distance_au returns
* astronomical units.
* Range: step_days is positive and finite; jd_tt within 365250 days of J2000.0.
* Example: next_apsis_search(2451545.0, 1, 1.0, distance)""")
def next_apsis_search(
    jd_tt: float,
    apsis: int,
    step_days: float,
    distance_au: Callable[[float], float],
) -> _ApsisEvent: ...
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
    sun: Callable[[float], _SkyPosition],
    planet: Callable[[float], _SkyPosition],
) -> _Transit | None: ...
@_doc("""
* Units: right_ascension and declination are radians; jd_tt is a Julian day in days (TT).
* Range: declination in [-pi/2, pi/2] radians; boundaries is a list of (ra_lo, ra_hi, dec_lo,
* name) with radians.
* Example: constellation_at(1.0, 0.3, 2451545.0, boundaries)""")
def constellation_at(
    right_ascension: float,
    declination: float,
    jd_tt: float,
    boundaries: list[tuple[float, float, float, str | bytes]],
) -> str | None: ...
@_doc("""
* Units: right_ascension and declination are radians (epoch B1875.0).
* Range: declination in [-pi/2, pi/2] radians; boundaries is a list of (ra_lo, ra_hi, dec_lo,
* name) with radians.
* Example: constellation_at_b1875(1.0, 0.3, boundaries)""")
def constellation_at_b1875(
    right_ascension: float,
    declination: float,
    boundaries: list[tuple[float, float, float, str | bytes]],
) -> str | None: ...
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
