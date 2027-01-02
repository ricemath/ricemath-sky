import { SkyError } from "../../wasm/js/sky.js";
import type { BatchResult } from "../../wasm/js/sky.js";
import { call, engine } from "./engine.ts";

export * from "./functions_u.ts";

const f64 = (): ReturnType<typeof engine>["f64"] => engine().f64;
const RA_DEC = ["right_ascension", "declination"] as const;
const row = <T, K extends keyof T>(result: T, ...keys: K[]): T[K][][] => [
  keys.map((key) => result[key]),
];

/** Return the mean obliquity of the ecliptic.
 * @customfunction MEAN_OBLIQUITY
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Mean obliquity in radians. */
export function mean_obliquity(jd_tt: number): number {
  return call(() => f64().mean_obliquity(jd_tt));
}
/** Return the nutation in longitude and obliquity.
 * @customfunction NUTATION
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [longitude, obliquity], both corrections in radians. */
export function nutation(jd_tt: number): number[][] {
  return call(() => row(f64().nutation(jd_tt), "longitude", "obliquity"));
}
/** Rotate an ecliptic direction into equatorial coordinates.
 * @customfunction ECLIPTIC_TO_EQUATORIAL
 * @param longitude Ecliptic longitude in radians, finite.
 * @param latitude Ecliptic latitude in radians, finite and in [-pi/2, pi/2].
 * @param obliquity Obliquity in radians, finite and in [-pi/2, pi/2].
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi), declination in [-pi/2, pi/2]. */
export function ecliptic_to_equatorial(
  longitude: number,
  latitude: number,
  obliquity: number,
): number[][] {
  return call(() =>
    row(
      f64().ecliptic_to_equatorial(longitude, latitude, obliquity),
      "right_ascension",
      "declination",
    ),
  );
}
/** Rotate an equatorial direction into ecliptic coordinates.
 * @customfunction EQUATORIAL_TO_ECLIPTIC
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param obliquity Obliquity in radians, finite and in [-pi/2, pi/2].
 * @returns One row [longitude, latitude] in radians; longitude in [0, 2 pi), latitude in [-pi/2, pi/2]. */
export function equatorial_to_ecliptic(
  right_ascension: number,
  declination: number,
  obliquity: number,
): number[][] {
  return call(() =>
    row(
      f64().equatorial_to_ecliptic(right_ascension, declination, obliquity),
      "longitude",
      "latitude",
    ),
  );
}
/** Rotate an hour angle and declination into azimuth and altitude.
 * @customfunction EQUATORIAL_TO_HORIZONTAL
 * @param hour_angle Hour angle in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns One row [azimuth, altitude] in radians; azimuth in [0, 2 pi), altitude in [-pi/2, pi/2]. */
export function equatorial_to_horizontal(
  hour_angle: number,
  declination: number,
  latitude: number,
): number[][] {
  return call(() =>
    row(f64().equatorial_to_horizontal(hour_angle, declination, latitude), "azimuth", "altitude"),
  );
}
/** Rotate azimuth and altitude into an hour angle and declination.
 * @customfunction HORIZONTAL_TO_EQUATORIAL
 * @param azimuth Azimuth in radians, finite.
 * @param altitude Altitude in radians, finite and in [-pi/2, pi/2].
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns One row [hour_angle, declination] in radians; declination in [-pi/2, pi/2]. */
export function horizontal_to_equatorial(
  azimuth: number,
  altitude: number,
  latitude: number,
): number[][] {
  return call(() =>
    row(f64().horizontal_to_equatorial(azimuth, altitude, latitude), "hour_angle", "declination"),
  );
}
/** Return the parallactic angle of a direction.
 * @customfunction PARALLACTIC_ANGLE
 * @param hour_angle Hour angle in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns Parallactic angle in radians. */
export function parallactic_angle(
  hour_angle: number,
  declination: number,
  latitude: number,
): number {
  return call(() => f64().parallactic_angle(hour_angle, declination, latitude));
}
/** Return the Greenwich mean sidereal time.
 * @customfunction GREENWICH_MEAN_SIDEREAL_TIME
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Greenwich mean sidereal time in radians, in [0, 2 pi). */
export function greenwich_mean_sidereal_time(jd_ut1: number): number {
  return call(() => f64().greenwich_mean_sidereal_time(jd_ut1));
}
/** Return the Greenwich apparent sidereal time.
 * @customfunction GREENWICH_APPARENT_SIDEREAL_TIME
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Greenwich apparent sidereal time in radians, in [0, 2 pi). */
export function greenwich_apparent_sidereal_time(jd_ut1: number, jd_tt: number): number {
  return call(() => f64().greenwich_apparent_sidereal_time(jd_ut1, jd_tt));
}
/** Return the angle between two equatorial directions.
 * @customfunction ANGULAR_SEPARATION
 * @param ra1 Right ascension in radians, finite.
 * @param dec1 Declination in radians, finite and in [-pi/2, pi/2].
 * @param ra2 Right ascension in radians, finite.
 * @param dec2 Declination in radians, finite and in [-pi/2, pi/2].
 * @returns Separation in radians, in [0, pi]. */
export function angular_separation(ra1: number, dec1: number, ra2: number, dec2: number): number {
  return call(() => f64().angular_separation(ra1, dec1, ra2, dec2));
}
/** Precess an equatorial direction between two TT dates.
 * @customfunction PRECESS_EQUATORIAL
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param jd_tt_from Start TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param jd_tt_to End TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi). */
export function precess_equatorial(
  right_ascension: number,
  declination: number,
  jd_tt_from: number,
  jd_tt_to: number,
): number[][] {
  const f = f64();
  return call(() =>
    row(f.precess_equatorial(right_ascension, declination, jd_tt_from, jd_tt_to), ...RA_DEC),
  );
}
/** Rotate an equatorial direction into galactic coordinates.
 * @customfunction EQUATORIAL_TO_GALACTIC
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @returns One row [longitude, latitude] in radians; longitude in [0, 2 pi). */
export function equatorial_to_galactic(right_ascension: number, declination: number): number[][] {
  return call(() =>
    row(f64().equatorial_to_galactic(right_ascension, declination), "longitude", "latitude"),
  );
}
/** Rotate a galactic direction into equatorial coordinates.
 * @customfunction GALACTIC_TO_EQUATORIAL
 * @param longitude Galactic longitude in radians, finite.
 * @param latitude Galactic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi). */
export function galactic_to_equatorial(longitude: number, latitude: number): number[][] {
  return call(() =>
    row(f64().galactic_to_equatorial(longitude, latitude), "right_ascension", "declination"),
  );
}
/** Return the Sun-Moon-Earth phase angle.
 * @customfunction PHASE_ANGLE
 * @param elongation Elongation of the Moon from the Sun in radians, finite and in [0, pi].
 * @param sun_distance_km Distance of the Sun in km, finite and positive.
 * @param moon_distance_km Distance of the Moon in km, finite and positive.
 * @returns Phase angle in radians. */
export function phase_angle(
  elongation: number,
  sun_distance_km: number,
  moon_distance_km: number,
): number {
  return call(() => f64().phase_angle(elongation, sun_distance_km, moon_distance_km));
}
/** Return the lit fraction of the disc.
 * @customfunction ILLUMINATED_FRACTION
 * @param phase_angle Phase angle in radians, finite and in [0, pi].
 * @returns Illuminated fraction of the disc, in [0, 1]. */
export function illuminated_fraction(phase_angle: number): number {
  return call(() => f64().illuminated_fraction(phase_angle));
}
/** Return the position angle of the Moon's bright limb.
 * @customfunction BRIGHT_LIMB_ANGLE
 * @param sun_right_ascension Right ascension of the Sun in radians, finite.
 * @param sun_declination Declination of the Sun in radians, finite and in [-pi/2, pi/2].
 * @param moon_right_ascension Right ascension of the Moon in radians, finite.
 * @param moon_declination Declination of the Moon in radians, finite and in [-pi/2, pi/2].
 * @returns Position angle of the bright limb in radians. */
export function bright_limb_angle(
  sun_right_ascension: number,
  sun_declination: number,
  moon_right_ascension: number,
  moon_declination: number,
): number {
  return call(() =>
    f64().bright_limb_angle(
      sun_right_ascension,
      sun_declination,
      moon_right_ascension,
      moon_declination,
    ),
  );
}
/** Return the geocentric observer terms for a latitude and height.
 * @customfunction GEOCENTRIC_OBSERVER
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @param height_m Height above the ellipsoid in metres, finite.
 * @returns One row [rho_sin, rho_cos], unitless in Earth equatorial radii. */
export function geocentric_observer(latitude: number, height_m: number): number[][] {
  return call(() => row(f64().geocentric_observer(latitude, height_m), "rho_sin", "rho_cos"));
}
/** Correct an equatorial direction for parallax.
 * @customfunction TOPOCENTRIC_EQUATORIAL
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param distance_km Distance of the body in km, finite and positive.
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @param height_m Height above the ellipsoid in metres, finite.
 * @param local_sidereal_time Local sidereal time in radians, finite.
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi). */
export function topocentric_equatorial(
  right_ascension: number,
  declination: number,
  distance_km: number,
  latitude: number,
  height_m: number,
  local_sidereal_time: number,
): number[][] {
  const args = [right_ascension, declination, distance_km, latitude, height_m] as const;
  return call(() => row(f64().topocentric_equatorial(...args, local_sidereal_time), ...RA_DEC));
}
/** Return the refraction from an apparent altitude.
 * @customfunction REFRACTION_FROM_APPARENT
 * @param altitude Altitude in radians, finite and in [-pi/2, pi/2].
 * @param pressure_hpa Pressure in hPa, finite and positive.
 * @param temperature_c Temperature in degrees Celsius, finite.
 * @returns Refraction in radians. */
export function refraction_from_apparent(
  altitude: number,
  pressure_hpa: number,
  temperature_c: number,
): number {
  return call(() => f64().refraction_from_apparent(altitude, pressure_hpa, temperature_c));
}
/** Return the refraction from a true altitude.
 * @customfunction REFRACTION_FROM_TRUE
 * @param altitude Altitude in radians, finite and in [-pi/2, pi/2].
 * @param pressure_hpa Pressure in hPa, finite and positive.
 * @param temperature_c Temperature in degrees Celsius, finite.
 * @returns Refraction in radians. */
export function refraction_from_true(
  altitude: number,
  pressure_hpa: number,
  temperature_c: number,
): number {
  return call(() => f64().refraction_from_true(altitude, pressure_hpa, temperature_c));
}
/** Convert a proleptic Gregorian date to a Julian day.
 * @customfunction JULIAN_DAY
 * @param year Astronomical year, a whole number in [-9999, 9999].
 * @param month Month, a whole number in [1, 12].
 * @param day Day of the month, with fraction, finite.
 * @returns Julian day, in days. */
export function julian_day(year: number, month: number, day: number): number {
  return call(() => f64().julian_day(year, month, day));
}
/** Convert a Julian day to a Gregorian date.
 * @customfunction CALENDAR_DATE
 * @param jd Julian day, finite and in the calendar range.
 * @returns One row [year, month, day]; day carries the fraction. */
export function calendar_date(jd: number): number[][] {
  return call(() => row(f64().calendar_date(jd), "year", "month", "day"));
}
/** Estimate Delta T for a decimal year.
 * @customfunction DELTA_T
 * @param year Decimal year, finite.
 * @returns Delta T (TT minus UT1) in seconds. */
export function delta_t(year: number): number {
  return call(() => f64().delta_t(year));
}
/** Change a UT1 Julian day to TT.
 * @customfunction TT_FROM_UT1
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @returns TT Julian day, in days. */
export function tt_from_ut1(jd_ut1: number, delta_t: number): number {
  return call(() => f64().tt_from_ut1(jd_ut1, delta_t));
}
/** Change a TT Julian day to UT1.
 * @customfunction UT1_FROM_TT
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @returns UT1 Julian day, in days. */
export function ut1_from_tt(jd_tt: number, delta_t: number): number {
  return call(() => f64().ut1_from_tt(jd_tt, delta_t));
}
/** Return the weekday of a Julian day.
 * @customfunction DAY_OF_WEEK
 * @param jd Julian day, finite and in the calendar range.
 * @returns Weekday, Sunday = 0 through Saturday = 6. */
export function day_of_week(jd: number): number {
  return call(() => f64().day_of_week(jd));
}
/** Return the ordinal day of a Gregorian date.
 * @customfunction DAY_OF_YEAR
 * @param year Astronomical year, a whole number in [-9999, 9999].
 * @param month Month, a whole number in [1, 12].
 * @param day Day of the month, a whole number in [1, 31].
 * @returns Ordinal day in [1, 366]. */
export function day_of_year(year: number, month: number, day: number): number {
  return call(() => f64().day_of_year(year, month, day));
}
const EVENT_KEYS = ["rise", "transit", "set", "has_rise", "has_transit", "has_set"] as const;
/** Return the Gregorian Easter date.
 * @customfunction GREGORIAN_EASTER
 * @param year Astronomical year, a whole number in [-9999, 9999].
 * @returns One row [month, day]. */
export function gregorian_easter(year: number): number[][] {
  return call(() => row(f64().gregorian_easter(year), "month", "day"));
}
/** Convert Unix time to a Julian day.
 * @customfunction JD_FROM_UNIX
 * @param seconds Unix time in seconds, finite.
 * @returns Julian day, in days. */
export function jd_from_unix(seconds: number): number {
  return call(() => f64().jd_from_unix(seconds));
}
/** Convert a Julian day to Unix time.
 * @customfunction UNIX_FROM_JD
 * @param jd Julian day, finite and in the calendar range.
 * @returns Unix time in seconds. */
export function unix_from_jd(jd: number): number {
  return call(() => f64().unix_from_jd(jd));
}
/** Return the geocentric position of the Moon.
 * @customfunction MOON_POSITION
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination]; angles in radians, distance in km. */
export function moon_position(jd_tt: number): number[][] {
  return call(() =>
    row(
      f64().moon_position(jd_tt),
      "longitude",
      "latitude",
      "distance",
      "parallax",
      "apparent_longitude",
      "right_ascension",
      "declination",
    ),
  );
}
/** Return the topocentric equatorial position of the Moon.
 * @customfunction MOON_TOPOCENTRIC
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @param latitude Latitude in radians, finite and in [-pi/2, pi/2].
 * @param longitude Longitude in radians, finite, east positive.
 * @param height_m Height above the ellipsoid in metres, finite.
 * @returns One row [right_ascension, declination] in radians. */
export function moon_topocentric(
  jd_ut1: number,
  delta_t: number,
  latitude: number,
  longitude: number,
  height_m: number,
): number[][] {
  return call(() =>
    row(
      f64().moon_topocentric(jd_ut1, delta_t, latitude, longitude, height_m),
      "right_ascension",
      "declination",
    ),
  );
}
/** Return the horizontal position of the Moon.
 * @customfunction MOON_HORIZONTAL
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @param latitude Latitude in radians, finite and in [-pi/2, pi/2].
 * @param longitude Longitude in radians, finite, east positive.
 * @param height_m Height above the ellipsoid in metres, finite.
 * @returns One row [azimuth, altitude] in radians. */
export function moon_horizontal(
  jd_ut1: number,
  delta_t: number,
  latitude: number,
  longitude: number,
  height_m: number,
): number[][] {
  return call(() =>
    row(
      f64().moon_horizontal(jd_ut1, delta_t, latitude, longitude, height_m),
      "azimuth",
      "altitude",
    ),
  );
}
/** Return the Moon rise, transit and set of a day.
 * @customfunction MOON_RISE_SET
 * @param jd_ut1_start UT1 Julian day of the start of the day, finite.
 * @param delta_t Delta T in seconds, finite.
 * @param latitude Latitude in radians, finite and in [-pi/2, pi/2].
 * @param longitude Longitude in radians, finite, east positive.
 * @returns One row [rise, transit, set, has_rise, has_transit, has_set]; times are UT1 Julian days, NaN when absent; flags 1 or 0. */
export function moon_rise_set(
  jd_ut1_start: number,
  delta_t: number,
  latitude: number,
  longitude: number,
): number[][] {
  return call(() =>
    row(f64().moon_rise_set(jd_ut1_start, delta_t, latitude, longitude), ...EVENT_KEYS),
  );
}
/** Return the geocentric position of the Sun.
 * @customfunction SUN_POSITION
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [true_longitude, apparent_longitude, distance, right_ascension, declination]; angles in radians, distance in km. */
export function sun_position(jd_tt: number): number[][] {
  return call(() =>
    row(
      f64().sun_position(jd_tt),
      "true_longitude",
      "apparent_longitude",
      "distance",
      "right_ascension",
      "declination",
    ),
  );
}
/** Return the equation of time.
 * @customfunction EQUATION_OF_TIME
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Equation of time in radians. */
export function equation_of_time(jd_tt: number): number {
  return call(() => f64().equation_of_time(jd_tt));
}
/** Return the local hour angle of the Sun.
 * @customfunction SUN_HOUR_ANGLE
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @param longitude Longitude in radians, finite, east positive.
 * @returns Hour angle in radians. */
export function sun_hour_angle(jd_ut1: number, delta_t: number, longitude: number): number {
  return call(() => f64().sun_hour_angle(jd_ut1, delta_t, longitude));
}
/** Return the horizontal position of the Sun.
 * @customfunction SUN_HORIZONTAL
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @param latitude Latitude in radians, finite and in [-pi/2, pi/2].
 * @param longitude Longitude in radians, finite, east positive.
 * @returns One row [azimuth, altitude] in radians. */
export function sun_horizontal(
  jd_ut1: number,
  delta_t: number,
  latitude: number,
  longitude: number,
): number[][] {
  return call(() =>
    row(f64().sun_horizontal(jd_ut1, delta_t, latitude, longitude), "azimuth", "altitude"),
  );
}
/** Return the illumination of the Moon.
 * @customfunction MOON_ILLUMINATION
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [elongation, phase_angle, illuminated_fraction]; angles in radians, fraction in [0, 1]. */
export function moon_illumination(jd_tt: number): number[][] {
  return call(() =>
    row(f64().moon_illumination(jd_tt), "elongation", "phase_angle", "illuminated_fraction"),
  );
}
/** Find the next quarter of the Moon.
 * @customfunction NEXT_MOON_QUARTER
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [quarter, jd_tt]; quarter 0 new, 1 first, 2 full, 3 last; time is a TT Julian day. */
export function next_moon_quarter(jd_tt: number): number[][] {
  return call(() => row(f64().next_moon_quarter(jd_tt), "quarter", "jd_tt"));
}
/** Find the next apsis of the Moon.
 * @customfunction NEXT_MOON_APSIS
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [perigee, jd_tt, distance]; perigee 1 or 0; time is a TT Julian day; distance in km. */
export function next_moon_apsis(jd_tt: number): number[][] {
  return call(() => row(f64().next_moon_apsis(jd_tt), "perigee", "jd_tt", "distance"));
}
/** Find the next perihelion or aphelion on a two-body (Kepler) orbit.
 * @customfunction NEXT_APSIS_KEPLER
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param apsis 0 for perihelion, 1 for aphelion.
 * @param epoch_jd_tt Epoch of the orbit, TT Julian day.
 * @param mean_anomaly Mean anomaly at the epoch in radians.
 * @param mean_motion Mean motion in radians per day, positive.
 * @param semi_major_axis Semi-major axis in au, positive.
 * @param eccentricity Eccentricity, from 0 to below 1.
 * @returns One row [jd_tt, distance]; time is a TT Julian day; distance in au. */
export function next_apsis_kepler(
  jd_tt: number,
  apsis: number,
  epoch_jd_tt: number,
  mean_anomaly: number,
  mean_motion: number,
  semi_major_axis: number,
  eccentricity: number,
): number[][] {
  return call(() =>
    row(
      engine().nextApsisKepler(
        jd_tt,
        apsis,
        epoch_jd_tt,
        mean_anomaly,
        mean_motion,
        semi_major_axis,
        eccentricity,
      ),
      "jdTt",
      "distance",
    ),
  );
}
/** Find the next node of the Moon.
 * @customfunction NEXT_MOON_NODE
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [ascending, jd_tt]; ascending 1 or 0; time is a TT Julian day. */
export function next_moon_node(jd_tt: number): number[][] {
  return call(() => row(f64().next_moon_node(jd_tt), "ascending", "jd_tt"));
}
/** Return the radii of the Earth shadow at the Moon.
 * @customfunction LUNAR_SHADOW_RADII
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [umbra, penumbra] in radians. */
export function lunar_shadow_radii(jd_tt: number): number[][] {
  return call(() => row(f64().lunar_shadow_radii(jd_tt), "umbra", "penumbra"));
}
/** Find the next lunar eclipse.
 * @customfunction NEXT_LUNAR_ECLIPSE
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [kind, jd_tt, separation, umbral_magnitude, penumbral_magnitude]; time is a TT Julian day; separation in radians. */
export function next_lunar_eclipse(jd_tt: number): number[][] {
  return call(() =>
    row(
      f64().next_lunar_eclipse(jd_tt),
      "kind",
      "jd_tt",
      "separation",
      "umbral_magnitude",
      "penumbral_magnitude",
    ),
  );
}
/** Find the next solar eclipse.
 * @customfunction NEXT_SOLAR_ECLIPSE
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [kind, jd_tt, axis_distance]; time is a TT Julian day. */
export function next_solar_eclipse(jd_tt: number): number[][] {
  return call(() => row(f64().next_solar_eclipse(jd_tt), "kind", "jd_tt", "axis_distance"));
}
/** Return the local circumstances of a solar eclipse for an observer.
 * @customfunction LOCAL_SOLAR_ECLIPSE
 * @param jd_tt TT Julian day near the eclipse, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite and not above 1e6 in size.
 * @param latitude Latitude in radians, finite and in [-pi/2, pi/2].
 * @param longitude Longitude in radians, finite, east positive.
 * @param height_m Height above the ellipsoid in metres, from -10000 to 100000.
 * @returns One row of 16 numbers [has_eclipse, has_second_contact, has_third_contact, kind (0 partial, 1 annular, 2 total), maximum_jd_tt, maximum_sun_altitude, magnitude, moon_sun_ratio, first_contact_jd_tt, first_contact_sun_altitude, second_contact_jd_tt, second_contact_sun_altitude, third_contact_jd_tt, third_contact_sun_altitude, fourth_contact_jd_tt, fourth_contact_sun_altitude]; times are TT Julian days, altitudes in radians; an absent part is NaN; no overlap gives has_eclipse 0 and NaN. */
export function local_solar_eclipse(
  jd_tt: number,
  delta_t: number,
  latitude: number,
  longitude: number,
  height_m: number,
): number[][] {
  return call(() => {
    const r = engine().localSolarEclipse(jd_tt, delta_t, latitude, longitude, height_m);
    if (r === null) return [[0, 0, 0, 0, ...new Array<number>(12).fill(NaN)]];
    const at = (c: { jdTt: number; sunAltitude: number } | null): number[] =>
      c === null ? [NaN, NaN] : [c.jdTt, c.sunAltitude];
    const kind = { partial: 0, annular: 1, total: 2 }[r.kind];
    return [
      [
        1,
        r.secondContact === null ? 0 : 1,
        r.thirdContact === null ? 0 : 1,
        kind,
        ...at(r.maximum),
        r.magnitude,
        r.moonSunRatio,
        ...at(r.firstContact),
        ...at(r.secondContact),
        ...at(r.thirdContact),
        ...at(r.fourthContact),
      ],
    ];
  });
}
/** Return the Sun rise, transit and set of a day.
 * @customfunction SUN_RISE_SET
 * @param jd_ut1_start UT1 Julian day of the start of the day, finite.
 * @param delta_t Delta T in seconds, finite.
 * @param latitude Latitude in radians, finite and in [-pi/2, pi/2].
 * @param longitude Longitude in radians, finite, east positive.
 * @returns One row [rise, transit, set, has_rise, has_transit, has_set]; times are UT1 Julian days, NaN when absent; flags 1 or 0. */
export function sun_rise_set(
  jd_ut1_start: number,
  delta_t: number,
  latitude: number,
  longitude: number,
): number[][] {
  return call(() =>
    row(f64().sun_rise_set(jd_ut1_start, delta_t, latitude, longitude), ...EVENT_KEYS),
  );
}
/** Return the twilight times of a day.
 * @customfunction TWILIGHT
 * @param jd_ut1_start UT1 Julian day of the start of the day, finite.
 * @param delta_t Delta T in seconds, finite.
 * @param latitude Latitude in radians, finite and in [-pi/2, pi/2].
 * @param longitude Longitude in radians, finite, east positive.
 * @param kind Twilight kind: 0 civil, 1 nautical, 2 astronomical.
 * @returns One row [rise, transit, set, has_rise, has_transit, has_set]; times are UT1 Julian days, NaN when absent; flags 1 or 0. */
export function twilight(
  jd_ut1_start: number,
  delta_t: number,
  latitude: number,
  longitude: number,
  kind: number,
): number[][] {
  return call(() =>
    row(f64().twilight(jd_ut1_start, delta_t, latitude, longitude, kind), ...EVENT_KEYS),
  );
}
/** Find the next time the Sun reaches an ecliptic longitude.
 * @customfunction NEXT_SOLAR_LONGITUDE
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param longitude Ecliptic longitude in radians, finite.
 * @returns TT Julian day, in days. */
export function next_solar_longitude(jd_tt: number, longitude: number): number {
  return call(() => f64().next_solar_longitude(jd_tt, longitude));
}
/** Return the time of an equinox or solstice.
 * @customfunction EQUINOX_SOLSTICE
 * @param year Astronomical year, a whole number in [-9999, 9999].
 * @param k Event number: 0 March equinox, 1 June solstice, 2 September equinox, 3 December solstice.
 * @returns TT Julian day, in days. */
export function equinox_solstice(year: number, k: number): number {
  return call(() => f64().equinox_solstice(year, k));
}

type TableName = keyof ReturnType<typeof engine>["batch"];
/** Run a table call on ranges. Each result row is [value, first_error_index, first_error_code]; an invalid element gives NaN. */
function table(name: TableName, ...ranges: (number[][] | number)[]): number[][] {
  return call(() => {
    const batch = engine().batch as Record<TableName, (...columns: number[][]) => BatchResult>;
    const { values, error } = batch[name](...ranges.map((range) => [range].flat(2)));
    const index = error ? error.index : -1;
    const code = error ? error.error.code : 0;
    return Array.from(values, (value) => [value, index, code]);
  });
}
/** Return the mean obliquity of the ecliptic for each row of a range.
 * @customfunction MEAN_OBLIQUITY_BATCH
 * @example =MEAN_OBLIQUITY_BATCH(A1:A3)
 * @param jd_tt Range of TT Julian days, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row for each input: [obliquity in radians, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN. */
export function mean_obliquity_batch(jd_tt: number[][]): number[][] {
  return table("mean_obliquity_batch", jd_tt);
}
/** Return the Greenwich mean sidereal time for each row of a range.
 * @customfunction GREENWICH_MEAN_SIDEREAL_TIME_BATCH
 * @example =GREENWICH_MEAN_SIDEREAL_TIME_BATCH(A1:A3)
 * @param jd_ut1 Range of UT1 Julian days, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row for each input: [sidereal time in radians, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN. */
export function greenwich_mean_sidereal_time_batch(jd_ut1: number[][]): number[][] {
  return table("greenwich_mean_sidereal_time_batch", jd_ut1);
}
/** Return the illuminated fraction for each row of a range.
 * @customfunction ILLUMINATED_FRACTION_BATCH
 * @example =ILLUMINATED_FRACTION_BATCH(A1:A3)
 * @param phase_angle Range of phase angles in radians, finite and in [0, pi].
 * @returns One row for each input: [fraction, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN. */
export function illuminated_fraction_batch(phase_angle: number[][]): number[][] {
  return table("illuminated_fraction_batch", phase_angle);
}
/** Convert UT1 to TT for each row of two ranges of equal length.
 * @customfunction TT_FROM_UT1_BATCH
 * @example =TT_FROM_UT1_BATCH(A1:A3, B1:B3)
 * @param jd_ut1 Range of UT1 Julian days, finite.
 * @param delta_t Range of delta T values in seconds, finite.
 * @returns One row for each input: [TT Julian day, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN. */
export function tt_from_ut1_batch(jd_ut1: number[][], delta_t: number[][]): number[][] {
  return table("tt_from_ut1_batch", jd_ut1, delta_t);
}
/** Convert TT to UT1 for each row of two ranges of equal length.
 * @customfunction UT1_FROM_TT_BATCH
 * @example =UT1_FROM_TT_BATCH(A1:A3, B1:B3)
 * @param jd_tt Range of TT Julian days, finite.
 * @param delta_t Range of delta T values in seconds, finite.
 * @returns One row for each input: [UT1 Julian day, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN. */
export function ut1_from_tt_batch(jd_tt: number[][], delta_t: number[][]): number[][] {
  return table("ut1_from_tt_batch", jd_tt, delta_t);
}

function boundaryLookup(name: string, args: number[], boundaries: number[][]): number[][] {
  return call(() => {
    if (boundaries.some((boundary) => boundary.length !== 4)) {
      throw new SkyError(
        (args.length + 1) * 256 + 1,
        "invalid_input",
        "boundaries",
        "expected four columns",
      );
    }
    return [Array.from(engine().call(name, [...args, ...boundaries.flat()]))];
  });
}

/** Look up a direction using B1875 boundary rows. Example: constellation_at(1, 0, 2451545, []).
 * @customfunction CONSTELLATION_AT
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, in [-pi/2, pi/2].
 * @param jd_tt Equinox epoch as a TT Julian day within 365250 days of J2000.
 * @param boundaries Rows [ra_low, ra_high, dec_low, packed_label], radians, north to south. Label is three ASCII bytes packed as b0*65536+b1*256+b2; an empty matrix is allowed.
 * @returns One row [has_match, packed_label]; both zero when no row matches. */
export function constellation_at(
  right_ascension: number,
  declination: number,
  jd_tt: number,
  boundaries: number[][] = [],
): number[][] {
  return boundaryLookup("constellation_at", [right_ascension, declination, jd_tt], boundaries);
}
/** Look up a B1875 direction using boundary rows. Example: constellation_at_b1875(1, 0, []).
 * @customfunction CONSTELLATION_AT_B1875
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, in [-pi/2, pi/2].
 * @param boundaries Rows [ra_low, ra_high, dec_low, packed_label], radians, north to south. Label is three ASCII bytes packed as b0*65536+b1*256+b2; an empty matrix is allowed.
 * @returns One row [has_match, packed_label]; both zero when no row matches. */
export function constellation_at_b1875(
  right_ascension: number,
  declination: number,
  boundaries: number[][] = [],
): number[][] {
  return boundaryLookup("constellation_at_b1875", [right_ascension, declination], boundaries);
}

/** Return the Sun times of one local clock day.
 * @customfunction SUN_TIMES
 * @param year Gregorian year, integer in [-9999, 9999].
 * @param month Month, integer in [1, 12].
 * @param day Day of month, integer; the date must exist.
 * @param utc_offset_hours UTC offset including summer time, in [-14, 14].
 * @param latitude_deg Latitude in degrees north, in [-90, 90].
 * @param longitude_deg Longitude in degrees east, in [-180, 180].
 * @returns One row: nine local hours (zero when absent), nine presence flags, day length hours, kind (0 normal, 1 polar day, 2 polar night), delta T seconds. */
export function sun_times(
  year: number,
  month: number,
  day: number,
  utc_offset_hours: number,
  latitude_deg: number,
  longitude_deg: number,
): number[][] {
  return call(() => {
    const value = engine().sunTimes({
      year,
      month,
      day,
      utcOffsetHours: utc_offset_hours,
      latitudeDeg: latitude_deg,
      longitudeDeg: longitude_deg,
    });
    const hours = [
      value.sunrise,
      value.noon,
      value.sunset,
      value.civilDawn,
      value.civilDusk,
      value.nauticalDawn,
      value.nauticalDusk,
      value.astronomicalDawn,
      value.astronomicalDusk,
    ];
    return [
      [
        ...hours.map((v) => v ?? 0),
        ...hours.map((v) => (v === null ? 0 : 1)),
        value.dayLength,
        ["normal", "polarDay", "polarNight"].indexOf(value.kind),
        value.deltaT,
      ],
    ];
  });
}
