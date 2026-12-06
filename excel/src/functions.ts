import { call, engine } from "./engine.ts";

/**
 * Return the mean obliquity of the ecliptic.
 * @customfunction MEAN_OBLIQUITY
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Mean obliquity in radians.
 */
export function mean_obliquity(jd_tt: number): number {
  return call(() => engine().f64.mean_obliquity(jd_tt));
}

/**
 * Return the nutation in longitude and obliquity.
 * @customfunction NUTATION
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [longitude, obliquity], both corrections in radians.
 */
export function nutation(jd_tt: number): number[][] {
  return call(() => {
    const result = engine().f64.nutation(jd_tt);
    return [[result.longitude, result.obliquity]];
  });
}

/**
 * Rotate an ecliptic direction into equatorial coordinates.
 * @customfunction ECLIPTIC_TO_EQUATORIAL
 * @param longitude Ecliptic longitude in radians, finite.
 * @param latitude Ecliptic latitude in radians, finite and in [-pi/2, pi/2].
 * @param obliquity Obliquity in radians, finite and in [-pi/2, pi/2].
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi), declination in [-pi/2, pi/2].
 */
export function ecliptic_to_equatorial(
  longitude: number,
  latitude: number,
  obliquity: number,
): number[][] {
  return call(() => {
    const result = engine().f64.ecliptic_to_equatorial(longitude, latitude, obliquity);
    return [[result.right_ascension, result.declination]];
  });
}

/**
 * Rotate an equatorial direction into ecliptic coordinates.
 * @customfunction EQUATORIAL_TO_ECLIPTIC
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param obliquity Obliquity in radians, finite and in [-pi/2, pi/2].
 * @returns One row [longitude, latitude] in radians; longitude in [0, 2 pi), latitude in [-pi/2, pi/2].
 */
export function equatorial_to_ecliptic(
  right_ascension: number,
  declination: number,
  obliquity: number,
): number[][] {
  return call(() => {
    const result = engine().f64.equatorial_to_ecliptic(right_ascension, declination, obliquity);
    return [[result.longitude, result.latitude]];
  });
}

/**
 * Rotate an hour angle and declination into azimuth and altitude.
 * @customfunction EQUATORIAL_TO_HORIZONTAL
 * @param hour_angle Hour angle in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns One row [azimuth, altitude] in radians; azimuth in [0, 2 pi), altitude in [-pi/2, pi/2].
 */
export function equatorial_to_horizontal(
  hour_angle: number,
  declination: number,
  latitude: number,
): number[][] {
  return call(() => {
    const result = engine().f64.equatorial_to_horizontal(hour_angle, declination, latitude);
    return [[result.azimuth, result.altitude]];
  });
}

/**
 * Rotate azimuth and altitude into an hour angle and declination.
 * @customfunction HORIZONTAL_TO_EQUATORIAL
 * @param azimuth Azimuth in radians, finite.
 * @param altitude Altitude in radians, finite and in [-pi/2, pi/2].
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns One row [hour_angle, declination] in radians; declination in [-pi/2, pi/2].
 */
export function horizontal_to_equatorial(
  azimuth: number,
  altitude: number,
  latitude: number,
): number[][] {
  return call(() => {
    const result = engine().f64.horizontal_to_equatorial(azimuth, altitude, latitude);
    return [[result.hour_angle, result.declination]];
  });
}

/**
 * Return the parallactic angle of a direction.
 * @customfunction PARALLACTIC_ANGLE
 * @param hour_angle Hour angle in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns Parallactic angle in radians.
 */
export function parallactic_angle(
  hour_angle: number,
  declination: number,
  latitude: number,
): number {
  return call(() => engine().f64.parallactic_angle(hour_angle, declination, latitude));
}

/**
 * Return the Greenwich mean sidereal time.
 * @customfunction GREENWICH_MEAN_SIDEREAL_TIME
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Greenwich mean sidereal time in radians, in [0, 2 pi).
 */
export function greenwich_mean_sidereal_time(jd_ut1: number): number {
  return call(() => engine().f64.greenwich_mean_sidereal_time(jd_ut1));
}

/**
 * Return the Greenwich apparent sidereal time.
 * @customfunction GREENWICH_APPARENT_SIDEREAL_TIME
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Greenwich apparent sidereal time in radians, in [0, 2 pi).
 */
export function greenwich_apparent_sidereal_time(jd_ut1: number, jd_tt: number): number {
  return call(() => engine().f64.greenwich_apparent_sidereal_time(jd_ut1, jd_tt));
}

/**
 * Return the angle between two equatorial directions.
 * @customfunction ANGULAR_SEPARATION
 * @param ra1 Right ascension in radians, finite.
 * @param dec1 Declination in radians, finite and in [-pi/2, pi/2].
 * @param ra2 Right ascension in radians, finite.
 * @param dec2 Declination in radians, finite and in [-pi/2, pi/2].
 * @returns Separation in radians, in [0, pi].
 */
export function angular_separation(ra1: number, dec1: number, ra2: number, dec2: number): number {
  return call(() => engine().f64.angular_separation(ra1, dec1, ra2, dec2));
}

/**
 * Precess an equatorial direction between two TT dates.
 * @customfunction PRECESS_EQUATORIAL
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param jd_tt_from Start TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param jd_tt_to End TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi).
 */
export function precess_equatorial(
  right_ascension: number,
  declination: number,
  jd_tt_from: number,
  jd_tt_to: number,
): number[][] {
  return call(() => {
    const result = engine().f64.precess_equatorial(
      right_ascension,
      declination,
      jd_tt_from,
      jd_tt_to,
    );
    return [[result.right_ascension, result.declination]];
  });
}

/**
 * Rotate an equatorial direction into galactic coordinates.
 * @customfunction EQUATORIAL_TO_GALACTIC
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @returns One row [longitude, latitude] in radians; longitude in [0, 2 pi).
 */
export function equatorial_to_galactic(right_ascension: number, declination: number): number[][] {
  return call(() => {
    const result = engine().f64.equatorial_to_galactic(right_ascension, declination);
    return [[result.longitude, result.latitude]];
  });
}

/**
 * Rotate a galactic direction into equatorial coordinates.
 * @customfunction GALACTIC_TO_EQUATORIAL
 * @param longitude Galactic longitude in radians, finite.
 * @param latitude Galactic latitude in radians, finite and in [-pi/2, pi/2].
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi).
 */
export function galactic_to_equatorial(longitude: number, latitude: number): number[][] {
  return call(() => {
    const result = engine().f64.galactic_to_equatorial(longitude, latitude);
    return [[result.right_ascension, result.declination]];
  });
}

/**
 * Return the Sun-Moon-Earth phase angle.
 * @customfunction PHASE_ANGLE
 * @param elongation Elongation of the Moon from the Sun in radians, finite and in [0, pi].
 * @param sun_distance_km Distance of the Sun in km, finite and positive.
 * @param moon_distance_km Distance of the Moon in km, finite and positive.
 * @returns Phase angle in radians.
 */
export function phase_angle(
  elongation: number,
  sun_distance_km: number,
  moon_distance_km: number,
): number {
  return call(() => engine().f64.phase_angle(elongation, sun_distance_km, moon_distance_km));
}

/**
 * Return the lit fraction of the disc.
 * @customfunction ILLUMINATED_FRACTION
 * @param phase_angle Phase angle in radians, finite and in [0, pi].
 * @returns Illuminated fraction of the disc, in [0, 1].
 */
export function illuminated_fraction(phase_angle: number): number {
  return call(() => engine().f64.illuminated_fraction(phase_angle));
}

/**
 * Return the position angle of the Moon's bright limb.
 * @customfunction BRIGHT_LIMB_ANGLE
 * @param sun_right_ascension Right ascension of the Sun in radians, finite.
 * @param sun_declination Declination of the Sun in radians, finite and in [-pi/2, pi/2].
 * @param moon_right_ascension Right ascension of the Moon in radians, finite.
 * @param moon_declination Declination of the Moon in radians, finite and in [-pi/2, pi/2].
 * @returns Position angle of the bright limb in radians.
 */
export function bright_limb_angle(
  sun_right_ascension: number,
  sun_declination: number,
  moon_right_ascension: number,
  moon_declination: number,
): number {
  return call(() =>
    engine().f64.bright_limb_angle(
      sun_right_ascension,
      sun_declination,
      moon_right_ascension,
      moon_declination,
    ),
  );
}

/**
 * Return the geocentric observer terms for a latitude and height.
 * @customfunction GEOCENTRIC_OBSERVER
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @param height_m Height above the ellipsoid in metres, finite.
 * @returns One row [rho_sin, rho_cos], unitless in Earth equatorial radii.
 */
export function geocentric_observer(latitude: number, height_m: number): number[][] {
  return call(() => {
    const result = engine().f64.geocentric_observer(latitude, height_m);
    return [[result.rho_sin, result.rho_cos]];
  });
}

/**
 * Correct an equatorial direction for parallax.
 * @customfunction TOPOCENTRIC_EQUATORIAL
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param distance_km Distance of the body in km, finite and positive.
 * @param latitude Geodetic latitude in radians, finite and in [-pi/2, pi/2].
 * @param height_m Height above the ellipsoid in metres, finite.
 * @param local_sidereal_time Local sidereal time in radians, finite.
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi).
 */
export function topocentric_equatorial(
  right_ascension: number,
  declination: number,
  distance_km: number,
  latitude: number,
  height_m: number,
  local_sidereal_time: number,
): number[][] {
  return call(() => {
    const result = engine().f64.topocentric_equatorial(
      right_ascension,
      declination,
      distance_km,
      latitude,
      height_m,
      local_sidereal_time,
    );
    return [[result.right_ascension, result.declination]];
  });
}

/**
 * Return the refraction from an apparent altitude.
 * @customfunction REFRACTION_FROM_APPARENT
 * @param altitude Altitude in radians, finite and in [-pi/2, pi/2].
 * @param pressure_hpa Pressure in hPa, finite and positive.
 * @param temperature_c Temperature in degrees Celsius, finite.
 * @returns Refraction in radians.
 */
export function refraction_from_apparent(
  altitude: number,
  pressure_hpa: number,
  temperature_c: number,
): number {
  return call(() => engine().f64.refraction_from_apparent(altitude, pressure_hpa, temperature_c));
}

/**
 * Return the refraction from a true altitude.
 * @customfunction REFRACTION_FROM_TRUE
 * @param altitude Altitude in radians, finite and in [-pi/2, pi/2].
 * @param pressure_hpa Pressure in hPa, finite and positive.
 * @param temperature_c Temperature in degrees Celsius, finite.
 * @returns Refraction in radians.
 */
export function refraction_from_true(
  altitude: number,
  pressure_hpa: number,
  temperature_c: number,
): number {
  return call(() => engine().f64.refraction_from_true(altitude, pressure_hpa, temperature_c));
}

/**
 * Convert a proleptic Gregorian date to a Julian day.
 * @customfunction JULIAN_DAY
 * @param year Astronomical year, a whole number in [-9999, 9999].
 * @param month Month, a whole number in [1, 12].
 * @param day Day of the month, with fraction, finite.
 * @returns Julian day, in days.
 */
export function julian_day(year: number, month: number, day: number): number {
  return call(() => engine().f64.julian_day(year, month, day));
}

/**
 * Convert a Julian day to a Gregorian date.
 * @customfunction CALENDAR_DATE
 * @param jd Julian day, finite and in the calendar range.
 * @returns One row [year, month, day]; day carries the fraction.
 */
export function calendar_date(jd: number): number[][] {
  return call(() => {
    const result = engine().f64.calendar_date(jd);
    return [[result.year, result.month, result.day]];
  });
}

/**
 * Estimate Delta T for a decimal year.
 * @customfunction DELTA_T
 * @param year Decimal year, finite.
 * @returns Delta T (TT minus UT1) in seconds.
 */
export function delta_t(year: number): number {
  return call(() => engine().f64.delta_t(year));
}

/**
 * Change a UT1 Julian day to TT.
 * @customfunction TT_FROM_UT1
 * @param jd_ut1 UT1 Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @returns TT Julian day, in days.
 */
export function tt_from_ut1(jd_ut1: number, delta_t: number): number {
  return call(() => engine().f64.tt_from_ut1(jd_ut1, delta_t));
}

/**
 * Change a TT Julian day to UT1.
 * @customfunction UT1_FROM_TT
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @param delta_t Delta T in seconds, finite.
 * @returns UT1 Julian day, in days.
 */
export function ut1_from_tt(jd_tt: number, delta_t: number): number {
  return call(() => engine().f64.ut1_from_tt(jd_tt, delta_t));
}

/**
 * Return the weekday of a Julian day.
 * @customfunction DAY_OF_WEEK
 * @param jd Julian day, finite and in the calendar range.
 * @returns Weekday, Sunday = 0 through Saturday = 6.
 */
export function day_of_week(jd: number): number {
  return call(() => engine().f64.day_of_week(jd));
}

/**
 * Return the ordinal day of a Gregorian date.
 * @customfunction DAY_OF_YEAR
 * @param year Astronomical year, a whole number in [-9999, 9999].
 * @param month Month, a whole number in [1, 12].
 * @param day Day of the month, a whole number in [1, 31].
 * @returns Ordinal day in [1, 366].
 */
export function day_of_year(year: number, month: number, day: number): number {
  return call(() => engine().f64.day_of_year(year, month, day));
}
